//! Mirrors Blood's shortcut list and simulated alert service.
use super::*;
use plasma_ui::{
    dismissal::Request,
    focus::{FocusTarget, Recovery},
    modal::*,
    popup::Portal,
    root::Entry,
};
const WORK: u64 = 71;
const REVIEW: u64 = 72;
const CANCEL: usize = 5;
const ACCEPT: usize = 6;
const CLOSE: usize = 7;
const PIN: usize = 8;
const BACK: usize = 9;
const KEYS: [(&str, &str); 12] = [
    ("New tab", "Ctrl T"),
    ("Close tab", "Ctrl W"),
    ("Reopen tab", "Ctrl Shift T"),
    ("Next tab", "Ctrl Tab"),
    ("Previous tab", "Ctrl Shift Tab"),
    ("New window", "Ctrl N"),
    ("Split right", "Ctrl R"),
    ("Split down", "Ctrl D"),
    ("Toggle sidebar", "Ctrl B"),
    ("Quick open", "Ctrl P"),
    ("Find in files", "Ctrl Shift F"),
    ("Command palette", "Ctrl Shift P"),
];
pub(super) struct Modals {
    handles: [FocusHandle; 11],
    scroll: ScrollHandle,
    state: AlertState,
    origin: usize,
    job: Option<Task<()>>,
    pinned: bool,
    result: &'static str,
    disabled: bool,
}
fn live(id: usize) -> FocusTarget<usize> {
    FocusTarget {
        id,
        disabled: false,
    }
}
fn workspace() -> DialogSpec<'static> {
    DialogSpec {
        description: "Scroll for more shortcuts. Use Close or Esc to return.",
        width: 424.,
        max_height: 334.,
        outside: false,
        ..DialogSpec::new("Workspace")
    }
}
impl Modals {
    pub fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let handles = std::array::from_fn(|_| cx.focus_handle());
        // GPUI Kit can route Tab at the window root before element key handlers.
        // Reveal the committed destination for keyboard and programmatic focus.
        for (id, row) in [(CLOSE, None), (PIN, Some(0)), (BACK, Some(KEYS.len() + 2))] {
            cx.on_focus(&handles[id], w, move |this, w, cx| {
                let owner = this.layers.root.current();
                if owner.key() != WORK {
                    return;
                }
                // The focus event runs at the end of GPUI's paint. Invalidate
                // the next frame only if the same dialog still owns focus.
                let view = cx.entity().downgrade();
                w.on_next_frame(move |w, cx| {
                    let _ = view.update(cx, |this, cx| {
                        let m = &this.modals;
                        if this.layers.root.owns(owner) && m.handles[id].is_focused(w) {
                            reveal(&m.scroll, row);
                            cx.notify();
                            w.refresh();
                        }
                    });
                });
            })
            .detach();
        }
        cx.observe_window_bounds(w, |this, w, cx| {
            if this.layers.root.current().key() != WORK {
                return;
            }
            let m = &this.modals;
            for (id, row) in [(CLOSE, None), (PIN, Some(0)), (BACK, Some(KEYS.len() + 2))] {
                if m.handles[id].is_focused(w) {
                    reveal(&m.scroll, row);
                    cx.notify();
                    break;
                }
            }
        })
        .detach();
        Self {
            handles,
            scroll: Default::default(),
            state: Default::default(),
            origin: 0,
            job: None,
            pinned: false,
            result: "No decision yet",
            disabled: false,
        }
    }
    fn spec(&self) -> AlertDialog<'static> {
        let mut d = if self.origin == 2 {
            AlertDialog {
                destructive: true,
                pending: "Clearing sample history…",
                failure: "History is busy. Nothing was cleared.",
                ..AlertDialog::new(
                    "Clear sample history?",
                    "This clears all demo entries. You can’t undo it.",
                    "Clear history",
                )
            }
        } else {
            AlertDialog::new(
                "Start a test session?",
                "Use simulated input only. No devices are opened.",
                "Start test",
            )
        };
        d.disabled = self.disabled;
        d
    }
    fn restore(&self, e: Recovery<usize>, w: &mut Window, cx: &mut Context<Gallery>) {
        match e {
            Recovery::Focus(i) => self.handles[i].focus(w, cx),
            Recovery::Clear => w.blur(cx),
            Recovery::Keep => {}
        }
        cx.notify();
    }
}
impl Gallery {
    fn launch_modal(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let m = &mut self.modals;
        let r = &mut self.layers.root;
        if r.depth() != 0 {
            return;
        }
        let owner = r.current();
        m.origin = i;
        let target = if i == 0 {
            r.enter(
                owner,
                Entry {
                    key: WORK,
                    opener: 0,
                    initial: Some(CLOSE),
                },
                &[live(0)],
                &[live(CLOSE), live(PIN), live(BACK)],
            )
        } else {
            m.spec().open(
                &mut m.state,
                r,
                owner,
                REVIEW,
                i,
                &[live(1), live(2)],
                CANCEL,
            )
        };
        if let Some(id) = target {
            m.scroll = Default::default();
            m.restore(Recovery::Focus(id), w, cx);
        }
    }
    fn complete_review(
        &mut self,
        t: AlertTicket,
        success: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let m = &mut self.modals;
        if let Some(focus) = m
            .state
            .finish(&mut self.layers.root, t, success, &[live(1), live(2)])
        {
            if success {
                m.result = if m.origin == 2 {
                    "History cleared"
                } else {
                    "Test started"
                };
            }
            m.restore(focus, w, cx);
        }
    }
    fn respond(&mut self, req: &AlertRequest, w: &mut Window, cx: &mut Context<Self>) {
        let m = &mut self.modals;
        let retry = m.state.phase() == AlertPhase::Failed;
        let (effect, focus) = m.spec().handle(
            &mut m.state,
            &mut self.layers.root,
            *req,
            &[live(1), live(2)],
        );
        match effect {
            AlertEffect::Ignore => return,
            AlertEffect::Cancelled | AlertEffect::Stop(_) => {
                m.job = None;
                m.result = "Cancelled";
            }
            AlertEffect::Start(t) if m.origin == 1 => {
                self.complete_review(t, true, w, cx);
                return;
            }
            AlertEffect::Start(t) => {
                m.job = Some(cx.spawn_in(w, async move |view, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(2))
                        .await;
                    let _ = view.update_in(cx, |this, w, cx| this.complete_review(t, retry, w, cx));
                }));
            }
        }
        m.restore(focus, w, cx);
    }
    fn launch_button(&self, i: usize, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let label = [
            "Workspace",
            "Start test",
            "Clear history",
            "Theme",
            "Density",
        ][i];
        ui.row().flex_none().child(
            ui.button(("launcher", i), label, Action::Secondary, true)
                .w(px(136.))
                .track_focus(&self.modals.handles[i])
                .focus(move |b| b.border_color(rgb(ui.palette().focus)))
                .on_click(cx.listener(move |this, _, w, cx| {
                    match i {
                        3 => {
                            this.ui.mode = match this.ui.mode {
                                Mode::Dark => Mode::Light,
                                Mode::Light => Mode::Contrast,
                                _ => Mode::Dark,
                            }
                        }
                        4 => this.ui.compact = !this.ui.compact,
                        _ => {
                            this.launch_modal(i, w, cx);
                            return;
                        }
                    }
                    this.ui.install(cx);
                    cx.notify();
                })),
        )
    }
    pub(super) fn workspace_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.row()
            .child(self.launch_button(0, ui, cx))
            .child(ui.label(if self.modals.pinned {
                "Pinned · Workspace"
            } else {
                "12 shortcuts"
            }))
    }
    pub(super) fn alert_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.column()
            .child(
                ui.row()
                    .child(self.launch_button(1, ui, cx))
                    .child(self.launch_button(2, ui, cx))
                    .child(
                        ui.toggle(
                            "disable-accept",
                            "Disable action",
                            self.modals.disabled,
                            true,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modals.disabled = !this.modals.disabled;
                            cx.notify();
                        })),
                    ),
            )
            .child(ui.label(self.modals.result))
    }
    #[cfg(feature = "scene-audit")]
    pub(super) fn modal_fixture(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        let ui = self.ui;
        let base = ui
            .column()
            .size_full()
            .p(px(16.))
            .gap(px(8.))
            .bg(rgb(ui.palette().background))
            .children((0..5).map(|i| self.launch_button(i, ui, cx)));
        self.modal_host(base, w, cx)
            .font_family(std::env::var("PLASMA_TEST_FACE").unwrap_or_else(|_| "Noto Sans".into()))
    }
    pub(super) fn modal_host(&self, base: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let r = &self.layers.root;
        let m = &self.modals;
        r.render(
            self.ui,
            |_| base,
            |ui, owner| {
                let mount = ModalMount {
                    root: r,
                    portal: Portal {
                        host: 1,
                        origin: m.origin as u64 + 20,
                        owner,
                    },
                    host: 1,
                    declared: &[20, 21, 22],
                    key: owner.key(),
                    viewport: (
                        w.viewport_size().width.into(),
                        w.viewport_size().height.into(),
                    ),
                    trap: &m.handles[10],
                    scroll: &m.scroll,
                };
                if owner.key() == REVIEW {
                    return m
                        .spec()
                        .render(
                            &m.state,
                            mount,
                            ui,
                            &m.handles[CANCEL],
                            &m.handles[ACCEPT],
                            cx.listener(Self::respond),
                        )
                        .expect("live alert");
                }
                let p = ui.palette();
                let mut rows = vec![
                    ui.row().child(
                        ui.button(
                            "pin",
                            if m.pinned { "Unpin group" } else { "Pin group" },
                            Action::Secondary,
                            true,
                        )
                        .track_focus(&m.handles[PIN])
                        .focus(move |b| b.border_color(rgb(p.focus)).bg(rgb(p.hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.layers.root.owns(owner) {
                                this.modals.pinned = !this.modals.pinned;
                                cx.notify();
                            }
                        })),
                    ),
                    ui.separator(),
                ];
                for (action, key) in KEYS {
                    rows.push(
                        ui.row()
                            .h(px(17.))
                            .justify_between()
                            .child(ui.label(action).line_height(px(17.)))
                            .child(
                                ui.label(key)
                                    .line_height(px(17.))
                                    .font_family("monospace")
                                    .text_color(rgb(p.accent)),
                            ),
                    );
                }
                let layer = r.top_layer().unwrap();
                rows.push(
                    ui.row().child(
                        ui.button("back", "Back to groups", Action::Secondary, true)
                            .track_focus(&m.handles[BACK])
                            .focus(move |b| b.border_color(rgb(p.focus)).bg(rgb(p.hover)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.close_workspace(
                                    &Request {
                                        layer,
                                        reason: plasma_ui::dismissal::Reason::Close,
                                    },
                                    w,
                                    cx,
                                )
                            })),
                    ),
                );
                workspace()
                    .render(
                        mount,
                        ui,
                        &m.handles[CLOSE],
                        &[
                            (0, m.handles[PIN].clone()),
                            (rows.len() - 1, m.handles[BACK].clone()),
                        ],
                        rows,
                        cx.listener(Self::close_workspace),
                    )
                    .expect("live workspace")
            },
        )
        .capture_key_down(|e, w, cx| {
            if !e.keystroke.modifiers.modified() && alert_repeat(&e.keystroke.key, e.is_held) {
                cx.stop_propagation();
                w.prevent_default();
            }
        })
    }
    fn close_workspace(&mut self, r: &Request, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = workspace().dismiss(&mut self.layers.root, *r, &[live(0)]) {
            self.modals.restore(focus, w, cx);
        }
    }
}
