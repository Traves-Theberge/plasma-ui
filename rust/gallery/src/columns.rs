//! Blood gallery's Visible columns example. The window owns the data.
use super::*;
use plasma_ui::{
    dismissal::{Geometry, Gesture, Pointer, Request, Route},
    focus::{FocusTarget, Recovery},
    placement::{Align, Insets, Placed, PlacementSpec, Rect},
    popup::{ManagedPopup, Popover, PopoverEvent, PopoverMode},
};
const OPEN: usize = 1;
const CLOSE: usize = 2;
const DATES: usize = 3;
const SIZES: usize = 4;
const LOCK: usize = 5;
fn live(id: usize) -> FocusTarget<usize> {
    FocusTarget {
        id,
        disabled: false,
    }
}

pub(super) struct Columns {
    handles: [FocusHandle; 8],
    modal: bool,
    locked: bool,
    dates: bool,
    sizes: bool,
    gesture: Gesture,
}
impl Columns {
    pub fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let handles = std::array::from_fn(|_| cx.focus_handle());
        cx.on_focus_out(&handles[0], w, |this, _, w, cx| {
            // Read the committed focus path once GPUI finishes dispatching.
            let pop = this.columns.pop();
            let Some(expected) = pop.layer(&this.layers.root) else {
                return;
            };
            let view = cx.entity().downgrade();
            w.on_next_frame(move |w, cx| {
                let _ = view.update(cx, |this, cx| {
                    if let Some(r) =
                        pop.departure(&this.layers.root, &this.columns.handles[0], false, w, cx)
                        && r.layer == expected
                    {
                        this.finish_columns(r, w, cx);
                    }
                });
            });
            cx.notify();
        })
        .detach();
        cx.observe_window_activation(w, |this, _, _| this.columns.gesture.cancel())
            .detach();
        cx.observe_window_bounds(w, |this, w, cx| {
            this.columns.gesture.cancel();
            let pop = this.columns.pop();
            if let Some(layer) = pop.registered(&this.layers.root)
                && this.column_rects(w).2.is_none()
            {
                let inside = this.columns.handles[0].contains_focused(w, cx);
                let parent = this.columns.parent();
                if let Some(Recovery::Focus(id)) =
                    pop.unmount(&mut this.layers.root, layer, inside, &parent)
                {
                    this.columns.handles[id].focus(w, cx);
                }
                cx.notify();
            }
        })
        .detach();
        Self {
            handles,
            modal: false,
            locked: false,
            dates: true,
            sizes: false,
            gesture: Default::default(),
        }
    }
    fn parent(&self) -> [FocusTarget<usize>; 2] {
        [
            FocusTarget {
                id: OPEN,
                disabled: self.locked,
            },
            live(LOCK),
        ]
    }
    fn pop(&self) -> Popover<'static> {
        Popover {
            popup: ManagedPopup::new(50, OPEN, 51),
            mode: if self.modal {
                PopoverMode::Modal
            } else {
                PopoverMode::Nonmodal
            },
            title: "Visible columns",
            description: "Choose details for recent files.",
            close_id: CLOSE,
            close_label: "Close",
        }
    }
}
impl Gallery {
    fn column_rects(&self, w: &Window) -> (Rect, Rect, Option<Placed>) {
        let m = self.ui.metrics();
        let viewport = Rect {
            x: 0.,
            y: 0.,
            width: w.viewport_size().width.into(),
            height: w.viewport_size().height.into(),
        };
        let trigger = Rect {
            x: viewport.width - 128.,
            y: (40. - m.control) / 2.,
            width: 112.,
            height: m.control,
        };
        let pad = self.ui.space.block;
        let offer = PlacementSpec {
            align: Align::End,
            gap: m.gap,
            inset: Insets::all(pad),
            scale: w.scale_factor(),
            ..Default::default()
        }
        .place(
            trigger,
            viewport,
            (258., 2. * (pad + m.control + m.gap) + 20.),
        );
        (viewport, trigger, offer)
    }
    fn finish_columns(&mut self, r: Request, w: &mut Window, cx: &mut Context<Self>) {
        let s = &mut self.columns;
        if let Some(result) = s.pop().dismiss(&mut self.layers.root, r, &s.parent()) {
            s.gesture.cancel();
            if let Recovery::Focus(id) = result {
                s.handles[id].focus(w, cx);
            }
            cx.notify();
        }
    }
    fn column_event(&mut self, event: &PopoverEvent, w: &mut Window, cx: &mut Context<Self>) {
        match *event {
            PopoverEvent::Dismiss(r) => self.finish_columns(r, w, cx),
            PopoverEvent::Show(token) => {
                let offer = self.column_rects(w).2;
                let s = &self.columns;
                if let Some((_, id)) = s.pop().open(
                    &mut self.layers.root,
                    token,
                    offer,
                    &s.parent(),
                    &[live(DATES), live(SIZES)],
                    Some(DATES),
                ) {
                    s.handles[id].focus(w, cx);
                    cx.notify();
                }
            }
        }
    }
    pub(super) fn columns_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let s = &self.columns;
        let p = ui.palette();
        let mut body = ui
            .column()
            .child(
                ui.row()
                    .justify_between()
                    .child(ui.label("FOCUS").text_color(rgb(p.accent)))
                    .child(ui.segments(
                        "behavior",
                        &[("Nonmodal", &s.handles[6]), ("Modal", &s.handles[7])],
                        s.modal as usize,
                        false,
                        cx.listener(|this, i: &usize, w, cx| {
                            this.columns.modal = *i == 1;
                            this.columns.handles[6 + *i].focus(w, cx);
                            cx.notify();
                        }),
                    )),
            )
            .child(
                ui.label(if s.modal {
                    "Tab stays inside. Escape returns to View options."
                } else {
                    "Tab out to dismiss, or press Escape to return."
                })
                .text_color(rgb(p.muted)),
            )
            .child(ui.separator());
        for (name, date, size) in [
            ("RECENT FILES", "Modified", "Size"),
            ("Workspace", "Today", "24 KB"),
            ("Bookmarks", "Yesterday", "16 KB"),
            ("Shortcuts", "Dec 21", "4 KB"),
            ("Preferences", "Dec 18", "12 KB"),
        ] {
            body = body.child(
                ui.row()
                    .min_h(px(ui.metrics().control))
                    .child(
                        ui.label(name)
                            .flex_1()
                            .when(name == "RECENT FILES", |d| d.text_color(rgb(p.accent))),
                    )
                    .when(s.dates, |d| {
                        d.child(ui.label(date).w(px(88.)).text_color(rgb(p.muted)))
                    })
                    .when(s.sizes, |d| {
                        d.child(ui.label(size).w(px(48.)).text_color(rgb(p.muted)))
                    }),
            );
        }
        body.child(ui.separator()).child(
            ui.row().child(
                ui.toggle("lock", "Lock options", s.locked, true)
                    .track_focus(&s.handles[LOCK])
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.columns.locked = !this.columns.locked;
                        cx.notify()
                    })),
            ),
        )
    }
    #[cfg(feature = "scene-audit")]
    pub(super) fn column_fixture(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        let ui = self.ui;
        let mut tools = ui
            .row()
            .absolute()
            .left(px(16.))
            .top_0()
            .h(px(40.))
            .gap(px(8.));
        for (i, name) in ["Theme", "Density", "Modal"].into_iter().enumerate() {
            tools = tools.child(
                ui.button(name, name, Action::Secondary, true)
                    .w(px(80.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match i {
                            0 => {
                                this.ui.mode = match this.ui.mode {
                                    Mode::Dark => Mode::Light,
                                    Mode::Light => Mode::Contrast,
                                    _ => Mode::Dark,
                                }
                            }
                            1 => this.ui.compact = !this.ui.compact,
                            _ => this.columns.modal = !this.columns.modal,
                        }
                        this.ui.install(cx);
                        cx.notify();
                    })),
            );
        }
        self.column_host(
            div()
                .size_full()
                .bg(rgb(ui.palette().background))
                .child(tools),
            w,
            cx,
        )
        .font_family(std::env::var("PLASMA_TEST_FACE").unwrap_or_else(|_| "Noto Sans".into()))
    }
    pub(super) fn column_host(&self, content: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let ui = self.ui;
        let root = &self.layers.root;
        let s = &self.columns;
        let pop = s.pop();
        let (viewport, trigger, offer) = self.column_rects(w);
        let opener = pop.trigger(
            root,
            OPEN,
            !s.locked,
            ui.button("options", "View options", Action::Primary, !s.locked)
                .track_focus(&s.handles[OPEN])
                .w(px(112.)),
            cx.listener(Self::column_event),
        );
        let base = div().relative().size_full().child(content).child(
            div()
                .absolute()
                .right(px(16.))
                .top(px(trigger.y))
                .child(opener),
        );
        let Some(layer) = pop.layer(root) else {
            return base;
        };
        let mut fields = ui.row().w_full();
        for (id, name, pressed) in [(DATES, "Dates", s.dates), (SIZES, "Sizes", s.sizes)] {
            fields = fields.child(
                ui.toggle(name, name, pressed, true)
                    .track_focus(&s.handles[id])
                    .flex_1()
                    .focus(move |d| d.border_color(rgb(ui.palette().focus)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.layers.root.top_layer() != Some(layer) {
                            return;
                        }
                        let flag = if id == DATES {
                            &mut this.columns.dates
                        } else {
                            &mut this.columns.sizes
                        };
                        *flag = !*flag;
                        cx.notify();
                    })),
            );
        }
        let Some(panel) = pop.render(
            root,
            50,
            &[OPEN as u64],
            offer,
            ui,
            &s.handles[0],
            &s.handles[CLOSE],
            fields,
            cx.listener(Self::column_event),
        ) else {
            return base;
        };
        let route = move |this: &mut Gallery,
                          ev: Pointer,
                          pos: Point<Pixels>,
                          w: &mut Window,
                          cx: &mut Context<Gallery>| {
            let geometry = Geometry {
                viewport,
                panel: offer.map(|p| p.rect),
                branches: &[],
            };
            match pop.pointer(
                &this.layers.root,
                &mut this.columns.gesture,
                geometry,
                ev,
                (pos.x.into(), pos.y.into()),
                None,
            ) {
                Route::Pass => return,
                Route::Request(r) => this.finish_columns(r, w, cx),
                Route::Consume => {}
            }
            cx.stop_propagation();
        };
        // Intercept background presses, including presses on the original trigger.
        // On release over the same trigger, dismiss once without reactivating it.
        let overlay = panel
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    route(this, Pointer::Down, e.position, w, cx)
                }),
            )
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, w, cx| {
                if e.pressed_button != Some(MouseButton::Left) {
                    this.columns.gesture.cancel();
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
            .on_mouse_exit(cx.listener(|this, _, _, _| this.columns.gesture.cancel()))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.columns.gesture.cancel()),
            );
        if s.modal {
            root.render(ui, |_| base, |_, _| overlay)
        } else {
            base.child(overlay)
        }
    }
}
