use super::*;
use plasma_ui::{
    focus::{FocusTarget, Recovery},
    layer::Dialog,
    root::{Entry, RootView, Scope},
};

pub(super) struct Layers {
    pub(super) root: RootView<usize>,
    handles: [FocusHandle; 7],
    trap: FocusHandle,
}

fn targets(depth: usize) -> Vec<FocusTarget<usize>> {
    let ids: &[usize] = match depth {
        0 => &[0, 4],
        1 => &[1, 2, 6],
        _ => &[3],
    };
    ids.iter()
        .map(|&id| FocusTarget {
            id,
            disabled: false,
        })
        .collect()
}

impl Layers {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            root: RootView::new(1),
            handles: std::array::from_fn(|_| cx.focus_handle()),
            trap: cx.focus_handle(),
        }
    }
}

impl Gallery {
    fn open_layer(&mut self, owner: Scope, window: &mut Window, cx: &mut Context<Self>) {
        let depth = self.layers.root.depth();
        if depth >= 2 {
            return;
        }
        let entry = Entry {
            key: depth as u64 + 2,
            opener: if depth == 0 { 0 } else { 2 },
            initial: None,
        };
        if let Some(id) = self
            .layers
            .root
            .enter(owner, entry, &targets(depth), &targets(depth + 1))
        {
            self.layers.handles[id].focus(window, cx);
            cx.notify();
        }
    }

    fn close_layer(
        &mut self,
        request: plasma_ui::dismissal::Request,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let depth = self.layers.root.depth();
        let Some(recovery) = self
            .layers
            .root
            .dismiss_layer(request, &targets(depth.saturating_sub(1)))
        else {
            return;
        };
        match recovery {
            Recovery::Focus(id) => self.layers.handles[id].focus(window, cx),
            Recovery::Clear => window.blur(cx),
            Recovery::Keep => {}
        }
        cx.notify();
    }

    fn peers(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        use plasma_ui::dismissal::{Reason, Request};
        let owner = self.layers.root.current();
        let mut row = ui.row().gap(px(8.)).child(
            ui.button("peer", "Show panel", Action::Secondary, true)
                .track_focus(&self.layers.handles[4])
                .w(px(136.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    let entry = Entry {
                        key: 9,
                        opener: 4,
                        initial: None,
                    };
                    if let Some((_, id)) = this.layers.root.show_overlay(
                        owner,
                        entry,
                        &targets(0),
                        &[FocusTarget {
                            id: 5,
                            disabled: false,
                        }],
                        Default::default(),
                    ) {
                        this.layers.handles[id].focus(window, cx);
                        cx.notify();
                    }
                })),
        );
        if let Some(layer) = self.layers.root.overlay_at(0) {
            row = row.child(
                ui.button("hide", "Close panel", Action::Secondary, true)
                    .track_focus(&self.layers.handles[5])
                    .w(px(136.))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.close_layer(
                            Request {
                                layer,
                                reason: Reason::Close,
                            },
                            w,
                            cx,
                        )
                    })),
            );
        }
        row
    }

    pub(super) fn layers(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.column()
            .child(self.opener(ui, cx))
            .child(self.peers(ui, cx))
    }

    fn opener(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let owner = self.layers.root.current();
        ui.row().child(
            ui.button("open", "Open dialog", Action::Primary, true)
                .track_focus(&self.layers.handles[0])
                .w(px(136.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_layer(owner, window, cx);
                })),
        )
    }

    fn dialog(&self, ui: Plasma, owner: Scope, cx: &mut Context<Self>) -> Div {
        let detail = owner.key() == 3;
        let mut body = ui.column().gap(px(ui.metrics().panel_gap)).child(
            ui.label(if detail {
                "Escape returns to the opener."
            } else {
                "Tab stays inside this dialog."
            })
            .text_color(rgb(ui.palette().muted))
            .line_height(px(17.)),
        );
        if !detail {
            body = body.child(
                ui.row()
                    .gap(px(8.))
                    .child(
                        ui.button("details", "Details", Action::Secondary, true)
                            .track_focus(&self.layers.handles[2])
                            .w(px(160.))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_layer(owner, window, cx)
                            })),
                    )
                    .child(
                        ui.button("replace", "Replace", Action::Secondary, true)
                            .flex_1()
                            .track_focus(&self.layers.handles[6])
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if let Some(id) =
                                    this.layers.root.replace_dialog(owner, 3, &targets(2), None)
                                {
                                    this.layers.handles[id].focus(window, cx);
                                    cx.notify();
                                }
                            })),
                    ),
            );
        }
        let view = cx.entity().downgrade();
        let portal = plasma_ui::popup::Portal {
            host: 1,
            origin: 10,
            owner,
        };
        portal.trap(&self.layers.root, 1, &[10], owner.key(), || {
            let layer = self.layers.root.top_layer().expect("managed dialog");
            ui.dialog_actions(
                Dialog {
                    title: if detail { "Details" } else { "Focus trap" }.into(),
                    trap: &self.layers.trap,
                    close: &self.layers.handles[if detail { 3 } else { 1 }],
                },
                body,
                move |reason, window, cx| {
                    let request = plasma_ui::dismissal::Request { layer, reason };
                    let _ = view.update(cx, |this, cx| this.close_layer(request, window, cx));
                },
            )
        })
    }

    pub(super) fn compose(&self, content: Div, cx: &mut Context<Self>) -> Div {
        self.layers
            .root
            .render(self.ui, |_| content, |ui, owner| self.dialog(ui, owner, cx))
    }

    pub(super) fn fixture(&self, cx: &mut Context<Self>) -> Div {
        let ui = self.ui;
        let content = ui
            .column()
            .size_full()
            .p(px(16.))
            .gap(px(8.))
            .bg(rgb(ui.palette().background))
            .child(self.opener(ui, cx))
            .child(
                ui.button("theme", "Theme", Action::Secondary, true)
                    .w(px(136.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ui.mode = if this.ui.mode == Mode::Dark {
                            Mode::Light
                        } else {
                            Mode::Dark
                        };
                        this.ui.install(cx);
                        cx.notify();
                    })),
            )
            .child(self.peers(ui, cx));
        self.compose(content, cx)
            .font_family(std::env::var("PLASMA_TEST_FACE").unwrap_or_else(|_| "Noto Sans".into()))
    }
}
