use super::*;
pub(super) struct Demo {
    system: std::rc::Rc<WindowTextSystem>,
    two: bool,
    emoji: Option<SharedString>,
}
impl Demo {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            system: window.text_system().clone(),
            two: true,
            emoji: cx
                .text_system()
                .all_font_names()
                .into_iter()
                .find(|s| s == "Symbola")
                .map(Into::into),
        }
    }
}
impl Gallery {
    pub(super) fn typography(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let family = gpui::component::theme::Theme::global(cx)
            .font_family
            .clone();
        let emoji = self
            .typography
            .emoji
            .clone()
            .unwrap_or_else(|| family.clone());
        let launch = ui.text_runs(&[("Launch ", family.clone()), ("🚀", emoji.clone())]);
        let text=ui.text_runs(&[
            ("Studio notes for Café — ",family.clone()),
            ("👩‍💻",emoji),
            (" Edit the session, check the mix and save a copy. The original text stays available to screen readers, even when the preview is cut short.",family.clone()),
        ]);
        let metrics = text.measure(&self.typography.system);
        let two = self.typography.two;
        ui.column()
            .font_family(family)
            .gap(px(ui.space.block))
            .child(
                ui.row()
                    .child(
                        ui.toggle("lines", "Two lines", two, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.typography.two = !this.typography.two;
                                cx.notify();
                            })),
                    )
                    .child(ui.label(format!(
                        "Full width {:.1} pt · ascent {:.1} · descent {:.1}",
                        metrics.width, metrics.ascent, metrics.descent
                    ))),
            )
            .child(launch.fitted("launch", 1))
            .child(ui.label("קיצורים · Shortcuts"))
            .child(
                div()
                    .w_full()
                    .max_w(px(390.))
                    .child(text.fitted("sample", if two { 2 } else { 1 })),
            )
    }
}
