//! Controlled exclusive options. The owner keeps stable IDs and focus handles
//! across reordering. Labels are application strings.
use crate::{Action, Plasma, focus::FocusTarget, popup::menu_target};
use gpui::{
    App, Div, ElementId, FocusHandle, Role, ScrollHandle, SharedString, Stateful, Toggled, Window,
    base::Button, prelude::*, px, rgb,
};
use std::rc::Rc;
#[derive(Clone)]
pub struct Choice {
    pub id: usize,
    pub label: SharedString,
    pub enabled: bool,
    pub handle: FocusHandle,
}
pub enum Presentation<'a> {
    Radio,
    List {
        scroll: &'a ScrollHandle,
        height: f32,
        empty: &'a str,
        select_on_focus: bool,
        /// Section boundaries by source index, before the corresponding option.
        sections: &'a [(usize, &'a str)],
        typeahead: &'a Rc<std::cell::RefCell<Typeahead>>,
    },
}
fn stop(order: &[FocusTarget<usize>], selected: Option<usize>) -> Option<usize> {
    selected
        .filter(|id| order.iter().any(|x| x.id == *id && !x.disabled))
        .or_else(|| order.iter().find(|x| !x.disabled).map(|x| x.id))
}
impl Plasma {
    pub fn scroll_area(
        self,
        id: impl Into<ElementId>,
        height: f32,
        scroll: &ScrollHandle,
    ) -> Stateful<Div> {
        self.column()
            .id(id)
            .h(px(height.max(0.)))
            .overflow_y_scroll()
            .track_scroll(scroll)
            .gap_0()
            .flex_none()
    }
    /// Radio semantics with the existing Blood exclusive-segment palette.
    pub fn radio(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
        enabled: bool,
    ) -> Button {
        let p = self.palette();
        self.button(id, label, Action::Secondary, enabled)
            .role(Role::RadioButton)
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .bg(rgb(if checked { p.hover } else { p.control }))
            .border_color(rgb(if checked { p.outline } else { p.control }))
            .when(!checked, |b| b.text_color(rgb(p.muted)))
    }
    /// Arrow keys move focus. Radios and select_on_focus lists also commit. Disabled choices stay in reading order.
    pub fn choices(
        self,
        id: &'static str,
        name: impl Into<SharedString>,
        items: &[Choice],
        selected: Option<usize>,
        mode: Presentation<'_>,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let commit_arrows = !matches!(
            mode,
            Presentation::List {
                select_on_focus: false,
                ..
            }
        );
        let radio = matches!(mode, Presentation::Radio);
        let (sections, typing) = match &mode {
            Presentation::List {
                sections,
                typeahead,
                ..
            } => (
                *sections,
                Some((Rc::clone(typeahead), Rc::new(items.to_vec()))),
            ),
            _ => (&[][..], None),
        };
        let (mut group, scroll) = match mode {
            Presentation::Radio => (
                self.row()
                    .id(id)
                    .gap(px(self.space.seam))
                    .role(Role::RadioGroup),
                None,
            ),
            Presentation::List {
                scroll,
                height,
                empty,
                ..
            } => {
                let list = self.scroll_area(id, height, scroll).role(Role::ListBox);
                if items.is_empty() {
                    return list.aria_label(name).child(self.label(empty.to_owned()));
                }
                (list, Some(scroll.clone()))
            }
        };
        group = group.aria_label(name);
        let targets = Rc::new(
            items
                .iter()
                .map(|x| FocusTarget {
                    id: x.id,
                    disabled: !x.enabled,
                })
                .collect::<Vec<_>>(),
        );
        let tab = stop(&targets, selected);
        let handles = Rc::new(items.iter().map(|x| x.handle.clone()).collect::<Vec<_>>());
        let pick = Rc::new(pick);
        let indices = Rc::new(
            (0..items.len())
                .map(|i| i + sections.iter().filter(|(j, _)| *j <= i).count())
                .collect::<Vec<_>>(),
        );
        for (index, item) in items.iter().enumerate() {
            if let Some((_, label)) = sections.iter().find(|(i, _)| *i == index) {
                group = group.child(
                    self.label(label.to_string())
                        .flex_none()
                        .px(px(self.space.row))
                        .text_color(rgb(self.palette().muted))
                        .text_size(px(self.scale.caption)),
                );
            }
            let typing = typing.clone();
            let indices = indices.clone();
            let key = item.id;
            let active = selected == Some(key);
            let row = if radio {
                self.radio((id, key), item.label.clone(), active, item.enabled)
            } else {
                self.menu_item((id, key), item.label.clone(), item.enabled)
                    .role(Role::ListBoxOption)
                    .aria_selected(active)
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(items.len())
                    .when_some(
                        sections.iter().rev().find(|(j, _)| *j <= index),
                        |b, (_, label)| b.aria_description(label.to_string()),
                    )
                    .when(active, |b| b.bg(rgb(self.palette().hover)))
            };
            let (order, handles, scroll, click, arrow) = (
                targets.clone(),
                handles.clone(),
                scroll.clone(),
                pick.clone(),
                pick.clone(),
            );
            group = group.child(
                row.track_focus(&item.handle)
                    .tab_stop(tab == Some(key))
                    .on_click(move |_, w, cx| click(&key, w, cx))
                    .on_key_down(move |e, w, cx| {
                        if e.keystroke.modifiers.modified() || w.default_prevented() {
                            return;
                        }
                        let k = match (radio, e.keystroke.key.as_str()) {
                            (true, "right") => "down",
                            (true, "left") => "up",
                            (_, k) => k,
                        };
                        let next = menu_target(&order, key, k).or_else(|| {
                            let (buffer, items) = typing.as_ref()?;
                            let i = buffer.borrow_mut().find(items, key, k)?;
                            Some(items[i].id)
                        });
                        if let Some(next) = next {
                            let i = order.iter().position(|x| x.id == next).unwrap();
                            handles[i].focus(w, cx);
                            if let Some(scroll) = &scroll {
                                scroll.scroll_to_item(indices[i])
                            }
                            if commit_arrows {
                                arrow(&next, w, cx)
                            }
                            w.prevent_default();
                            cx.stop_propagation()
                        }
                    }),
            );
        }
        group
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyed_stop_survives_reorder_and_skips_disabled() {
        let items = [12, 4, 7].map(|id| FocusTarget {
            id,
            disabled: id == 4,
        });
        assert_eq!(stop(&items, Some(7)), Some(7));
        assert_eq!(stop(&items, Some(4)), Some(12));
        assert_eq!(stop(&items, Some(5)), Some(12));
        assert_eq!(stop(&[], None), None);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Required,
    Optional,
    Multiple,
}
#[derive(Clone, Copy, Debug)]
pub enum ToggleEvent {
    Focus(usize),
    Press(usize),
}
/// Keep one instance per group. Use set_mode to normalize when leaving multi-select.
#[derive(Default)]
pub struct ToggleState {
    pub pressed: Vec<usize>,
    pub cursor: Option<usize>,
}
impl ToggleState {
    pub fn set_mode(&mut self, mode: Selection, items: &[Choice]) {
        self.pressed.retain(|id| items.iter().any(|x| x.id == *id));
        if mode != Selection::Multiple {
            self.pressed.truncate(1)
        }
        if mode == Selection::Required && self.pressed.is_empty() {
            if let Some(item) = items.iter().find(|x| x.enabled) {
                self.pressed.push(item.id)
            }
        }
    }
    pub fn apply(&mut self, mode: Selection, event: ToggleEvent) {
        let (ToggleEvent::Focus(id) | ToggleEvent::Press(id)) = event;
        self.cursor = Some(id);
        if matches!(event, ToggleEvent::Focus(_)) {
            return;
        }
        let selected = self.pressed.contains(&id);
        if mode != Selection::Multiple {
            self.pressed.clear()
        }
        if selected && mode != Selection::Required {
            self.pressed.retain(|&x| x != id)
        } else {
            self.pressed.push(id)
        }
    }
}
impl Plasma {
    /// Roving focus is independent of activation. The owner applies events to state.
    pub fn toggle_group(
        self,
        id: &'static str,
        name: impl Into<SharedString>,
        items: &[Choice],
        state: &ToggleState,
        axis: gpui::Axis,
        width: f32,
        send: impl Fn(&ToggleEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        use crate::keyboard::{KeyGroup, RovingFocus};
        let vertical = axis == gpui::Axis::Vertical;
        let mut group = if vertical { self.column() } else { self.row() }
            .gap(px(self.space.inline_gap))
            .id(id)
            .role(Role::Group)
            .aria_label(name)
            .aria_orientation(if vertical {
                gpui::Orientation::Vertical
            } else {
                gpui::Orientation::Horizontal
            });
        let order = Rc::new(
            items
                .iter()
                .map(|x| FocusTarget {
                    id: x.id,
                    disabled: !x.enabled,
                })
                .collect::<Vec<_>>(),
        );
        let tab = stop(
            &order,
            state.cursor.or_else(|| state.pressed.first().copied()),
        );
        let handles = Rc::new(items.iter().map(|x| x.handle.clone()).collect::<Vec<_>>());
        let send = Rc::new(send);
        for item in items {
            let key = item.id;
            let (order, handles, click, focus) =
                (order.clone(), handles.clone(), send.clone(), send.clone());
            group = group.child(
                self.toggle(
                    (id, key),
                    item.label.clone(),
                    state.pressed.contains(&key),
                    item.enabled,
                )
                .w(px(width))
                .track_focus(&item.handle)
                .tab_stop(tab == Some(key))
                .on_click(move |_, w, cx| click(&ToggleEvent::Press(key), w, cx))
                .on_key_down(move |e, w, cx| {
                    if e.keystroke.modifiers.modified() || w.default_prevented() {
                        return;
                    }
                    if let Some(m) = RovingFocus::default().navigate(
                        KeyGroup {
                            axis,
                            ..Default::default()
                        },
                        &order,
                        key,
                        &e.keystroke.key,
                    ) {
                        let i = order.iter().position(|x| x.id == m.target).unwrap();
                        handles[i].focus(w, cx);
                        focus(&ToggleEvent::Focus(m.target), w, cx);
                        w.prevent_default();
                        cx.stop_propagation()
                    }
                }),
            );
        }
        group
    }
}
#[test]
fn group_modes_separate_focus_activation_and_clearing() {
    let mut s = ToggleState::default();
    s.apply(Selection::Required, ToggleEvent::Press(2));
    s.apply(Selection::Required, ToggleEvent::Press(2));
    s.apply(Selection::Multiple, ToggleEvent::Focus(8));
    assert_eq!(s.pressed, [2]);
    assert_eq!(s.cursor, Some(8));
    s.apply(Selection::Multiple, ToggleEvent::Press(8));
    assert_eq!(s.pressed, [2, 8]);
    s.apply(Selection::Multiple, ToggleEvent::Press(2));
    assert_eq!(s.pressed, [8]);
    s.apply(Selection::Optional, ToggleEvent::Press(8));
    assert!(s.pressed.is_empty());
}

/// A timed prefix buffer belongs to one view. Clear it on popup entry.
#[derive(Default)]
pub struct Typeahead {
    prefix: String,
    last: Option<std::time::Instant>,
}
impl Typeahead {
    pub fn clear(&mut self) {
        self.prefix.clear();
        self.last = None
    }
    fn append(&mut self, key: &str, now: std::time::Instant) -> bool {
        if key.chars().count() != 1 || key.trim().is_empty() {
            return false;
        }
        if self
            .last
            .is_none_or(|at| now.saturating_duration_since(at).as_millis() > 700)
        {
            self.clear()
        }
        self.last = Some(now);
        let letter = key.to_lowercase();
        if self.prefix != letter {
            self.prefix.push_str(&letter)
        }
        true
    }
    pub fn find(&mut self, items: &[Choice], current: usize, key: &str) -> Option<usize> {
        if items.is_empty() || !self.append(key, std::time::Instant::now()) {
            return None;
        }
        let start = items.iter().position(|x| x.id == current)?;
        let offset = usize::from(self.prefix.chars().count() == 1);
        (0..items.len())
            .map(|n| (start + offset + n) % items.len())
            .find(|&i| items[i].enabled && items[i].label.to_lowercase().starts_with(&self.prefix))
    }
}
#[test]
fn typeahead_times_out_and_repeated_letters_cycle() {
    let mut t = Typeahead::default();
    let now = std::time::Instant::now();
    assert!(!t.append("enter", now));
    for key in ["M", "m", "i"] {
        assert!(t.append(key, now))
    }
    assert_eq!(t.prefix, "mi");
    t.append("H", now + std::time::Duration::from_millis(701));
    assert_eq!(t.prefix, "h");
}
