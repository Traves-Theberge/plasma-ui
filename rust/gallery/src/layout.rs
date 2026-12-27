use super::*;

const GALLERY_CHROME: f32 = 176.0 + 1.0 + 2.0 * 20.0 + 2.0 * 18.0;

pub(super) struct Demo {
    width: f32,
    keyboard: bool,
    mouse: bool,
}

impl Demo {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let demo = Self {
            width: f32::from(window.viewport_size().width),
            keyboard: true,
            mouse: true,
        };
        cx.observe_window_bounds(window, |this: &mut Gallery, window, cx| {
            let width = f32::from(window.viewport_size().width);
            if this.layout.width != width {
                this.layout.width = width;
                cx.notify();
            }
        })
        .detach();
        demo
    }
}

impl Gallery {
    pub(super) fn layout(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        use plasma_ui::layout::{Adaptive, Container, Insets};

        let p = ui.palette();
        let keyboard = self.layout.keyboard;
        let mouse = self.layout.mouse;
        let offer = self.layout.width - GALLERY_CHROME - 2.0;
        let pane = Container::new(offer, Insets::xy(ui.space.panel, ui.space.block));
        let flow = Adaptive {
            row_min: 448.0,
            row_gap: 12.0,
            column_gap: 8.0,
        };
        let wide = pane.fits(flow.row_min);
        let status = if keyboard && mouse {
            ("Ready", p.success)
        } else if keyboard || mouse {
            ("Partial", p.warning)
        } else {
            ("No inputs", p.muted)
        };
        let reset = ui
            .button(
                "layout-reset",
                "Reset",
                Action::Secondary,
                !(keyboard && mouse),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.layout.keyboard = true;
                this.layout.mouse = true;
                cx.notify();
            }));
        let controls = pane.adaptive("layout-flow", flow, |axis, group| {
            let stacked = axis == gpui::Axis::Vertical;
            let slot = |content: gpui::base::Switch| {
                if stacked {
                    div().w_full().min_w_0().child(content)
                } else {
                    div().flex_1().min_w_0().child(content)
                }
            };
            group
                .child(slot(ui.switch_row(
                    "layout-keyboard",
                    "Keyboard",
                    "Game controls and shortcuts.",
                    keyboard,
                    true,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.layout.keyboard = *checked;
                        cx.notify();
                    }),
                )))
                .child(slot(ui.switch_row(
                    "layout-mouse",
                    "Mouse",
                    "Movement and buttons.",
                    mouse,
                    true,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.layout.mouse = *checked;
                        cx.notify();
                    }),
                )))
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .rounded(px(ui.corners.panel))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(ui.space.panel))
                    .pt(px(ui.space.block))
                    .pb(px(ui.space.inline_gap))
                    .child(
                        ui.label("Session preview")
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui.status(status.0, status.1)),
            )
            .child(ui.separator())
            .child(controls)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(ui.space.inline_gap))
                    .px(px(ui.space.panel))
                    .pb(px(ui.space.block))
                    .child(
                        ui.label(format!(
                            "{} · {:.0} pt",
                            if wide { "Two columns" } else { "Stacked" },
                            pane.width()
                        ))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(ui.scale.caption))
                        .text_color(rgb(p.muted)),
                    )
                    .child(reset),
            )
    }
}
