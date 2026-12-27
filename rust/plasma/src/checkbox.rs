//! Controlled checkbox from plasma/controls.blood `checkbox_with`.

use super::{
    Plasma,
    tokens::{BUTTON_LEADING, Interaction, Palette},
};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, Interactivity, SharedString,
    StyleRefinement, Window,
    base::{Checkbox as BaseCheckbox, CheckboxState as BaseCheckState},
    div,
    prelude::*,
    px, rgb, svg,
};

const INDICATOR: f32 = 16.0;
const CHECK: f32 = 12.0;
const DASH_WIDTH: f32 = 10.0;
const DASH_HEIGHT: f32 = 2.0;
const CHECK_SVG: &str = concat!(
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 12 12" "#,
    r#"fill="none" stroke="black" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">"#,
    r#"<path d="M1.5 6L4.5 9L10.5 3"/></svg>"#,
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    #[default]
    Unchecked,
    Checked,
    Mixed,
}

impl CheckState {
    fn active(self) -> bool {
        !matches!(self, Self::Unchecked)
    }

    fn base_state(self) -> BaseCheckState {
        match self {
            Self::Unchecked => BaseCheckState::Unchecked,
            Self::Checked => BaseCheckState::Checked,
            Self::Mixed => BaseCheckState::Indeterminate,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MarkColors {
    bg: u32,
    border: u32,
    ink: u32,
}

fn mark_colors(state: CheckState, enabled: bool, palette: Palette) -> MarkColors {
    let active = state.active();
    let fill = if enabled {
        palette.accent
    } else {
        palette.muted
    };
    MarkColors {
        bg: if active { fill } else { palette.background },
        border: if active { fill } else { palette.muted },
        ink: palette.active_thumb,
    }
}

fn label_ink(enabled: bool, palette: Palette) -> u32 {
    if enabled { palette.text } else { palette.muted }
}

/// A controlled Plasma checkbox. The host owns the state and applies the next
/// value from the click listener, including how to resolve `Mixed`.
pub struct Checkbox {
    inner: BaseCheckbox,
    enabled: bool,
}

impl Checkbox {
    /// Sets the activation handler for pointer clicks, Enter and Space.
    /// Disabled checkboxes ignore it and are skipped by Tab traversal.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        if self.enabled {
            self.inner = self
                .inner
                .on_change(move |_, event, window, cx| handler(event, window, cx));
        }
        self
    }

    /// Uses a caller-owned focus handle instead of keyed state.
    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.inner = self.inner.track_focus(focus_handle);
        self
    }

    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.inner = self.inner.tab_index(tab_index);
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.inner = self.inner.tab_stop(tab_stop);
        self
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl ParentElement for Checkbox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.inner.extend(elements);
    }
}

impl InteractiveElement for Checkbox {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl StatefulInteractiveElement for Checkbox {}

impl IntoElement for Checkbox {
    type Element = <BaseCheckbox as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.inner.into_element()
    }
}

impl Plasma {
    /// A controlled, full-row checkbox. Keep the ID stable across updates.
    /// The full label is the click target, wraps beside the 16 px mark and is
    /// exposed as the accessible name. The host calls `cx.notify()` after
    /// applying the requested state.
    pub fn checkbox(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: CheckState,
        enabled: bool,
    ) -> Checkbox {
        let p = self.palette();
        let m = self.metrics();
        let stroke = Interaction::default().stroke;
        let label = label.into();
        let colors = mark_colors(state, enabled, p);

        let mut mark = div()
            .w(px(INDICATOR))
            .h(px(INDICATOR))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(self.corners.control))
            .border(px(stroke))
            .border_color(rgb(colors.border))
            .bg(rgb(colors.bg));
        match state {
            CheckState::Unchecked => {}
            CheckState::Checked => {
                mark = mark.child(
                    svg()
                        .data(CHECK_SVG.as_bytes())
                        .size(px(CHECK))
                        .flex_none()
                        .text_color(rgb(colors.ink)),
                );
            }
            CheckState::Mixed => {
                mark = mark.child(
                    div()
                        .w(px(DASH_WIDTH))
                        .h(px(DASH_HEIGHT))
                        .rounded(px(self.corners.mark))
                        .bg(rgb(colors.ink)),
                );
            }
        }

        let row = div()
            .w_full()
            .min_h(px((m.control - 2. * stroke).max(0.)))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(m.gap))
            .px(px((self.space.row - stroke).max(0.)))
            .py(px((m.row_pad - stroke).max(0.)))
            .child(mark)
            .child(
                self.label(label.clone())
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(self.scale.label))
                    .line_height(px(self.scale.label + BUTTON_LEADING))
                    .text_color(rgb(label_ink(enabled, p))),
            );

        let focus = p.focus;
        let inner = BaseCheckbox::new(id)
            .state(state.base_state())
            .disabled(!enabled)
            .tab_stop(enabled)
            .accessibility_label(label)
            .w_full()
            .min_h(px(m.control))
            .flex_none()
            .rounded(px(self.corners.control))
            .border(px(stroke))
            .border_color(gpui::transparent_black())
            .when(enabled, move |checkbox| {
                checkbox
                    .active(move |style| style.border_color(rgb(focus)))
                    .focus_visible(move |style| style.border_color(rgb(focus)))
            })
            .child(row);

        Checkbox { inner, enabled }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_map_to_base_semantics() {
        assert_eq!(CheckState::default(), CheckState::Unchecked);
        assert!(!CheckState::Unchecked.active());
        assert!(CheckState::Checked.active());
        assert!(CheckState::Mixed.active());
        assert_eq!(
            CheckState::Unchecked.base_state(),
            BaseCheckState::Unchecked
        );
        assert_eq!(CheckState::Checked.base_state(), BaseCheckState::Checked);
        assert_eq!(
            CheckState::Mixed.base_state(),
            BaseCheckState::Indeterminate
        );
    }

    #[test]
    fn mark_colors_follow_blood_checked_and_disabled_rules() {
        let p = Plasma::default().palette();
        let checked = mark_colors(CheckState::Checked, true, p);
        assert_eq!(
            checked,
            MarkColors {
                bg: p.accent,
                border: p.accent,
                ink: p.active_thumb,
            }
        );
        assert_eq!(mark_colors(CheckState::Mixed, true, p), checked);
        assert_eq!(
            mark_colors(CheckState::Unchecked, true, p),
            MarkColors {
                bg: p.background,
                border: p.muted,
                ink: p.active_thumb,
            }
        );
        assert_eq!(
            mark_colors(CheckState::Mixed, false, p),
            MarkColors {
                bg: p.muted,
                border: p.muted,
                ink: p.active_thumb,
            }
        );
        assert_eq!(label_ink(true, p), p.text);
        assert_eq!(label_ink(false, p), p.muted);
    }

    #[test]
    fn indicator_and_marks_match_blood_geometry() {
        assert_eq!((INDICATOR, CHECK), (16.0, 12.0));
        assert_eq!((DASH_WIDTH, DASH_HEIGHT), (10.0, 2.0));
        assert!(CHECK_SVG.contains("M1.5 6L4.5 9L10.5 3"));
        assert!(CHECK_SVG.contains("stroke-width=\"1.6\""));
        assert!(CHECK_SVG.contains("stroke-linecap=\"round\""));
        assert!(CHECK_SVG.contains("stroke-linejoin=\"round\""));
    }
}
