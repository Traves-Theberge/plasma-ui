use gpui::{prelude::*, *};
use plasma_ui::{
    Action, CheckState, Mode, Plasma,
    choices::{Choice, Selection, ToggleState},
};
mod support;
use std::sync::atomic::Ordering::Relaxed;
use support::CALLS;
struct Board {
    ui: Plasma,
    checked: bool,
    state: ToggleState,
    items: Vec<Choice>,
}
impl Render for Board {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(path) = std::env::var_os("PLASMA_TREE") {
            if let Some(json) = w.debug_a11y_tree_json() {
                std::fs::write(path, json).unwrap()
            }
        }
        let ui = self.ui;
        let state = if self.checked {
            CheckState::Checked
        } else {
            CheckState::Unchecked
        };
        let change = |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
            this.checked = !this.checked;
            cx.notify()
        };
        let tools = ui
            .row()
            .items_start()
            .h(px(28.))
            .gap(px(8.))
            .child(
                ui.button("theme", "Theme", Action::Primary, true)
                    .w(px(96.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ui.mode = match this.ui.mode {
                            Mode::Dark => Mode::Light,
                            Mode::Light => Mode::Contrast,
                            Mode::Contrast => Mode::Dark,
                        };
                        this.ui.install(cx);
                        cx.notify()
                    })),
            )
            .child(
                ui.button("density", "Density", Action::Secondary, true)
                    .w(px(96.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ui.compact = !this.ui.compact;
                        this.ui.install(cx);
                        cx.notify()
                    })),
            );
        let before = CALLS.load(Relaxed);
        let check = ui
            .checkbox("check", "Include local files", state, true)
            .on_click(cx.listener(change));
        let mixed = ui
            .checkbox("mixed", "Some files selected", CheckState::Mixed, true)
            .on_click(cx.listener(change));
        let locked = ui
            .checkbox("locked", "Protected files", CheckState::Checked, false)
            .on_click(cx.listener(|_, _, _, _| panic!("disabled")));
        let wrapped = ui
            .checkbox(
                "long",
                "Include files from the shared project directory",
                state,
                true,
            )
            .on_click(cx.listener(change));
        let mid = CALLS.load(Relaxed);
        let group = ui.toggle_group(
            "group",
            "Devices",
            &self.items,
            &self.state,
            Axis::Horizontal,
            96.,
            cx.listener(|this, e, _, cx| {
                this.state.apply(Selection::Multiple, *e);
                cx.notify()
            }),
        );
        eprintln!(
            "frame {} {} {}",
            before,
            mid - before,
            CALLS.load(Relaxed) - mid
        );
        ui.column()
            .size_full()
            .bg(rgb(ui.palette().background))
            .p(px(16.))
            .gap(px(10.))
            .font_family(std::env::var("PLASMA_TEST_FACE").unwrap_or_else(|_| "Noto Sans".into()))
            .child(tools)
            .child(check)
            .child(mixed)
            .child(locked)
            .child(div().h(px(28.)).child(group))
            .child(div().w(px(206.)).child(wrapped))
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
                    cx.new(|cx| Board {
                        ui,
                        checked: false,
                        state: ToggleState {
                            pressed: vec![0],
                            cursor: None,
                        },
                        items: ["Keyboard", "Unavailable", "Mouse"]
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
