//! Cancel-first confirmation using the GPUI Kit window's modal stack.
use super::{Action, Plasma};
use gpui::{App, SharedString, Window, component::WindowExt, prelude::*, px, rgb};
use std::{cell::Cell, rc::Rc};

pub struct Confirmation {
    pub title: SharedString,
    pub detail: SharedString,
    pub action: SharedString,
    pub kind: Action,
    pub enabled: bool,
}

impl Plasma {
    /// A response is delivered once per opening. Escape and Cancel report false.
    pub fn confirmation(
        self,
        spec: Confirmation,
        window: &mut Window,
        cx: &mut App,
        respond: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) {
        let cancel = cx.focus_handle();
        let accept = cx.focus_handle();
        let initial = Cell::new(true);
        let answered = Cell::new(false);
        let finish = Rc::new(move |accepted: bool, window: &mut Window, cx: &mut App| {
            if !answered.replace(true) {
                respond(&accepted, window, cx);
            }
        });
        window.open_dialog(cx, move |dialog, window, cx| {
            if initial.replace(false) {
                cancel.focus(window, cx);
            }
            let escape = finish.clone();
            let mut actions = self.row().justify_end();
            for (id, name, kind, enabled, handle, accepted) in [
                (
                    "cancel",
                    "Cancel".into(),
                    Action::Secondary,
                    true,
                    &cancel,
                    false,
                ),
                (
                    "accept",
                    spec.action.clone(),
                    spec.kind,
                    spec.enabled,
                    &accept,
                    true,
                ),
            ] {
                let reply = finish.clone();
                actions = actions.child(
                    self.button(id, name, kind, enabled)
                        .track_focus(handle)
                        .on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            reply(accepted, window, cx);
                        }),
                );
            }
            let enter = finish.clone();
            let target = accept.clone();
            dialog
                .centered()
                .w(px(368.))
                .title(spec.title.clone())
                .close_button(false)
                .overlay_closable(false)
                .on_ok(move |_, window, cx| {
                    let accepted = spec.enabled && target.is_focused(window);
                    enter(accepted, window, cx);
                    true
                })
                .on_cancel(move |_, window, cx| {
                    escape(false, window, cx);
                    true
                })
                .child(
                    self.label(spec.detail.clone())
                        .text_color(rgb(self.palette().muted)),
                )
                .footer(actions)
        });
    }
}
