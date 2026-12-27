use super::*;
use plasma_ui::dismissal::{Geometry, Gesture, Pointer, Route};
use plasma_ui::{
    dismissal::{Layer, Reason, Request},
    focus::{FocusTarget, Recovery},
    placement::{Align, Edge, Insets, PlacementSpec, Rect},
    popup::ManagedPopup,
};
use std::{cell::Cell, rc::Rc};
pub(super) const CARD: ManagedPopup = ManagedPopup::new(1, 20, 21);
const ORIGIN: [FocusTarget<usize>; 1] = [FocusTarget {
    id: 20,
    disabled: false,
}];
const CHILDREN: [FocusTarget<usize>; 2] = [
    FocusTarget {
        id: 22,
        disabled: false,
    },
    FocusTarget {
        id: 23,
        disabled: false,
    },
];
pub(super) struct Anchors {
    right: bool,
    bottom: bool,
    narrow: bool,
    rtl: bool,
    edge: usize,
    align: usize,
    panel: FocusHandle,
    pub(super) gesture: Gesture,
    origin: Rc<Cell<Point<Pixels>>>,
    trigger: FocusHandle,
    first: FocusHandle,
    pub(super) scale: f32,
    missing: bool,
}
impl Anchors {
    pub fn new(cx: &mut App) -> Self {
        Self {
            right: false,
            bottom: false,
            narrow: false,
            rtl: false,
            edge: 0,
            align: 0,
            panel: cx.focus_handle(),
            gesture: Gesture::default(),
            origin: Default::default(),
            trigger: cx.focus_handle(),
            first: cx.focus_handle(),
            scale: 1.,
            missing: false,
        }
    }
}
impl Gallery {
    fn anchor_close(
        &mut self,
        layer: Layer,
        reason: Reason,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(Recovery::Focus(20)) =
            CARD.dismiss(&mut self.layers.root, Request { layer, reason }, &ORIGIN)
        {
            self.anchors.gesture.cancel();
            self.anchors.trigger.focus(w, cx);
            cx.notify();
        }
    }
    fn retire_anchor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(layer) = CARD.registered(&self.layers.root) {
            let inside = self.anchors.panel.contains_focused(w, cx);
            if CARD.unmount(&mut self.layers.root, layer, inside, &[]) == Some(Recovery::Clear) {
                w.blur(cx)
            }
        }
    }
    fn anchor_board(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let s = &self.anchors;
        let p = ui.palette();
        let m = ui.metrics();
        let pad = ui.space.block;
        let width = if s.narrow { 240. } else { 440. };
        let viewport = Rect {
            x: 0.,
            y: 0.,
            width,
            height: 212.,
        };
        let anchor = Rect {
            x: if s.right { width - 84. - pad } else { pad },
            y: if s.bottom {
                212. - m.control - pad
            } else {
                pad
            },
            width: 84.,
            height: m.control,
        };
        let spec = PlacementSpec {
            gap: m.gap,
            inset: Insets::all(pad),
            scale: s.scale,
            edge: [Edge::Below, Edge::Above, Edge::Start, Edge::End][s.edge],
            align: [Align::Start, Align::Center, Align::End][s.align],
            rtl: s.rtl,
        };
        let layer = CARD.layer(&self.layers.root);
        let request = CARD.request(&self.layers.root);
        let offer = spec.at(
            (!s.missing).then_some(anchor),
            viewport,
            (172., 52. + m.control),
        );
        let origin = s.origin.clone();
        let route = move |this: &mut Self,
                          ev: Pointer,
                          pt: Point<Pixels>,
                          w: &mut Window,
                          cx: &mut Context<Self>| {
            let local = pt - this.anchors.origin.get();
            let geo = Geometry {
                viewport,
                panel: offer.map(|o| o.rect),
                branches: &[],
            };
            match CARD.pointer(
                &this.layers.root,
                &mut this.anchors.gesture,
                geo,
                ev,
                (local.x.into(), local.y.into()),
                Some(anchor),
            ) {
                Route::Pass => return,
                Route::Consume => {}
                Route::Request(r) => this.anchor_close(r.layer, r.reason, w, cx),
            }
            cx.stop_propagation();
        };
        let mut board = div()
            .id("board")
            .child(
                canvas(move |rect, _, _| origin.set(rect.origin), |_, _, _, _| {})
                    .absolute()
                    .inset_0()
                    .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    route(this, Pointer::Down, e.position, w, cx)
                }),
            )
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, w, cx| {
                if e.pressed_button != Some(MouseButton::Left) {
                    this.anchors.gesture.cancel();
                    return;
                }
                route(this, Pointer::Move, e.position, w, cx)
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseUpEvent, w, cx| {
                    route(this, Pointer::Up, e.position, w, cx)
                }),
            )
            .on_mouse_exit(cx.listener(|this, _, _, _| this.anchors.gesture.cancel()))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.anchors.gesture.cancel()),
            )
            .overflow_hidden()
            .relative()
            .w(px(width))
            .h(px(212.))
            .flex_none()
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                let s = &mut this.anchors;
                match e.keystroke.key.as_str() {
                    "right" => s.right = true,
                    "left" => s.right = false,
                    "down" => s.bottom = true,
                    "up" => s.bottom = false,
                    "escape" if !e.keystroke.modifiers.modified() => {
                        match CARD.escape(&this.layers.root, e.is_held, s.trigger.is_focused(w)) {
                            Route::Pass => return,
                            Route::Request(r) => this.anchor_close(r.layer, r.reason, w, cx),
                            Route::Consume => {}
                        }
                    }
                    _ => return,
                }
                cx.stop_propagation();
                w.prevent_default();
                cx.notify();
            }));
        if !s.missing {
            board = board.child(
                ui.button("anchor", "Anchor", Action::Primary, true)
                    .track_focus(&s.trigger)
                    .aria_expanded(layer.is_some())
                    .absolute()
                    .left(px(anchor.x))
                    .top(px(anchor.y))
                    .w(px(84.))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        if let Some(l) = layer {
                            this.anchor_close(l, Reason::Close, w, cx)
                        } else if CARD
                            .open(
                                &mut this.layers.root,
                                request,
                                offer,
                                &ORIGIN,
                                &CHILDREN,
                                None,
                                Default::default(),
                            )
                            .is_some()
                        {
                            this.anchors.first.focus(w, cx);
                            cx.notify()
                        }
                    })),
            );
        }
        if let Some(panel) = CARD.render(
            &self.layers.root,
            1,
            if s.missing { &[] } else { &[20] },
            offer,
            |active, out| {
                let edge = match out.edge {
                    Edge::Below => "Below",
                    Edge::Above => "Above",
                    Edge::Start if !s.rtl => "Left",
                    Edge::End if s.rtl => "Left",
                    _ => "Right",
                };
                let status = match (out.flipped, out.shifted) {
                    (true, true) => "Flip + shift",
                    (true, false) => "Flipped",
                    (false, true) => "Shifted",
                    _ => "Preferred",
                };
                let card = ui
                    .panel()
                    .id("anchor-card")
                    .role(Role::Group)
                    .aria_label("Placement")
                    .size_full()
                    .track_focus(&s.panel)
                    .bg(rgb(p.control))
                    .border_color(rgb(p.outline))
                    .p(px(pad - 1.))
                    .gap(px(ui.space.inline_gap))
                    .occlude()
                    .child(
                        ui.row()
                            .justify_between()
                            .h(px(18.))
                            .child(
                                ui.label(edge)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(ui.scale.label)),
                            )
                            .child(
                                ui.label(status)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_size(px(ui.scale.caption))
                                    .text_color(rgb(p.accent)),
                            ),
                    )
                    .child(
                        ui.row()
                            .gap(px(ui.space.related))
                            .child(
                                ui.button("move", "Move", Action::Secondary, true)
                                    .flex_1()
                                    .track_focus(&s.first)
                                    .focus(move |d| d.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if CARD.layer(&this.layers.root) != Some(active) {
                                            return;
                                        }
                                        let s = &mut this.anchors;
                                        (s.right, s.bottom) = (s.bottom, !s.right);
                                        cx.notify()
                                    })),
                            )
                            .child(
                                ui.button("close-placement", "Close", Action::Secondary, true)
                                    .flex_1()
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.anchor_close(active, Reason::Close, w, cx)
                                    })),
                            ),
                    );
                div().child(card)
            },
        ) {
            board = board.child(panel);
        }
        div().child(board)
    }
    pub(super) fn placement_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let s = &self.anchors;
        let mut toolbar = ui
            .row()
            .child(
                ui.button("theme", "Theme", Action::Primary, true)
                    .w(px(96.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.ui.mode = match this.ui.mode {
                            Mode::Dark => Mode::Light,
                            Mode::Light => Mode::Contrast,
                            _ => Mode::Dark,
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
                        cx.notify()
                    })),
            )
            .child(
                ui.button("narrow", "Narrow", Action::Secondary, true)
                    .w(px(96.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.anchors.narrow = !this.anchors.narrow;
                        cx.notify()
                    })),
            )
            .gap(px(8.))
            .h(px(28.))
            .items_start();
        let mut page = ui.column().gap(px(10.));
        if !self.root_fixture {
            toolbar = toolbar.child(
                ui.toggle("mirror", "RTL", s.rtl, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.anchors.rtl = !this.anchors.rtl;
                        cx.notify()
                    })),
            );
            let mut edges = ui.row();
            for (i, label) in ["Below", "Above", "Start", "End"].into_iter().enumerate() {
                edges = edges.child(ui.toggle(("edge", i), label, i == s.edge, true).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.anchors.edge = i;
                        cx.notify()
                    }),
                ))
            }
            for (i, label) in ["Align start", "Center", "Align end"]
                .into_iter()
                .enumerate()
            {
                edges = edges.child(
                    ui.toggle(("alignment", i), label, i == s.align, true)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.anchors.align = i;
                            cx.notify()
                        })),
                )
            }
            page = page.child(edges);
        }
        page = page.child(toolbar).child(self.anchor_board(ui, cx));
        if !self.root_fixture {
            page = page.child(
                ui.row()
                    .child(
                        ui.button(
                            "replace-anchor",
                            "Replace anchor",
                            Action::Secondary,
                            !s.missing,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.retire_anchor(w, cx);
                            this.anchors.trigger = cx.focus_handle();

                            cx.notify()
                        })),
                    )
                    .child(
                        ui.button(
                            "remove-anchor",
                            if s.missing {
                                "Restore anchor"
                            } else {
                                "Remove anchor"
                            },
                            Action::Secondary,
                            true,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.retire_anchor(w, cx);
                            this.anchors.missing = !this.anchors.missing;

                            cx.notify()
                        })),
                    ),
            );
        }
        page
    }
}
