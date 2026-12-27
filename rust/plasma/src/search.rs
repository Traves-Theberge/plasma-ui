//! Inline searchable selector from plasma/selection.blood. Source indices survive filtering.
use crate::Plasma;
use gpui::{
    App, Div, Entity, FocusHandle, FontWeight, Window, base::Button, component::input::InputState,
    div, prelude::*, px, rgb, svg,
};
use std::rc::Rc;

const ROWS: usize = 4;
#[derive(Default)]
struct Results {
    folded: Vec<String>,
    indices: Vec<usize>,
    first: usize,
}

impl Results {
    fn prepare(items: &[&str]) -> Self {
        Self {
            folded: items.iter().map(|s| s.to_lowercase()).collect(),
            indices: (0..items.len()).collect(),
            first: 0,
        }
    }
    fn filter(&mut self, query: &str) {
        let needle = query.trim().to_lowercase();
        self.first = 0;
        self.indices.clear();
        self.indices.extend(
            self.folded
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.contains(&needle).then_some(i)),
        );
    }
    fn reveal(&mut self, index: usize) -> bool {
        let Some(pos) = self.indices.iter().position(|&i| i == index) else {
            return false;
        };
        if pos < self.first {
            self.first = pos
        } else if pos >= self.first + ROWS {
            self.first = pos + 1 - ROWS
        }
        true
    }
    fn target(&self, pos: usize, key: &str) -> Option<usize> {
        let n = self.indices.len();
        if n == 0 || pos >= n {
            return None;
        }
        let next = match key {
            "up" => {
                if pos == 0 {
                    n - 1
                } else {
                    pos - 1
                }
            }
            "down" => (pos + 1) % n,
            "home" => 0,
            "end" => n - 1,
            "pageup" => pos.saturating_sub(ROWS),
            "pagedown" => (pos + ROWS).min(n - 1),
            _ => return None,
        };
        Some(self.indices[next])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectEvent {
    Open,
    Close,
    Focus(usize),
    Pick(usize),
}

pub struct SearchSelect {
    pub editor: Entity<InputState>,
    items: Vec<String>,
    results: Results,
    trigger: FocusHandle,
    handles: Vec<FocusHandle>,
    open: bool,
}

impl SearchSelect {
    pub fn new(items: &[&str], window: &mut Window, cx: &mut App) -> Self {
        Self {
            editor: cx.new(|cx| InputState::new(window, cx).placeholder("Filter devices")),
            items: items.iter().map(|s| s.to_string()).collect(),
            results: Results::prepare(items),
            trigger: cx.focus_handle(),
            handles: items.iter().map(|_| cx.focus_handle()).collect(),
            open: false,
        }
    }
    /// Call from the editor's change subscription, never during render.
    pub fn refilter(&mut self, cx: &App) {
        self.results.filter(&self.editor.read(cx).value());
    }
    /// Apply a request and return a committed source index only for a valid pick.
    pub fn apply(
        &mut self,
        event: SelectEvent,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        match event {
            SelectEvent::Open if !self.items.is_empty() => {
                self.open = true;
                self.editor.update(cx, |state, cx| state.focus(window, cx));
            }
            SelectEvent::Focus(i) if self.open && self.results.reveal(i) => {
                self.handles[i].focus(window, cx)
            }
            SelectEvent::Pick(i) if self.open && self.results.indices.contains(&i) => {
                self.open = false;
                self.trigger.focus(window, cx);
                return Some(i);
            }
            SelectEvent::Close if self.open => {
                self.open = false;
                self.trigger.focus(window, cx);
            }
            _ => (),
        }
        None
    }
}

impl Plasma {
    pub fn search_select(
        self,
        id: &'static str,
        label: &str,
        state: &SearchSelect,
        selected: usize,
        send: impl Fn(&SelectEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        use SelectEvent::*;
        let p = self.palette();
        let results = &state.results;
        let count = results.indices.len();
        let start = results.first;
        let end = (start + ROWS).min(count);
        let first = results.indices.get(start).copied();
        let last = results.indices.last().copied();
        let enabled = !state.items.is_empty();
        let open = enabled && state.open;
        let send = Rc::new(send);
        let toggle = send.clone();
        let keys = send.clone();
        let name = state
            .items
            .get(selected)
            .map(String::as_str)
            .unwrap_or(if enabled {
                "Choose an option"
            } else {
                "None available"
            });
        let arrow = if open {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><path d="M2.5 7.5L6 4.5L9.5 7.5" stroke="black" stroke-width="1.4" stroke-linecap="round" fill="none"/></svg>"#
        } else {
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><path d="M2.5 4.5L6 7.5L9.5 4.5" stroke="black" stroke-width="1.4" stroke-linecap="round" fill="none"/></svg>"#
        };
        let trigger = Button::new(id)
            .track_focus(&state.trigger)
            .disabled(!enabled)
            .accessibility_label(format!("{label}, {name}"))
            .aria_expanded(open)
            .min_h(px(self.metrics().control))
            .w_full()
            .px(px(self.space.inset))
            .bg(rgb(p.control))
            .rounded(px(self.corners.control))
            .border_1()
            .border_color(rgb(if open { p.outline } else { p.control }))
            .hover(move |s| s.bg(rgb(p.hover)))
            .focus_visible(move |s| s.border_color(rgb(p.focus)))
            .child(
                self.label(name.to_owned())
                    .flex_1()
                    .text_color(rgb(if enabled { p.text } else { p.muted }))
                    .font_weight(FontWeight::MEDIUM),
            )
            .when(enabled, |b| {
                b.child(
                    svg()
                        .size(px(12.))
                        .data(arrow.as_bytes())
                        .text_color(rgb(p.muted)),
                )
            })
            .on_click(move |_, w, cx| toggle(if open { &Close } else { &Open }, w, cx));
        let mut view = self
            .column()
            .child(trigger)
            .capture_key_down(move |event, w, cx| {
                if !enabled || event.keystroke.modifiers.modified() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                let action = match key {
                    "escape" if open => Close,
                    "up" | "down" if !open => Open,
                    _ => return,
                };
                w.prevent_default();
                cx.stop_propagation();
                keys(&action, w, cx);
            });
        if !open {
            return view;
        }
        let edit = send.clone();
        view = view.child(
            self.row()
                .child(
                    div()
                        .flex_1()
                        .capture_key_down(move |event, w, cx| {
                            if event.keystroke.modifiers.modified() {
                                return;
                            }
                            let action = match event.keystroke.key.as_str() {
                                "down" => first.map(Focus),
                                "up" => last.map(Focus),
                                "enter" => first.map(Pick),
                                _ => None,
                            };
                            if let Some(action) = action {
                                w.prevent_default();
                                cx.stop_propagation();
                                edit(&action, w, cx)
                            }
                        })
                        .child(self.input(&state.editor, "Filter devices", true)),
                )
                .child(
                    self.label(if count == 0 {
                        "No matches".into()
                    } else {
                        format!("{}–{end} of {count}", start + 1)
                    })
                    .text_color(rgb(p.muted)),
                ),
        );
        if count == 0 {
            return view;
        }
        let mut options = self
            .column()
            .gap_0()
            .p(px(self.space.tight))
            .bg(rgb(p.control))
            .rounded(px(self.corners.panel))
            .border_1()
            .border_color(rgb(p.outline));
        for pos in start..end {
            let i = results.indices[pos];
            let active = i == selected;
            let click = send.clone();
            let nav = send.clone();
            let targets = ["up", "down", "home", "end", "pageup", "pagedown"]
                .map(|key| (key, results.target(pos, key)));
            options = options.child(
                Button::new((id, i))
                    .track_focus(&state.handles[i])
                    .w_full()
                    .justify_start()
                    .min_h(px(self.metrics().control))
                    .px(px(self.space.inset))
                    .accessibility_label(state.items[i].clone())
                    .aria_selected(active)
                    .aria_position_in_set(pos + 1)
                    .aria_size_of_set(count)
                    .rounded(px(self.corners.row))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .bg(rgb(if active { p.hover } else { p.control }))
                    .hover(move |s| s.bg(rgb(p.hover)))
                    .focus_visible(move |s| s.border_color(rgb(p.focus)))
                    .child(
                        self.label(state.items[i].clone())
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if active { p.accent } else { p.text })),
                    )
                    .on_click(move |_, w, cx| click(&Pick(i), w, cx))
                    .on_key_down(move |e, w, cx| {
                        if e.keystroke.modifiers.modified() {
                            return;
                        }
                        if let Some((_, Some(index))) = targets
                            .iter()
                            .find(|(key, _)| *key == e.keystroke.key.as_str())
                        {
                            w.prevent_default();
                            cx.stop_propagation();
                            nav(&Focus(*index), w, cx)
                        }
                    }),
            );
        }
        view.child(options)
    }
}

#[cfg(test)]
mod tests {
    use super::Results;
    #[test]
    fn search_preserves_source_indices() {
        let mut r = Results::prepare(&["A", "Blue", "B", "Blue", "C", "D", "E"]);
        assert!(r.reveal(6));
        assert_eq!(r.first, 3);
        r.filter(" bLuE ");
        assert_eq!(r.first, 0);
        assert_eq!(r.indices, [1, 3]);
        assert_eq!(r.target(0, "up"), Some(3));
        assert_eq!(r.target(1, "down"), Some(1));
        assert!(!r.reveal(6));
        r.filter("absent");
        assert_eq!(r.target(0, "up"), None);
        r.filter("");
        assert_eq!(r.target(0, "pagedown"), Some(4));
    }
}
