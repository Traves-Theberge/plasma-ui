use super::*;
use plasma_ui::{
    menu::{Intent, ItemKind, MenuEntry, MenuNavigation, context_anchor},
    placement::{Edge, Rect},
};
use std::{cell::Cell, rc::Rc};

const RECENT: [&str; 6] = [
    "Project A",
    "Project B",
    "Project C",
    "Project D",
    "Project E",
    "Project F",
];
pub(super) struct Menus {
    levels: [MenuNavigation; 2],
    triggers: [FocusHandle; 3],
    rows: [FocusHandle; 4 + RECENT.len()],
    regions: Rc<[Cell<Bounds<Pixels>>; 3]>,
    pub(super) active: Option<usize>,
    point: Option<Rect>,
    cursor: usize,
    child: bool,
    pin: bool,
    chosen: &'static str,
}
impl Menus {
    pub fn new(cx: &mut App) -> Self {
        Self {
            levels: Default::default(),
            triggers: std::array::from_fn(|_| cx.focus_handle()),
            rows: std::array::from_fn(|_| cx.focus_handle()),
            regions: Rc::new(Default::default()),
            active: None,
            point: None,
            cursor: 0,
            child: false,
            pin: false,
            chosen: "No action",
        }
    }
    fn show(&mut self, i: usize, point: Option<Rect>, w: &mut Window, cx: &mut Context<Gallery>) {
        self.levels[0].reset();
        self.active = Some(i);
        if i < 2 {
            self.cursor = i
        }
        self.point = point;
        self.child = false;
        self.rows[0].focus(w, cx);
        cx.notify()
    }
    fn close(&mut self, w: &mut Window, cx: &mut Context<Gallery>) {
        if let Some(i) = self.active.take() {
            self.triggers[i].focus(w, cx)
        }
        self.child = false;
        cx.notify()
    }
    fn items(&self, n: usize) -> Vec<MenuEntry> {
        let names = if n == 1 {
            ["Reset view", "Pin panel", "Layout", "Unavailable"]
        } else {
            ["Open", "Pin panel", "Recent", "Unavailable"]
        };
        names
            .into_iter()
            .enumerate()
            .map(|(i, label)| MenuEntry {
                key: i,
                label: label.into(),
                enabled: i != 3,
                kind: match i {
                    1 => ItemKind::Check(self.pin),
                    2 => ItemKind::Submenu(self.child),
                    _ => ItemKind::Command,
                },
                focus: self.rows[i].clone(),
            })
            .collect()
    }
    fn act(&mut self, intent: Intent, w: &mut Window, cx: &mut Context<Gallery>) {
        let Some(i) = self.active else { return };
        match intent {
            Intent::Activate(1) => {
                self.pin = !self.pin;
                self.chosen = if self.pin { "Pinned" } else { "Unpinned" };
                self.close(w, cx)
            }
            Intent::Activate(id) => {
                self.chosen = match (i, id) {
                    (1, 0) => "Reset view",
                    (_, 0) => "Open",
                    (1, 4) => "Compact",
                    (1, 5) => "Comfortable",
                    (_, n) if (4..4 + RECENT.len()).contains(&n) => RECENT[n - 4],
                    _ => return,
                };
                self.close(w, cx)
            }
            Intent::Expand(2) => {
                self.levels[1].reset();
                self.child = true;
                self.rows[4].focus(w, cx);
                cx.notify()
            }
            Intent::Back | Intent::Cancel if self.child => {
                self.child = false;
                self.rows[2].focus(w, cx);
                cx.notify()
            }
            Intent::Back | Intent::Next if i < 2 && !self.child => self.show(1 - i, None, w, cx),
            Intent::Cancel => self.close(w, cx),
            _ => {}
        }
    }
}
impl Gallery {
    pub(super) fn context_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let b = self.menus.regions.clone();
        ui.row()
            .child(
                ui.button("context", "Project", Action::Secondary, true)
                    .track_focus(&self.menus.triggers[2])
                    .relative()
                    .child(
                        canvas(move |r, _, _| b[2].set(r), |_, _, _, _| {})
                            .absolute()
                            .inset_0()
                            .size_full(),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, e: &MouseDownEvent, w, cx| {
                            this.menus.show(2, Some(context_anchor(e.position)), w, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                        if e.keystroke.key == "menu"
                            || (e.keystroke.key == "f10" && e.keystroke.modifiers.shift)
                        {
                            this.menus.show(2, None, w, cx);
                            w.prevent_default();
                            cx.stop_propagation()
                        }
                    }))
                    .on_click(cx.listener(|this, _, w, cx| this.menus.show(2, None, w, cx))),
            )
            .child(ui.label(self.menus.chosen))
    }
    pub(super) fn menubar_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let b = self.menus.regions.clone();
        let items = ["File", "View"]
            .map(SharedString::from)
            .into_iter()
            .enumerate()
            .map(|(i, label)| MenuEntry {
                key: i,
                label,
                enabled: true,
                kind: ItemKind::Submenu(self.menus.active == Some(i)),
                focus: self.menus.triggers[i].clone(),
            })
            .collect::<Vec<_>>();
        ui.row()
            .child(ui.menubar(
                "menubar",
                "Project",
                &items,
                self.menus.cursor,
                move |i, r, _, _| b[i].set(r),
                cx.listener(|this, i, w, cx| this.menus.show(*i, None, w, cx)),
            ))
            .child(ui.label(self.menus.chosen))
    }
    pub(super) fn menu_overlay(&self, root: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let s = &self.menus;
        let Some(i) = s.active else { return root };
        let ui = self.ui;
        let r = s.regions[i].get();
        let trigger = s.point.unwrap_or(Rect {
            x: r.origin.x.into(),
            y: r.origin.y.into(),
            width: r.size.width.into(),
            height: r.size.height.into(),
        });
        let Some(bounds) = ui.menu_bounds(
            trigger,
            w.viewport_size(),
            Edge::Below,
            4,
            w.scale_factor(),
            false,
        ) else {
            return root;
        };
        let shield = div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, w, cx| {
                if i >= 2 || e.pressed_button.is_some() || this.menus.active != Some(i) {
                    return;
                }
                let other = 1 - i;
                if this.menus.regions[other].get().contains(&e.position) {
                    this.menus.show(other, None, w, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    this.menus.close(w, cx);
                    cx.stop_propagation()
                }),
            );
        let mut root = root.child(shield).child(ui.navigable_menu(
            "main-menu",
            ["File", "View", "Project"][i],
            bounds,
            &s.items(i),
            &s.levels[0],
            cx.listener(|this, event, w, cx| this.menus.act(*event, w, cx)),
        ));
        if s.child {
            let h = ui.metrics().control;
            let row = Rect {
                y: bounds.y
                    + ui.space.tight
                    + 1.
                    + 2. * h
                    + f32::from(s.levels[0].scroll.offset().y),
                height: h,
                ..bounds
            };
            let names: &[&str] = if i == 1 {
                &["Compact", "Comfortable"]
            } else {
                &RECENT
            };
            let children = names
                .iter()
                .copied()
                .enumerate()
                .map(|(j, name)| MenuEntry {
                    key: j + 4,
                    label: name.into(),
                    enabled: true,
                    kind: ItemKind::Command,
                    focus: s.rows[j + 4].clone(),
                })
                .collect::<Vec<_>>();
            if let Some(sub) = ui.menu_bounds(
                row,
                w.viewport_size(),
                Edge::End,
                names.len().min(4),
                w.scale_factor(),
                false,
            ) {
                root = root.child(ui.navigable_menu(
                    "submenu",
                    if i == 1 { "Layout" } else { "Recent" },
                    sub,
                    &children,
                    &s.levels[1],
                    cx.listener(|this, event, w, cx| this.menus.act(*event, w, cx)),
                ));
            }
        }
        root
    }
}
