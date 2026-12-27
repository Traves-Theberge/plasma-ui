//! Fixed geometry for comparison with visual/sample. All styles come from Plasma.
use gpui::{prelude::*, *};
use plasma_ui::{Action, Mode, Plasma};

struct Sample {
    ui: Plasma,
    pinned: bool,
    alerts: bool,
    sound: bool,
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sample = div()
            .font_family(std::env::var("PLASMA_TEST_FACE").unwrap_or_else(|_| "Noto Sans".into()))
            .size_full()
            .flex()
            .flex_col()
            .p(px(16.))
            .gap(px(8.))
            .bg(rgb(self.ui.palette().background));
        for compact in [false, true] {
            let ui = Plasma { compact, ..self.ui };
            let row = || ui.row().gap(px(8.));
            let pin = || {
                cx.listener(|this, _, _, cx| {
                    this.pinned = !this.pinned;
                    cx.notify();
                })
            };
            let button = |name: &'static str, kind| {
                ui.button(name, name, kind, true)
                    .w(px(104.))
                    .on_click(pin())
            };
            let toggle = |name: &'static str, pressed| {
                ui.toggle(name, name, pressed, true)
                    .w(px(104.))
                    .on_click(pin())
            };
            sample = sample.child(
                div()
                    .id(if compact { "compact" } else { "regular" })
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        row()
                            .child(
                                ui.button("theme", "Theme", Action::Primary, true)
                                    .w(px(104.))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.ui.mode = match this.ui.mode {
                                            Mode::Dark => Mode::Light,
                                            Mode::Light => Mode::Contrast,
                                            Mode::Contrast => Mode::Dark,
                                        };
                                        this.ui.install(cx);
                                        cx.notify();
                                    })),
                            )
                            .child(button("Normal", Action::Secondary))
                            .child(button("Quiet", Action::Quiet))
                            .child(
                                ui.button("disabled", "Disabled", Action::Primary, false)
                                    .w(px(104.))
                                    .on_click(pin()),
                            ),
                    )
                    .child(
                        row()
                            .child(button("Delete", Action::Danger))
                            .child(button("Warning", Action::Warning))
                            .child(toggle("Pin", self.pinned))
                            .child(toggle("Follow", !self.pinned)),
                    ),
            );
        }
        let compact = Plasma {
            compact: true,
            ..self.ui
        };
        let alerts = || {
            cx.listener(|this, value: &bool, _, cx| {
                this.alerts = *value;
                cx.notify();
            })
        };
        let sound = || {
            cx.listener(|this, value: &bool, _, cx| {
                this.sound = *value;
                cx.notify();
            })
        };
        sample
            .child(self.ui.switch_row(
                "alerts",
                "Notifications",
                "Show alerts for new messages.",
                self.alerts,
                true,
                alerts(),
            ))
            .child(
                self.ui
                    .switch_row("locked", "Managed setting", "", true, false, alerts()),
            )
            .child(compact.switch_row(
                "sound",
                "Sound",
                "Play a tone when an alert arrives.",
                self.sound,
                true,
                sound(),
            ))
            .child(compact.switch_row("offline", "Offline mode", "", false, false, sound()))
    }
}

fn main() {
    gpui::application()
        .with_assets(gpui::assets::Assets)
        .run(|cx| {
            gpui::init(cx);
            let ui = Plasma::default();
            ui.install(cx);
            let bounds = Bounds::centered(None, size(px(472.), px(334.)), cx);
            gpui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                move |_, cx| {
                    cx.new(|_| Sample {
                        ui,
                        pinned: false,
                        alerts: false,
                        sound: true,
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}
