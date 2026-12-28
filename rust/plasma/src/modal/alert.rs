//! Each asynchronous result identifies one opening and one attempt.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertPhase {
    #[default]
    Ready,
    Busy,
    Failed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertAction {
    Cancel,
    Accept,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlertTicket {
    owner: Scope,
    revision: u64,
}
#[derive(Clone, Copy)]
pub struct AlertRequest {
    token: Option<AlertTicket>,
    action: AlertAction,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertEffect {
    Ignore,
    Cancelled,
    Start(AlertTicket),
    Stop(AlertTicket),
}
#[derive(Default)]
pub struct AlertState {
    token: Option<AlertTicket>,
    phase: AlertPhase,
    cancel: usize,
}
#[derive(Clone, Copy)]
pub struct AlertDialog<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub action: &'a str,
    pub destructive: bool,
    pub disabled: bool,
    pub pending: &'a str,
    pub failure: &'a str,
    pub retry: &'a str,
    pub cancel: &'a str,
}
impl<'a> AlertDialog<'a> {
    pub fn new(title: &'a str, description: &'a str, action: &'a str) -> Self {
        Self {
            title,
            description,
            action,
            destructive: false,
            disabled: false,
            pending: "Working…",
            failure: "The action failed. Try again.",
            retry: "Retry",
            cancel: "Cancel",
        }
    }
    fn valid(self) -> bool {
        [
            self.title,
            self.description,
            self.action,
            self.pending,
            self.failure,
            self.retry,
            self.cancel,
        ]
        .iter()
        .all(|s| s.chars().any(|ch| !ch.is_whitespace() && !ch.is_control()))
    }
    /// The caller maps the returned focus ID to its retained Cancel handle.
    pub fn open(
        self,
        state: &mut AlertState,
        root: &mut Root,
        owner: Scope,
        key: u64,
        opener: usize,
        parent: &[Target],
        cancel: usize,
    ) -> Option<usize> {
        if state.token.is_some() || !self.valid() || cancel == opener {
            return None;
        }
        let focus = root.enter(
            owner,
            Entry {
                key,
                opener,
                initial: Some(cancel),
            },
            parent,
            &[Target {
                id: cancel,
                disabled: false,
            }],
        )?;
        *state = AlertState {
            token: Some(AlertTicket {
                owner: root.current(),
                revision: 0,
            }),
            phase: AlertPhase::Ready,
            cancel,
        };
        Some(focus)
    }
    pub fn handle(
        self,
        state: &mut AlertState,
        root: &mut Root,
        req: AlertRequest,
        parent: &[Target],
    ) -> (AlertEffect, Recovery<usize>) {
        let ignore = (AlertEffect::Ignore, Recovery::Keep);
        let Some(t) = state.token else { return ignore };
        if req.token != Some(t) || !root.owns(t.owner) {
            return ignore;
        }
        if req.action == AlertAction::Cancel {
            let effect = state
                .pending()
                .map_or(AlertEffect::Cancelled, AlertEffect::Stop);
            *state = AlertState::default();
            return (effect, root.leave(t.owner, parent));
        }
        if self.disabled || state.phase == AlertPhase::Busy || t.revision >= u64::MAX - 1 {
            return ignore;
        }
        let job = AlertTicket {
            revision: t.revision + 1,
            ..t
        };
        state.phase = AlertPhase::Busy;
        state.token = Some(job);
        (AlertEffect::Start(job), Recovery::Focus(state.cancel))
    }
}
impl AlertState {
    pub fn phase(&self) -> AlertPhase {
        self.phase
    }
    pub fn pending(&self) -> Option<AlertTicket> {
        self.token.filter(|_| self.phase == AlertPhase::Busy)
    }
    pub fn request(&self, action: AlertAction) -> AlertRequest {
        AlertRequest {
            token: self.token,
            action,
        }
    }
    pub fn finish(
        &mut self,
        root: &mut Root,
        job: AlertTicket,
        success: bool,
        parent: &[Target],
    ) -> Option<Recovery<usize>> {
        if self.pending() != Some(job) || !root.owns(job.owner) {
            return None;
        }
        if success {
            *self = Self::default();
            Some(root.leave(job.owner, parent))
        } else {
            self.token = Some(AlertTicket {
                revision: job.revision + 1,
                ..job
            });
            self.phase = AlertPhase::Failed;
            Some(Recovery::Focus(self.cancel))
        }
    }
    pub fn unmount(
        &mut self,
        root: &mut Root,
        owner: Scope,
        parent: &[Target],
    ) -> Option<Recovery<usize>> {
        if self.token?.owner != owner || !root.contains_scope(owner) {
            return None;
        }
        *self = Self::default();
        Some(root.unmount(owner, parent))
    }
}
pub fn alert_repeat(key: &str, held: bool) -> bool {
    held && matches!(key, "enter" | "space" | "escape")
}

#[cfg(test)]
mod tests {
    use super::*;
    use AlertAction::*;
    use AlertEffect::*;
    const P: [Target; 1] = [Target {
        id: 1,
        disabled: false,
    }];
    fn start() -> (Root, AlertState, AlertDialog<'static>) {
        let mut root = Root::new(100);
        let mut state = AlertState::default();
        let spec = AlertDialog::new("Question", "Explain", "Proceed");
        let owner = root.current();
        assert_eq!(
            spec.open(&mut state, &mut root, owner, 10, 1, &P, 2),
            Some(2)
        );
        (root, state, spec)
    }
    #[test]
    fn duplicate_retry_and_late_replies() {
        let (mut root, mut state, d) = start();
        let accept = state.request(Accept);
        let (Start(job), Recovery::Focus(2)) = d.handle(&mut state, &mut root, accept, &P) else {
            panic!()
        };
        assert_eq!(d.handle(&mut state, &mut root, accept, &P).0, Ignore);
        let busy = state.request(Accept);
        let cancel = state.request(Cancel);
        assert_eq!(d.handle(&mut state, &mut root, busy, &P).0, Ignore);
        assert_eq!(
            state.finish(&mut root, job, false, &P),
            Some(Recovery::Focus(2))
        );
        assert_eq!(state.phase(), AlertPhase::Failed);
        assert_eq!(d.handle(&mut state, &mut root, cancel, &P).0, Ignore);
        let retry = state.request(Accept);
        let (Start(next), _) = d.handle(&mut state, &mut root, retry, &P) else {
            panic!()
        };
        assert_ne!(job, next);
        assert_eq!(state.finish(&mut root, job, true, &P), None);
        assert_eq!(
            state.finish(&mut root, next, true, &P),
            Some(Recovery::Focus(1))
        );
        assert_eq!(state.finish(&mut root, next, true, &P), None);
    }
    #[test]
    fn stop_and_reopen_do_not_share_tokens() {
        let (mut r, mut s, d) = start();
        let req = s.request(Accept);
        assert_eq!(
            AlertDialog {
                disabled: true,
                ..d
            }
            .handle(&mut s, &mut r, req, &P)
            .0,
            Ignore
        );
        let (Start(t), _) = d.handle(&mut s, &mut r, req, &P) else {
            panic!()
        };
        let stop = s.request(Cancel);
        assert_eq!(
            d.handle(&mut s, &mut r, stop, &P),
            (Stop(t), Recovery::Focus(1))
        );
        let base = r.current();
        assert!(
            AlertDialog { title: " ", ..d }
                .open(&mut s, &mut r, base, 10, 1, &P, 2)
                .is_none()
        );
        d.open(&mut s, &mut r, base, 10, 1, &P, 2).unwrap();
        assert_eq!(s.finish(&mut r, t, true, &P), None);
        assert_eq!(d.handle(&mut s, &mut r, req, &P).0, Ignore);
        let owner = r.current();
        r.enter(
            owner,
            Entry {
                key: 11,
                opener: 1,
                initial: None,
            },
            &P,
            &P,
        )
        .unwrap();
        assert_eq!(s.unmount(&mut r, base, &P), None);
        assert_eq!(s.unmount(&mut r, owner, &P), Some(Recovery::Focus(1)));
        assert_eq!(r.depth(), 0);
    }
    #[test]
    fn rejects_control_only_and_unicode_blank_labels() {
        for s in ["\u{a0}", "\u{1}\u{85}", "\u{2003}"] {
            assert!(!AlertDialog::new(s, "Explain", "OK").valid());
        }
        assert!(AlertDialog::new("確認", "説明", "OK").valid());
    }
    #[test]
    fn repeats_never_advance_a_decision() {
        for k in ["space", "enter", "escape"] {
            assert!(alert_repeat(k, true));
            assert!(!alert_repeat(k, false));
        }
        assert!(!alert_repeat("tab", true));
    }
}
impl AlertDialog<'_> {
    pub fn render(
        self,
        state: &AlertState,
        m: ModalMount<'_>,
        ui: Plasma,
        cancel: &FocusHandle,
        accept: &FocusHandle,
        send: impl Fn(&AlertRequest, &mut Window, &mut App) + 'static,
    ) -> Option<Div> {
        if !m.valid() || state.token?.owner != m.portal.owner || !self.valid() {
            return None;
        }
        let margin = 2. * ui.space.group;
        let size = (
            (m.viewport.0 - margin).clamp(1., 384.),
            (m.viewport.1 - margin).max(1.),
        );
        let p = ui.palette();
        let phase = state.phase();
        let send = Rc::new(send);
        let dismiss = state.request(AlertAction::Cancel);
        let mut actions = ui.row().flex_none().justify_end();
        for (key, label, kind, handle, action, enabled) in [
            (
                "cancel",
                self.cancel,
                Action::Secondary,
                cancel,
                AlertAction::Cancel,
                true,
            ),
            (
                "accept",
                if phase == AlertPhase::Failed {
                    self.retry
                } else {
                    self.action
                },
                if self.destructive {
                    Action::Danger
                } else {
                    Action::Primary
                },
                accept,
                AlertAction::Accept,
                !self.disabled && phase != AlertPhase::Busy,
            ),
        ] {
            let click = send.clone();
            let request = state.request(action);
            actions = actions.child(
                ui.button(key, label.to_owned(), kind, enabled)
                    .track_focus(handle)
                    .focus(move |s| {
                        let style = s.border_color(rgb(p.focus));
                        if key == "cancel" {
                            style.bg(rgb(p.hover))
                        } else {
                            style
                        }
                    })
                    .when(enabled, |b| {
                        b.on_click(move |_, w, cx| click(&request, w, cx))
                    }),
            );
        }
        let scroll = m.scroll.clone();
        let explanation = div()
            .id(("explanation", m.key))
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(m.scroll)
            .child(
                hint(ui, self.description)
                    .line_height(px(
                        ui.scale.body + if phase == AlertPhase::Ready { 6. } else { 5. }
                    ))
                    .flex_none(),
            );
        let panel = m
            .frame(ui, size)
            .child(heading(ui, self.title).flex_none())
            .child(explanation)
            .when(phase != AlertPhase::Ready, |d| {
                let (text, color, role) = if phase == AlertPhase::Busy {
                    (self.pending, p.accent, Role::Status)
                } else {
                    (self.failure, p.error, Role::Alert)
                };
                d.child(
                    ui.label(text.to_owned())
                        .id("feedback")
                        .role(role)
                        .aria_label(text.to_owned())
                        .flex_none()
                        .text_color(rgb(color))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(ui.scale.body + 5.)),
                )
            })
            .child(div().flex_none().h(px(ui.metrics().panel_gap)))
            .child(actions)
            .capture_key_down(move |e, w, cx| {
                if e.keystroke.modifiers.modified() {
                    return;
                }
                if matches!(e.keystroke.key.as_str(), "pageup" | "pagedown") {
                    page(&scroll, e.keystroke.key == "pageup");
                    w.refresh();
                    w.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if alert_repeat(&e.keystroke.key, e.is_held) {
                    cx.stop_propagation();
                    w.prevent_default();
                }
            });
        Some(m.host(
            ui,
            panel,
            self.title,
            self.description,
            true,
            move |_, w, cx| send(&dismiss, w, cx),
        ))
    }
}
