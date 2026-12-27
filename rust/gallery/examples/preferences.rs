use gpui::{
    component::{input::InputState, slider::SliderState},
    prelude::*,
    *,
};
use plasma_ui::{Action, Mode, Plasma};

struct Gallery {
    ui: Plasma,
    name: Entity<InputState>,
    level: Entity<SliderState>,
    alerts: bool,
    pinned: bool,
    preview: String,
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = self.ui;
        let p = ui.palette();
        let level = self.level.read(cx).value().start();
        let caption = |text| ui.label(text).text_color(rgb(p.muted));
        let line = |title, description| {
            ui.row()
                .min_h(px(ui.metrics().detail))
                .px(px(ui.space.row))
                .justify_between()
                .child(
                    ui.column()
                        .gap_0()
                        .child(
                            ui.label(title)
                                .text_size(px(ui.scale.label))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(caption(description)),
                )
        };
        let mut modes = ui.row();
        for (name, mode) in [
            ("Dark", Mode::Dark),
            ("Light", Mode::Light),
            ("Contrast", Mode::Contrast),
        ] {
            modes = modes.child(
                ui.button(
                    name,
                    name,
                    if mode == ui.mode {
                        Action::Primary
                    } else {
                        Action::Secondary
                    },
                    true,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.ui.mode = mode;
                    this.ui.install(cx);
                    cx.notify();
                })),
            );
        }
        ui.column()
            .size_full()
            .bg(rgb(p.background))
            .text_color(rgb(p.text))
            .items_center()
            .justify_center()
            .child(
                ui.column()
                    .w_full()
                    .max_w(px(660.))
                    .p(px(24.))
                    .gap(px(ui.space.panel))
                    .child(
                        ui.row()
                            .justify_between()
                            .child(
                                ui.column()
                                    .gap_0()
                                    .child(
                                        ui.label("PLASMA   /   GPUI KIT")
                                            .text_size(px(ui.scale.caption))
                                            .text_color(rgb(p.accent))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        ui.label("Workspace preferences")
                                            .text_size(px(21.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    ),
                            )
                            .child(modes),
                    )
                    .child(
                        ui.panel()
                            .child(
                                line("Workspace name", "Use a short name for the sidebar.").child(
                                    div().w(px(236.)).child(ui.input(
                                        &self.name,
                                        "Workspace name",
                                        true,
                                    )),
                                ),
                            )
                            .child(ui.separator())
                            .child(ui.switch_row(
                                "density",
                                "Compact rows",
                                "Reduce spacing between controls.",
                                self.ui.compact,
                                true,
                                cx.listener(|this, checked: &bool, _, cx| {
                                    this.ui.compact = *checked;
                                    cx.notify();
                                }),
                            ))
                            .child(ui.separator())
                            .child(
                                line("Keep in sidebar", "Pin this workspace above recent items.")
                                    .child(
                                        ui.toggle("pin", "Pin workspace", self.pinned, true)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.pinned = !this.pinned;
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        ui.panel()
                            .child(ui.switch_row(
                                "notify",
                                "Notifications",
                                "Allow sounds for new messages.",
                                self.alerts,
                                true,
                                cx.listener(|this, checked: &bool, _, cx| {
                                    this.alerts = *checked;
                                    cx.notify();
                                }),
                            ))
                            .child(ui.separator())
                            .child(
                                line("Volume", "Adjust the notification sound level.").child(
                                    ui.row()
                                        .child(div().w(px(180.)).child(ui.slider(
                                            &self.level,
                                            "Volume",
                                            self.alerts,
                                        )))
                                        .child(
                                            ui.label(format!("{level:.0}%"))
                                                .w(px(40.))
                                                .text_right()
                                                .text_color(rgb(if self.alerts {
                                                    p.accent
                                                } else {
                                                    p.muted
                                                })),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        ui.row()
                            .justify_between()
                            .child(ui.label(self.preview.clone()).text_color(rgb(p.muted)))
                            .child(
                                ui.row()
                                    .child(ui.button("sync", "Sync", Action::Secondary, false))
                                    .child(
                                        ui.button("preview", "Snapshot", Action::Primary, true)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let sound = if this.alerts {
                                                    format!(
                                                        "{:.0}%",
                                                        this.level.read(cx).value().start()
                                                    )
                                                } else {
                                                    "Muted".to_owned()
                                                };
                                                this.preview = format!(
                                                    "Snapshot   ·   {}  ·  {}  ·  {}",
                                                    this.name
                                                        .read(cx)
                                                        .value()
                                                        .chars()
                                                        .take(20)
                                                        .collect::<String>(),
                                                    if this.pinned { "Pinned" } else { "Recent" },
                                                    sound
                                                );
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    ),
            )
    }
}

fn main() {
    gpui::application()
        .with_assets(gpui::assets::Assets)
        .run(|cx| {
            gpui::init(cx);
            let ui = Plasma::default();
            ui.install(cx);
            let bounds = Bounds::centered(None, size(px(720.), px(560.)), cx);
            gpui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let name = cx.new(|cx| InputState::new(window, cx).default_value("Studio"));
                    let level = cx.new(|_| {
                        SliderState::new()
                            .min(0.)
                            .max(100.)
                            .step(1.)
                            .default_value(65.)
                    });
                    cx.new(|cx| {
                        cx.observe(&level, |_, _, cx| cx.notify()).detach();
                        Gallery {
                            ui,
                            name,
                            level,
                            alerts: true,
                            pinned: false,
                            preview: "Local preview only".into(),
                        }
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}
