//! Private, instrumented native scene. Counting is confined to this binary.
use gpui::{prelude::*, *};
use plasma_ui::{Action, Icon, Mode, Plasma};
mod support;
use plasma_ui::{
    choices::{Choice, Presentation},
    popup::Portal,
    root::RootView,
};
use std::sync::atomic::Ordering::Relaxed;
use support::CALLS;
struct Audit {
    root: RootView<usize>,
    pinned: bool,
    selected: usize,
    items: Vec<Choice>,
    ui: Plasma,
}
impl Render for Audit {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(json) = w.debug_a11y_tree_json() {
            if let Some(path) = std::env::var_os("PLASMA_TREE") {
                std::fs::write(path, json).unwrap();
            }
        }
        let ui = self.ui;
        let p = ui.palette();
        let mut row = ui.row().h(px(36.));
        let before = CALLS.load(Relaxed);
        for (i, size) in [12., 16., 24., 32.].into_iter().enumerate() {
            row = row
                .child(ui.icon(Icon::Status, p.accent).size(px(size)))
                .child(ui.rule(("vertical", i), Axis::Vertical, i == 1));
        }
        row = row.child(ui.named_icon("connected", Icon::Status, p.success, "Connected"));
        let middle = CALLS.load(Relaxed);
        let line = ui.rule("line", Axis::Horizontal, true);
        let after = CALLS.load(Relaxed);
        eprintln!("frame {} {} {}", before, middle - before, after - middle);
        let board = ui
            .column()
            .size_full()
            .bg(rgb(p.background))
            .p(px(16.))
            .gap(px(12.))
            .child(
                ui.button("next", "Theme", Action::Primary, true)
                    .w(px(100.))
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
            .child(row)
            .child(line)
            .child(ui.separator())
            .child(
                ui.button("density", "Density", Action::Secondary, true)
                    .w(px(100.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ui.compact = !this.ui.compact;
                        this.ui.install(cx);
                        cx.notify();
                    })),
            );
        let start = CALLS.load(Relaxed);
        let toggles = ui
            .row()
            .child(
                ui.toggle("pin", "Pin", self.pinned, true)
                    .w(px(88.))
                    .accessibility_label("Pin device")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pinned = !this.pinned;
                        cx.notify()
                    })),
            )
            .child(
                ui.toggle("disabled", "Locked", true, false)
                    .w(px(88.))
                    .on_click(cx.listener(|_, _, _, _| panic!("disabled toggle"))),
            );
        let next = CALLS.load(Relaxed);
        let group = ui.choices(
            "source",
            "Source",
            &self.items,
            Some(self.selected),
            Presentation::Radio,
            cx.listener(|this, id, _, cx| {
                this.selected = *id;
                cx.notify()
            }),
        );
        let end = CALLS.load(Relaxed);
        let stack = div()
            .relative()
            .size_full()
            .child(board.child(toggles).child(group));
        let origin = Portal {
            host: 1,
            owner: self.root.current(),
            origin: 2,
        };
        let mark = CALLS.load(Relaxed);
        let stack = origin.render(&self.root, 1, &[2], 3, stack, || {
            div().absolute().top(px(16.)).right(px(16.)).child(
                ui.button("reset", "Reset", Action::Secondary, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.selected = 0;
                        this.pinned = false;
                        cx.notify()
                    })),
            )
        });
        eprintln!(
            "controls {} {} {}",
            next - start,
            end - next,
            CALLS.load(Relaxed) - mark
        );
        stack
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
                    cx.new(|cx| Audit {
                        ui,
                        root: RootView::new(1),
                        pinned: false,
                        selected: 0,
                        items: ["Keyboard", "Unavailable", "Gamepad"]
                            .into_iter()
                            .enumerate()
                            .map(|(id, label)| Choice {
                                id,
                                label: label.into(),
                                enabled: id != 1,
                                handle: cx.focus_handle(),
                            })
                            .collect(),
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}
