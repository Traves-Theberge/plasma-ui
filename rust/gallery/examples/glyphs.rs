use gpui::{prelude::*, *};
use plasma_ui::{Action, Icon, Mode, Plasma, Tone};

struct Sample {
    ui: Plasma,
    pinned: bool,
    root: plasma_ui::root::RootView<usize>,
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = self.ui;
        let p = ui.palette();
        let change = plasma_ui::slot::compose_press(true, Some(false), false, |_| true).unwrap();
        let mut board = ui
            .column()
            .size_full()
            .p(px(16.))
            .gap(px(12.))
            .bg(rgb(p.background))
            .font_family(std::env::var("PLASMA_TEST_FACE").unwrap_or_else(|_| "Noto Sans".into()))
            .child(
                ui.button("theme", "Theme", Action::Primary, true)
                    .w(px(104.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mut beat = plasma_ui::schedule::Interval::new();
                        beat.start(0, 10);
                        if !change || !beat.poll(35) {
                            return;
                        }
                        this.ui.mode = if this.ui.mode == Mode::Dark {
                            Mode::Light
                        } else {
                            Mode::Dark
                        };
                        this.ui.install(cx);
                        cx.notify();
                    })),
            )
            .child(
                ui.row()
                    .h(px(16.))
                    .gap(px(12.))
                    .children(Icon::ALL.iter().map(|&icon| ui.icon(icon, p.accent))),
            )
            .child(ui.row().h(px(20.)).child(ui.status("Connected", p.success)));
        for (title, detail, tone) in [
            ("Connected", "The keyboard is ready.", Tone::Success),
            ("Paused", "Input is temporarily paused.", Tone::Warning),
            ("Disconnected", "Check the device connection.", Tone::Error),
        ] {
            board = board.child(div().h(px(56.)).child(ui.notice(title, detail, tone)));
        }
        let portal = plasma_ui::popup::Portal {
            host: 1,
            origin: 2,
            owner: self.root.current(),
        };
        let stack = div().relative().size_full().child(board);
        let stack = portal.render(&self.root, 1, &[2], 3, stack, || {
            div().absolute().right(px(16.)).top(px(16.)).child(
                ui.button("reset", "Reset", Action::Secondary, true)
                    .w(px(104.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ui.mode = Mode::Dark;
                        this.ui.install(cx);
                        cx.notify();
                    })),
            )
        });
        portal.render(&self.root, 1, &[2, 3], 4, stack, || {
            div().absolute().right(px(132.)).top(px(16.)).child(
                ui.toggle("pin", "Pin", self.pinned, true)
                    .accessibility_label("Pin device")
                    .w(px(88.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pinned = !this.pinned;
                        cx.notify()
                    })),
            )
        })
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
                        root: plasma_ui::root::RootView::new(1),
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}
