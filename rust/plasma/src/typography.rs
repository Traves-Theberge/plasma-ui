//! GPUI shapes text for the active window. Width is measured before clipping.
use super::Plasma;
use gpui::{
    Div, ElementId, SharedString, Stateful, TextRun, WindowTextSystem, font, prelude::*, px, rgb,
};
pub struct LabelMetrics {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

fn single_line(text: SharedString) -> SharedString {
    if text.contains(['\n', '\r']) {
        text.replace(['\n', '\r'], " ").into()
    } else {
        text
    }
}

/// Explicit font runs keep measurement and painting on the same font stack.
/// Pass complete grapheme clusters to each run.
pub struct Label {
    text: SharedString,
    runs: Vec<TextRun>,
    size: f32,
}

impl Plasma {
    pub fn text_runs(self, parts: &[(&str, SharedString)]) -> Label {
        let mut text = String::new();
        let mut runs = Vec::new();
        for (part, family) in parts {
            if part.is_empty() {
                continue;
            }
            let part = single_line((*part).to_owned().into());
            text.push_str(&part);
            runs.push(TextRun {
                len: part.len(),
                font: font(family.clone()),
                color: rgb(self.palette().text).into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }
        Label {
            text: text.into(),
            runs,
            size: self.scale.body,
        }
    }
}

impl Label {
    pub fn measure(&self, system: &WindowTextSystem) -> LabelMetrics {
        let shaped = system.shape_line(self.text.clone(), px(self.size), &self.runs, None);
        LabelMetrics {
            width: shaped.width.into(),
            ascent: shaped.ascent.into(),
            descent: shaped.descent.into(),
        }
    }
    pub fn fitted(self, id: impl Into<ElementId>, lines: usize) -> Stateful<Div> {
        gpui::div()
            .text_size(px(self.size))
            .w_full()
            .line_height(px(self.size + 5.))
            .line_clamp(lines.max(1))
            .text_ellipsis()
            .overflow_hidden()
            .id(id)
            .aria_label(self.text.clone())
            .child(gpui::StyledText::new(self.text).with_runs(self.runs))
    }
}

#[cfg(test)]
mod tests {
    use super::single_line;
    #[test]
    fn preserves_unicode_sequences_before_shaping() {
        assert_eq!(single_line("Café\n👩‍💻".into()).as_ref(), "Café 👩‍💻");
    }
}
