//! Controlled desktop menus. Applications own the stack, selection and effects.
use crate::choices::{Choice, Typeahead};
use crate::{
    Action, Plasma,
    focus::FocusTarget,
    placement::{Edge, Insets, PlacementSpec, Rect},
    popup::menu_target,
};
use gpui::{
    App, Bounds, Div, FocusHandle, Pixels, Point, Role, SharedString, Size, Stateful, Toggled,
    Window, canvas, div, prelude::*, px, rgb,
};
use std::{cell::RefCell, rc::Rc};

/// Retain one instance per open level. A new opening resets search and scroll.
#[derive(Clone, Default)]
pub struct MenuNavigation {
    pub scroll: gpui::ScrollHandle,
    search: Rc<RefCell<Typeahead>>,
}
impl MenuNavigation {
    pub fn reset(&self) {
        self.scroll.set_offset(Default::default());
        self.search.borrow_mut().clear();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Command,
    Check(bool),
    Submenu(bool),
}
pub struct MenuEntry {
    pub key: usize,
    pub label: SharedString,
    pub enabled: bool,
    pub kind: ItemKind,
    pub focus: FocusHandle,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Activate(usize),
    Expand(usize),
    Back,
    Next,
    Cancel,
}
fn route(key: &str, id: usize, kind: ItemKind) -> Option<Intent> {
    match key {
        "escape" => Some(Intent::Cancel),
        "left" => Some(Intent::Back),
        "right" if matches!(kind, ItemKind::Submenu(_)) => Some(Intent::Expand(id)),
        "right" => Some(Intent::Next),
        _ => None,
    }
}
pub fn context_anchor(point: Point<Pixels>) -> Rect {
    Rect {
        x: point.x.into(),
        y: point.y.into(),
        width: 1.,
        height: 1.,
    }
}
impl Plasma {
    /// Menu bar items retain their own handles. Only the cursor participates in Tab traversal.
    pub fn menubar(
        self,
        id: &'static str,
        name: &'static str,
        items: &[MenuEntry],
        cursor: usize,
        measure: impl Fn(usize, Bounds<Pixels>, &mut Window, &mut App) + 'static,
        activate: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let mut bar = self.row().id(id).role(Role::MenuBar).aria_label(name);
        let activate = Rc::new(activate);
        let measure = Rc::new(measure);
        let stop = items
            .iter()
            .find(|i| i.enabled && i.key == cursor)
            .or_else(|| items.iter().find(|i| i.enabled))
            .map(|i| i.key);
        let order = Rc::new(
            items
                .iter()
                .map(|i| FocusTarget {
                    id: i.key,
                    disabled: !i.enabled,
                })
                .collect::<Vec<_>>(),
        );
        let handles = Rc::new(items.iter().map(|i| i.focus.clone()).collect::<Vec<_>>());
        for item in items {
            let key = item.key;
            let (click, press, order, handles) = (
                activate.clone(),
                activate.clone(),
                order.clone(),
                handles.clone(),
            );
            let probe = measure.clone();
            bar = bar.child(
                self.button(
                    (id, key),
                    item.label.clone(),
                    Action::Secondary,
                    item.enabled,
                )
                .role(Role::MenuItem)
                .track_focus(&item.focus)
                .tab_stop(stop == Some(key))
                .aria_expanded(item.kind == ItemKind::Submenu(true))
                .relative()
                .child(
                    canvas(move |b, w, cx| probe(key, b, w, cx), |_, _, _, _| {})
                        .absolute()
                        .inset_0()
                        .size_full(),
                )
                .on_click(move |_, w, cx| click(&key, w, cx))
                .on_key_down(move |e, w, cx| {
                    if e.keystroke.modifiers.modified() {
                        return;
                    }
                    let k = match e.keystroke.key.as_str() {
                        "down" => {
                            press(&key, w, cx);
                            cx.stop_propagation();
                            w.prevent_default();
                            return;
                        }
                        "left" => "up",
                        "right" => "down",
                        "home" => "home",
                        "end" => "end",
                        _ => return,
                    };
                    if let Some(next) = menu_target(&order, key, k)
                        && let Some(i) = order.iter().position(|t| t.id == next)
                    {
                        handles[i].focus(w, cx);
                        w.prevent_default();
                        cx.stop_propagation()
                    }
                }),
            );
        }
        bar
    }
    /// Compute a menu offer from a committed trigger, pointer or parent item.
    pub fn menu_bounds(
        self,
        anchor: Rect,
        viewport: Size<Pixels>,
        edge: Edge,
        count: usize,
        scale: f32,
        rtl: bool,
    ) -> Option<Rect> {
        let inset = self.space.tight;
        let area = Rect {
            x: 0.,
            y: 0.,
            width: viewport.width.into(),
            height: viewport.height.into(),
        };
        let height = self.metrics().control * count as f32 + 2. * (1. + inset);
        PlacementSpec {
            edge,
            gap: inset,
            inset: Insets::all(inset),
            scale,
            rtl,
            ..Default::default()
        }
        .place(anchor, area, (196., height))
        .map(|p| p.rect)
    }
    pub fn menu_surface(
        self,
        id: &'static str,
        name: &'static str,
        bounds: Rect,
        entries: &[MenuEntry],
        send: impl Fn(&Intent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        self.navigable_menu(id, name, bounds, entries, &MenuNavigation::default(), send)
    }
    pub fn navigable_menu(
        self,
        id: &'static str,
        name: &'static str,
        bounds: Rect,
        entries: &[MenuEntry],
        navigation: &MenuNavigation,
        send: impl Fn(&Intent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let frame = self
            .panel()
            .id(id)
            .role(Role::Menu)
            .aria_label(name)
            .absolute()
            .left(px(bounds.x))
            .top(px(bounds.y))
            .w(px(bounds.width))
            .h(px(bounds.height))
            .bg(rgb(self.palette().control))
            .border_color(rgb(self.palette().outline))
            .p(px(self.space.tight))
            .gap_0()
            .occlude();
        // Keep the border and padding outside the scroll viewport, so Home
        // and End reveal the entire row including its focus indicator.
        let mut panel = self
            .column()
            .id("menu-scroll")
            .size_full()
            .gap_0()
            .overflow_y_scroll()
            .track_scroll(&navigation.scroll);
        let send = Rc::new(send);
        let order = Rc::new(
            entries
                .iter()
                .map(|i| FocusTarget {
                    id: i.key,
                    disabled: !i.enabled,
                })
                .collect::<Vec<_>>(),
        );
        let choices = Rc::new(
            entries
                .iter()
                .map(|i| Choice {
                    id: i.key,
                    enabled: i.enabled,
                    label: i.label.clone(),
                    handle: i.focus.clone(),
                })
                .collect::<Vec<_>>(),
        );
        for item in entries {
            let key = item.key;
            let kind = item.kind;
            let (click, press, order, choices) =
                (send.clone(), send.clone(), order.clone(), choices.clone());
            let nav = navigation.clone();
            let row = self
                .menu_item((id, key), item.label.clone(), item.enabled)
                .track_focus(&item.focus)
                .tab_stop(false);
            let row = match kind {
                ItemKind::Command => row,
                ItemKind::Check(on) => row
                    .role(Role::MenuItemCheckBox)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .child(div().flex_1())
                    .child(if on { "✓" } else { "" }),
                ItemKind::Submenu(open) => row.aria_expanded(open).child(div().flex_1()).child("›"),
            };
            panel = panel.child(
                row.on_click(move |_, w, cx| {
                    click(
                        &if matches!(kind, ItemKind::Submenu(_)) {
                            Intent::Expand(key)
                        } else {
                            Intent::Activate(key)
                        },
                        w,
                        cx,
                    )
                })
                .on_key_down(move |event, w, cx| {
                    if event.keystroke.modifiers.modified() || w.default_prevented() {
                        return;
                    }
                    let k = event.keystroke.key.as_str();
                    let arrow = menu_target(&order, key, k)
                        .and_then(|target| order.iter().position(|t| t.id == target));
                    if arrow.is_some() {
                        nav.search.borrow_mut().clear();
                    }
                    if let Some(i) =
                        arrow.or_else(|| nav.search.borrow_mut().find(&choices, key, k))
                    {
                        choices[i].handle.focus(w, cx);
                        nav.scroll.scroll_to_item(i);
                    } else if let Some(action) = route(k, key, kind) {
                        press(&action, w, cx)
                    } else {
                        return;
                    }
                    w.prevent_default();
                    cx.stop_propagation()
                }),
            );
        }
        frame.child(panel)
    }
}
#[test]
fn right_opens_only_submenus() {
    assert_eq!(
        route("right", 7, ItemKind::Submenu(false)),
        Some(Intent::Expand(7))
    );
    assert_eq!(
        route("right", 7, ItemKind::Check(false)),
        Some(Intent::Next)
    );
    assert_eq!(route("left", 7, ItemKind::Command), Some(Intent::Back));
    assert_eq!(route("enter", 7, ItemKind::Command), None);
}
