//! Controlled fields and inline feedback from plasma/forms.blood and controls.blood.
use super::{Action, Plasma, mix, tokens::Interaction};
use gpui::{
    App, Div, Entity, FontWeight, SharedString, Window, component::input::InputState, div,
    prelude::*, px, rgb,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldNote<'a> {
    #[default]
    None,
    Help(&'a str),
    Error(&'a str),
}

impl FieldNote<'_> {
    fn message(self) -> Option<String> {
        match self {
            Self::None | Self::Error("") | Self::Help("") => None,
            Self::Error(text) => Some(format!("Error: {text}")),
            Self::Help(text) => Some(text.to_owned()),
        }
    }
}

fn neighbors(index: usize, count: usize) -> Option<[usize; 2]> {
    if index >= count {
        return None;
    }
    Some([
        if index == 0 { count - 1 } else { index - 1 },
        (index + 1) % count,
    ])
}

impl Plasma {
    pub fn tone(self, tone: Tone) -> u32 {
        let p = self.palette();
        match tone {
            Tone::Info => p.accent,
            Tone::Success => p.success,
            Tone::Warning => p.warning,
            Tone::Error => p.error,
        }
    }

    pub fn status(self, label: impl Into<SharedString>, color: u32) -> Div {
        self.row()
            .gap(px(self.space.icon))
            .child(div().size(px(6.)).flex_none().rounded_full().bg(rgb(color)))
            .child(
                self.label(label)
                    .text_color(rgb(color))
                    .font_weight(FontWeight::MEDIUM),
            )
    }

    pub fn notice(
        self,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        tone: Tone,
    ) -> Div {
        let detail = detail.into();
        let color = self.tone(tone);
        self.row()
            .items_start()
            .gap(px(self.space.group))
            .p(px(self.metrics().inset))
            .bg(rgb(mix(
                self.palette().surface,
                color,
                Interaction::default().notice_mix,
            )))
            .rounded(px(self.corners.control))
            .child(
                div()
                    .flex_none()
                    .w(px(3.))
                    .h(px(if detail.is_empty() { 18. } else { 36. }))
                    .rounded(px(self.corners.stripe))
                    .bg(rgb(color)),
            )
            .child(
                self.column()
                    .flex_1()
                    .gap(px(self.space.tight))
                    .child(
                        self.label(title)
                            .line_height(px(self.scale.label + 5.))
                            .text_size(px(self.scale.label))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(color)),
                    )
                    .when(!detail.is_empty(), |copy| {
                        copy.child(self.label(detail).line_height(px(self.scale.body + 5.)))
                    }),
            )
    }

    pub fn field(
        self,
        state: &Entity<InputState>,
        label: impl Into<SharedString>,
        note: FieldNote<'_>,
        enabled: bool,
    ) -> Div {
        let label = label.into();
        let message = note.message();
        let accessible = match &message {
            Some(text) => format!("{label}, {text}").into(),
            None => label.clone(),
        };
        let p = self.palette();
        self.column()
            .w_full()
            .child(
                self.label(label)
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(self.scale.label)),
            )
            .child(self.input(state, accessible, enabled))
            .when_some(message, |column, text| {
                column.child(self.label(text).text_color(rgb(
                    if matches!(note, FieldNote::Error(_)) {
                        p.error
                    } else {
                        p.muted
                    },
                )))
            })
    }

    /// Inline previous/next selection for small lists. The host owns the index.
    pub fn picker(
        self,
        id: &'static str,
        label: impl Into<SharedString>,
        items: &[&str],
        index: usize,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        let label = label.into();
        let targets = neighbors(index, items.len());
        let caption = if targets.is_some() {
            format!("{label}   {} of {}", index + 1, items.len()).into()
        } else {
            label.clone()
        };
        let current = items.get(index).copied().unwrap_or(if items.is_empty() {
            "None available"
        } else {
            "Selection unavailable"
        });
        let mut row = self.row().gap(px(self.space.related)).child(
            self.column()
                .flex_1()
                .child(
                    self.label(caption)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(self.palette().muted)),
                )
                .child(
                    self.label(current.to_owned())
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(self.scale.label)),
                ),
        );
        if let Some(targets) = targets {
            let pick = Rc::new(pick);
            for (i, name) in ["Previous", "Next"].into_iter().enumerate() {
                let handler = pick.clone();
                row = row.child(
                    self.button((id, i), name, Action::Secondary, items.len() > 1)
                        .accessibility_label(format!("{name} {label}"))
                        .on_click(move |_, window, cx| handler(&targets[i], window, cx)),
                );
            }
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::{FieldNote, neighbors};
    #[test]
    fn field_note_preserves_error_cue() {
        assert_eq!(
            FieldNote::Error("Required").message().as_deref(),
            Some("Error: Required")
        );
        assert_eq!(FieldNote::Help("").message(), None);
        assert_eq!(FieldNote::Error("").message(), None);
    }
    #[test]
    fn picker_handles_missing_and_wrapping_selections() {
        assert_eq!(neighbors(0, 0), None);
        assert_eq!(neighbors(3, 3), None);
        assert_eq!(neighbors(0, 1), Some([0, 0]));
        assert_eq!(neighbors(0, 3), Some([2, 1]));
        assert_eq!(neighbors(2, 3), Some([1, 0]));
    }
}
