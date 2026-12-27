use super::*;
use plasma_ui::{
    choices::{Choice, Presentation, Selection, ToggleState, Typeahead},
    dismissal::{Geometry, Gesture, Layer, Pointer, Reason, Request, Route},
};
use plasma_ui::{
    focus::FocusTarget,
    placement::{Edge, Insets, PlacementSpec, Rect, Side},
    popup::menu_target,
    popup::{Popup, Portal},
    schedule::Interval,
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Demo {
    pub open: Option<Popup>,
    veto: bool,
    applied: Option<usize>,
    editor: Entity<InputState>,
    binding: Option<plasma_ui::slot::FieldSlot>,
    shortcut: &'static str,
    gesture: Gesture,
    epoch: u64,
    panel: Rc<Cell<Bounds<Pixels>>>,
    options: Vec<Choice>,
    pub(super) typing: Rc<std::cell::RefCell<Typeahead>>,
    toggles: ToggleState,
    mode: Selection,
    vertical: bool,
    big: UniformListScrollHandle,
    big_focus: FocusHandle,
    big_item: usize,
    short_records: bool,
    radio: usize,
    picked: usize,
    scroll: ScrollHandle,
    empty: bool,
    pub hint: bool,
    dismissed: bool,
    tip: Rc<Cell<Bounds<Pixels>>>,
    anchor: Rc<Cell<Bounds<Pixels>>>,
    trigger: FocusHandle,
    help: FocusHandle,
    items: [FocusHandle; 3],
    side: Side,
    selected: usize,
    locked: bool,
    presses: usize,
    now: u64,
    beat: Interval,
    ticks: u64,
}
impl Demo {
    pub fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        cx.observe_window_bounds(window, |this, _, _| {
            this.batch.gesture.cancel();
            this.anchors.gesture.cancel()
        })
        .detach();
        cx.observe_window_activation(window, |this, _, _| {
            this.batch.gesture.cancel();
            this.anchors.gesture.cancel()
        })
        .detach();
        let items = std::array::from_fn(|_| cx.focus_handle());
        cx.on_focus_out(&items[0], window, |this, _, w, cx| {
            if this.batch.open.is_none() || PAGES[this.page].method != "fn popover_demo(" {
                return;
            }
            let layer = this.layer();
            if let Some(request) =
                layer.focus_departure(&this.layers.root, &this.batch.items[0], &[], w, cx)
            {
                if layer.accepts(&this.layers.root, request) {
                    this.batch.gesture.cancel();
                    this.batch.open = None;
                    cx.notify();
                }
            }
        })
        .detach();
        let help = cx.focus_handle();
        cx.on_focus(&help, window, |this, _, cx| {
            this.batch.dismissed = false;
            cx.notify()
        })
        .detach();
        cx.on_blur(&help, window, |this, _, cx| {
            this.batch.dismissed = false;
            cx.notify()
        })
        .detach();
        Self {
            open: None,
            veto: false,
            applied: None,
            binding: None,
            shortcut: "Type, then press F2",
            editor: cx.new(|cx| InputState::new(window, cx).default_value("Keyboard")),
            gesture: Gesture::default(),
            epoch: 0,
            panel: Default::default(),
            options: [
                "Keyboard",
                "Unavailable",
                "Gamepad",
                "Mouse",
                "Tablet",
                "Microphone",
                "Camera",
                "Headphones",
            ]
            .into_iter()
            .enumerate()
            .map(|(id, label)| Choice {
                id,
                label: label.into(),
                enabled: id != 1,
                handle: cx.focus_handle(),
            })
            .collect(),
            typing: Default::default(),
            toggles: ToggleState {
                pressed: vec![0],
                cursor: None,
            },
            mode: Selection::Multiple,
            vertical: false,
            big: UniformListScrollHandle::new(),
            big_focus: cx.focus_handle(),
            big_item: 0,
            short_records: false,
            radio: 0,
            picked: 0,
            scroll: ScrollHandle::new(),
            empty: false,
            hint: false,
            dismissed: false,
            tip: Default::default(),
            anchor: Default::default(),
            trigger: cx.focus_handle(),
            help,
            items,
            side: Side::Bottom,
            selected: 0,
            locked: false,
            presses: 0,
            now: 0,
            beat: Interval::new(),
            ticks: 0,
        }
    }
}
impl Gallery {
    pub(super) fn toggle_set(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let s = &self.batch;
        let mut controls = ui.row();
        for (i, (title, mode)) in [
            ("Multiple", Selection::Multiple),
            ("Optional", Selection::Optional),
            ("Required", Selection::Required),
        ]
        .into_iter()
        .enumerate()
        {
            controls = controls.child(
                ui.toggle(("policy", i), title, s.mode == mode, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let state = &mut this.batch;
                        state.mode = mode;
                        state.toggles.set_mode(mode, &state.options[..3]);
                        cx.notify()
                    })),
            );
        }
        ui.column()
            .child(
                controls.child(ui.toggle("axis", "Vertical", s.vertical, true).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.batch.vertical = !this.batch.vertical;
                        cx.notify()
                    }),
                )),
            )
            .child(ui.toggle_group(
                "devices",
                "Devices",
                &s.options[..3],
                &s.toggles,
                if s.vertical {
                    Axis::Vertical
                } else {
                    Axis::Horizontal
                },
                96.,
                cx.listener(|this, event, _, cx| {
                    this.batch.toggles.apply(this.batch.mode, *event);
                    cx.notify()
                }),
            ))
    }
    pub(super) fn virtual_rows(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let s = &self.batch;
        let count = if s.short_records { 3 } else { 10_000 };
        ui.column()
            .child(ui.virtual_list(
                "records",
                "Records",
                count,
                s.big_item,
                6,
                &s.big,
                &s.big_focus,
                |index| {
                    #[cfg(feature = "scene-audit")]
                    super::ROW_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    format!("Record {:05}", index + 1).into()
                },
                cx.listener(|this, id, _, cx| {
                    this.batch.big_item = *id;
                    cx.notify()
                }),
            ))
            .child(ui.label(format!(
                "Selected record {} of {}",
                s.big_item + 1,
                if s.short_records { "3" } else { "10,000" }
            )))
            .child(
                ui.row().child(
                    ui.toggle("short", "Short list", s.short_records, true)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let b = &mut this.batch;
                            b.short_records = !b.short_records;
                            if b.short_records {
                                b.big_item = b.big_item.min(2);
                            }
                            b.big.scroll_to_item(b.big_item, ScrollStrategy::Nearest);
                            cx.notify();
                        })),
                ),
            )
    }
    pub(super) fn radios(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.column()
            .child(ui.choices(
                "sources",
                "Source",
                &self.batch.options[..3],
                Some(self.batch.radio),
                Presentation::Radio,
                cx.listener(|this, id, _, cx| {
                    this.batch.radio = *id;
                    cx.notify()
                }),
            ))
            .child(ui.label(format!(
                "Selected  {}",
                self.batch.options[self.batch.radio].label
            )))
    }
    pub(super) fn listbox(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let items = if self.batch.empty {
            &[][..]
        } else {
            self.batch.options.as_slice()
        };
        ui.column()
            .child(ui.choices(
                "inputs",
                "Input devices",
                items,
                Some(self.batch.picked),
                Presentation::List {
                    scroll: &self.batch.scroll,
                    height: ui.metrics().control * 4.,
                    empty: "No devices",
                    select_on_focus: true,
                    sections: &[],
                    typeahead: &self.batch.typing,
                },
                cx.listener(|this, id, _, cx| {
                    this.batch.picked = *id;
                    cx.notify()
                }),
            ))
            .child(
                ui.row()
                    .child(
                        ui.button(
                            "clear",
                            if self.batch.empty { "Restore" } else { "Clear" },
                            Action::Secondary,
                            true,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.batch.empty = !this.batch.empty;
                            cx.notify()
                        })),
                    )
                    .child(ui.label(format!(
                        "Selected  {}",
                        self.batch.options[self.batch.picked].label
                    ))),
            )
    }
    #[cfg(feature = "scene-audit")]
    pub(super) fn probe_field_lifetime(&self) {
        use plasma_ui::{
            root::{Entry, RootView},
            slot::{FieldSlot, Key},
        };
        let field = &self.batch.editor;
        let mut root = RootView::new(1);
        let target = [FocusTarget {
            id: 1usize,
            disabled: false,
        }];
        let open = |root: &mut RootView<usize>, key| {
            assert_eq!(
                root.enter(
                    root.current(),
                    Entry {
                        key,
                        opener: 1,
                        initial: None
                    },
                    &target,
                    &target
                ),
                Some(1)
            );
        };
        open(&mut root, 2);
        let parent = root.current();
        open(&mut root, 3);
        let binding = FieldSlot::capture(field, root.current());
        let accepts = |root: &RootView<usize>, enabled| {
            binding.resolve(field, root, enabled, Key::Function(2))
        };
        assert!(accepts(&root, true));
        assert!(!accepts(&root, false));
        let mut foreign = RootView::new(1);
        open(&mut foreign, 2);
        open(&mut foreign, 3);
        assert!(!accepts(&foreign, true));
        root.unmount(parent, &target);
        assert!(!accepts(&root, true));
        open(&mut root, 2);
        open(&mut root, 3);
        assert!(!accepts(&root, true));
        eprintln!(
            "field entity: enabled, disabled, foreign root, ancestor teardown and same-key reopen passed"
        );
    }
    pub(super) fn slot_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let action =
            plasma_ui::slot::compose_press(!self.batch.locked, Some(1), 0, |child| child + 1);
        ui.column()
            .child(
                ui.row()
                    .h(px(ui.metrics().control))
                    .child(
                        ui.button("compose", "Add two", Action::Primary, action.is_some())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(n) = action {
                                    this.batch.presses += n;
                                    cx.notify()
                                }
                            })),
                    )
                    .child(ui.rule("division", Axis::Vertical, true))
                    .child(
                        ui.toggle("locked", "Disabled", self.batch.locked, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.batch.locked = !this.batch.locked;
                                cx.notify()
                            })),
                    ),
            )
            .child(ui.rule("summary", Axis::Horizontal, true))
            .child(ui.label(format!("Total  {}", self.batch.presses)))
            .child(
                ui.row()
                    .child(
                        div()
                            .w(px(190.))
                            .child(ui.input(&self.batch.editor, "Source", !self.batch.locked))
                            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                                if event.keystroke.key != "f2"
                                    || event.keystroke.modifiers.modified()
                                {
                                    return;
                                }
                                use plasma_ui::slot::{FieldSlot, Key};
                                let s = &mut this.batch;
                                let slot = *s.binding.get_or_insert_with(|| {
                                    FieldSlot::capture(&s.editor, this.layers.root.current())
                                });
                                s.shortcut = if slot.resolve(
                                    &s.editor,
                                    &this.layers.root,
                                    !s.locked,
                                    Key::Function(2),
                                ) {
                                    "F2 received"
                                } else {
                                    "Old binding rejected"
                                };
                                cx.stop_propagation();
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.button("replace", "Replace editor", Action::Secondary, true)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.batch.editor =
                                    cx.new(|cx| InputState::new(window, cx).default_value("Mouse"));
                                this.batch.shortcut = "Press F2 in the new editor";
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.button("rebind", "Rebind", Action::Secondary, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.batch.binding = None;
                                this.batch.shortcut = "Type, then press F2";
                                cx.notify()
                            })),
                    ),
            )
            .child(ui.label(self.batch.shortcut))
    }
    pub(super) fn schedule_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut row = ui.row().flex_wrap();
        for (i, label) in ["Start", "Advance 5 ms", "Advance 30 ms", "Cancel"]
            .into_iter()
            .enumerate()
        {
            row = row.child(
                ui.button(("clock", i), label, Action::Secondary, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let s = &mut this.batch;
                        match i {
                            0 => s.beat.start(s.now, 10_000_000),
                            3 => s.beat.cancel(),
                            _ => {
                                s.now += if i == 1 { 5_000_000 } else { 30_000_000 };
                                if s.beat.poll(s.now) {
                                    s.ticks += 1
                                }
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        let s = &self.batch;
        ui.column().child(row).child(ui.label(format!(
            "{} ms   ·   {} ticks   ·   {:?}",
            s.now / 1_000_000,
            s.ticks,
            s.beat.wakeup()
        )))
    }
}
// Detached content
const NAMES: [&str; 3] = ["Keyboard", "Unavailable", "Gamepad"];
impl Gallery {
    fn open_popup(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let portal = Portal {
            host: 1,
            origin: 10,
            owner: self.layers.root.current(),
        };
        let b = &mut self.batch;
        b.epoch += 1;
        b.typing.borrow_mut().clear();
        b.gesture.cancel();
        let first = if PAGES[self.page].method == "fn select_demo(" {
            &b.options[b.picked].handle
        } else {
            &b.items[0]
        };
        b.open = Some(Popup::open(portal, &b.trigger, first, w, cx));
        cx.notify();
    }
    fn trigger(&self, ui: Plasma, label: &'static str, cx: &mut Context<Self>) -> Div {
        let bounds = self.batch.anchor.clone();
        let view = cx.entity().downgrade();
        let showing = self.batch.open.is_some();
        let open = cx.listener(|this, _: &ClickEvent, w, cx| this.open_popup(w, cx));
        let control = if PAGES[self.page].method == "fn split_demo(" {
            ui.dropdown_button(
                "split",
                format!("Apply {}", NAMES[self.batch.selected]),
                label,
                true,
                &self.batch.trigger,
                cx.listener(|this, _, _, cx| {
                    this.batch.applied = Some(this.batch.selected);
                    cx.notify()
                }),
                open,
            )
            .into_any_element()
        } else {
            ui.button("open", label, Action::Primary, true)
                .track_focus(&self.batch.trigger)
                .on_click(open)
                .into_any_element()
        };
        div().relative().child(control).child(
            canvas(
                move |rect, w, _| {
                    if bounds.replace(rect) != rect && showing {
                        let view = view.clone();
                        w.on_next_frame(move |_, cx| {
                            let _ = view.update(cx, |_, cx| cx.notify());
                        });
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
    pub(super) fn popover_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut row = ui.row().child(self.trigger(ui, "Open panel", cx));
        for (i, side) in [Side::Bottom, Side::Right, Side::Top, Side::Left]
            .into_iter()
            .enumerate()
        {
            row = row.child(
                ui.toggle(
                    ("side", i),
                    format!("{side:?}"),
                    side == self.batch.side,
                    true,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.batch.side = side;
                    cx.notify()
                })),
            );
        }
        let help = "Escape closes the panel.";
        let tip = self.batch.tip.clone();
        row.child(
            div()
                .relative()
                .child(
                    ui.button("help", "Help", Action::Secondary, true)
                        .track_focus(&self.batch.help)
                        .aria_description(help)
                        .on_hover(cx.listener(|this, hover: &bool, w, cx| {
                            this.batch.hint = *hover;
                            if !this.batch.help.is_focused(w) {
                                this.batch.dismissed = false;
                            }
                            cx.notify()
                        }))
                        .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                            if e.keystroke.key == "escape" {
                                this.batch.dismissed = true;
                                cx.stop_propagation();
                                cx.notify()
                            }
                        })),
                )
                .child(
                    canvas(move |b, _, _| tip.set(b), |_, _, _, _| {})
                        .absolute()
                        .inset_0()
                        .size_full(),
                ),
        )
        .child(
            ui.toggle("veto", "Keep open", self.batch.veto, true)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.batch.veto = !this.batch.veto;
                    cx.notify()
                })),
        )
    }
    pub(super) fn select_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.row()
            .child(self.trigger(ui, "Select source", cx))
            .child(ui.label(self.batch.options[self.batch.picked].label.clone()))
    }
    pub(super) fn menu_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.row()
            .child(self.trigger(ui, "Choose device", cx))
            .child(ui.label(NAMES[self.batch.selected]))
    }
    pub(super) fn split_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.row()
            .child(self.trigger(ui, "Choose", cx))
            .child(ui.label(self.batch.applied.map_or_else(
                || "No device applied".to_owned(),
                |i| format!("Applied {}", NAMES[i]),
            )))
    }
    fn layer(&self) -> Layer {
        Layer {
            owner: self.batch.open.as_ref().unwrap().portal.owner,
            panel: 11,
            instance: self.batch.epoch,
            outside: true,
            escape: true,
            focus_outside: PAGES[self.page].method == "fn popover_demo(",
        }
    }
    fn outside(
        &mut self,
        event: Pointer,
        p: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.batch.open.is_none() {
            return;
        }
        let panel = self.batch.panel.get();
        let viewport = w.viewport_size();
        let g = Geometry {
            viewport: Rect {
                x: 0.,
                y: 0.,
                width: viewport.width.into(),
                height: viewport.height.into(),
            },
            panel: Some(Rect {
                x: panel.origin.x.into(),
                y: panel.origin.y.into(),
                width: panel.size.width.into(),
                height: panel.size.height.into(),
            }),
            branches: &[],
        };
        let layer = self.layer();
        let result =
            self.batch
                .gesture
                .route(&self.layers.root, layer, g, event, (p.x.into(), p.y.into()));
        if result != Route::Pass {
            cx.stop_propagation()
        }
        if let Route::Request(req) = result {
            if !(self.batch.veto && PAGES[self.page].method == "fn popover_demo(")
                && layer.accepts(&self.layers.root, req)
            {
                self.dismiss(w, cx)
            }
        }
    }
    fn dismiss(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.batch.gesture.cancel();
        if let Some(p) = self.batch.open.take() {
            p.close_if_current(&self.layers.root, Some(&self.batch.trigger), w, cx);
            cx.notify()
        }
    }
    pub(super) fn floating(&self, root: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        if PAGES[self.page].method == "fn popover_demo("
            && !self.batch.dismissed
            && (self.batch.hint || self.batch.help.is_focused(w))
        {
            let b = self.batch.tip.get();
            return root.child(
                self.ui
                    .tooltip("tip", "Escape closes the panel.")
                    .absolute()
                    .left(b.origin.x)
                    .top(b.bottom() + px(self.ui.space.tight))
                    .w(px(180.)),
            );
        }
        let Some(open) = &self.batch.open else {
            return root;
        };
        let page = PAGES[self.page].method;
        let menu = matches!(page, "fn menu_demo(" | "fn split_demo(");
        let select = page == "fn select_demo(";
        if !(select || menu || page == "fn popover_demo(")
            || !open.portal.accepts(&self.layers.root, 1, &[10], 11, false)
        {
            return root;
        }
        let ui = self.ui;
        let height = ui.metrics().control;
        let extent = if select {
            (216., height * 5. + 8.)
        } else if menu {
            (
                196.,
                height * NAMES.len() as f32 + 2. * (ui.space.tight + 1.),
            )
        } else {
            (196., height + 40.)
        };
        let spec = PlacementSpec {
            edge: Edge::from_side(
                if menu || select {
                    Side::Bottom
                } else {
                    self.batch.side
                },
                false,
            ),
            gap: ui.space.tight,
            inset: Insets::all(ui.space.tight),
            ..Default::default()
        };
        let Some(offer) = open.position(
            &self.layers.root,
            Some(&self.batch.trigger),
            Some(self.batch.anchor.get()),
            spec,
            extent,
            w,
        ) else {
            let view = cx.entity().downgrade();
            let epoch = self.batch.epoch;
            w.on_next_frame(move |w, cx| {
                let _ = view.update(cx, |this, cx| {
                    if this.batch.epoch == epoch {
                        this.dismiss(w, cx)
                    }
                });
            });
            return root;
        };
        let panel = ui.placed_panel(offer.rect);
        let mut panel = if select {
            panel.id("source-popup")
        } else if menu {
            panel.id("devices").role(Role::Menu).overflow_y_scroll()
        } else {
            panel.id("floating").role(Role::Dialog)
        }
        .aria_label(if menu { "Devices" } else { "Placement" })
        .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
            let escape = e.keystroke.key == "escape" && !e.keystroke.modifiers.modified();
            if escape && e.is_held {
                cx.stop_propagation();
                w.prevent_default();
                return;
            }
            if e.keystroke.key == "tab" && PAGES[this.page].method == "fn popover_demo(" {
                // GPUI moves to the next live stop. The focus-out handler preserves that choice.
                return;
            }
            if escape || e.keystroke.key == "tab" {
                if this.batch.open.is_none() {
                    return;
                }
                let layer = this.layer();
                if !(escape && this.batch.veto && PAGES[this.page].method == "fn popover_demo(")
                    && layer.accepts(
                        &this.layers.root,
                        Request {
                            layer,
                            reason: if escape {
                                Reason::Escape
                            } else {
                                Reason::Close
                            },
                        },
                    )
                {
                    this.dismiss(w, cx)
                }
                cx.stop_propagation();
                w.prevent_default();
            }
        }));
        if select {
            panel = panel.child(ui.choices(
                "source-list",
                "Source",
                &self.batch.options,
                Some(self.batch.picked),
                Presentation::List {
                    scroll: &self.batch.scroll,
                    height: height * 5.,
                    empty: "No devices",
                    select_on_focus: false,
                    sections: &[(0, "Controllers"), (4, "Peripherals")],
                    typeahead: &self.batch.typing,
                },
                cx.listener(|this, id, w, cx| {
                    this.batch.picked = *id;
                    this.dismiss(w, cx)
                }),
            ));
        } else if menu {
            let order = [0, 1, 2].map(|id| FocusTarget {
                id,
                disabled: id == 1,
            });
            for (i, name) in NAMES.into_iter().enumerate() {
                panel = panel.child(
                    ui.menu_item(("item", i), name, !order[i].disabled)
                        .track_focus(&self.batch.items[i])
                        .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                            if e.keystroke.modifiers.modified() || w.default_prevented() {
                                return;
                            }
                            if let Some(target) =
                                menu_target(&order, i, &e.keystroke.key).or_else(|| {
                                    this.batch.typing.borrow_mut().find(
                                        &this.batch.options[..NAMES.len()],
                                        i,
                                        &e.keystroke.key,
                                    )
                                })
                            {
                                this.batch.items[target].focus(w, cx);
                                w.prevent_default();
                                cx.stop_propagation();
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.batch.selected = i;
                            this.dismiss(w, cx)
                        })),
                );
            }
        } else {
            panel = panel
                .justify_between()
                .child(ui.label(if self.batch.veto {
                    "Use Close to dismiss"
                } else {
                    "Anchored to the trigger"
                }))
                .child(
                    ui.button("close", "Close", Action::Secondary, true)
                        .track_focus(&self.batch.items[0])
                        .on_click(cx.listener(|this, _, w, cx| this.dismiss(w, cx))),
                );
        }
        let bounds = self.batch.panel.clone();
        panel = panel.child(
            canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {})
                .absolute()
                .inset_0()
                .size_full(),
        );
        let shield = div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, w, cx| {
                    this.outside(Pointer::Down, e.position, w, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, w, cx| {
                if e.pressed_button != Some(MouseButton::Left) {
                    this.batch.gesture.cancel();
                    return;
                }
                if this.batch.gesture.active() {
                    this.outside(Pointer::Move, e.position, w, cx)
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, e: &MouseUpEvent, w, cx| {
                    this.outside(Pointer::Up, e.position, w, cx)
                }),
            )
            .on_mouse_exit(cx.listener(|this, _, _, _| this.batch.gesture.cancel()))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.batch.gesture.cancel()),
            );
        root.child(shield)
            .child(panel.on_mouse_move(cx.listener(|this, _, _, _| this.batch.gesture.cancel())))
    }
}
