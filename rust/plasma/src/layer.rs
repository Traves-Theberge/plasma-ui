//! Viewport barrier and cancel-first dialog matching plasma/focus.blood.
use crate::{
    Action, Plasma,
    tokens::{Interaction, SCRIM},
};
use gpui::{
    App, Div, FocusHandle, FontWeight, Role, SharedString, Window, base::FocusTrapElement, div,
    prelude::*, px, rgb, rgba,
};
use std::rc::Rc;

// Blood blends the scrim in linear light. GPUI alpha-composites the overlay
// in sRGB. Match the background luminance without rewriting host content.
pub(crate) fn scrim_alpha(background: u32) -> u32 {
    let encoded = (background & 255) as f32 / 255.;
    if encoded == 0. {
        return (SCRIM * 255.).round() as u32;
    }
    let light = if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    };
    let dim = light * (1. - SCRIM);
    let out = if dim <= 0.0031308 {
        12.92 * dim
    } else {
        1.055 * dim.powf(1. / 2.4) - 0.055
    };
    ((1. - out / encoded) * 255.).round() as u32
}

pub struct Dialog<'a> {
    pub title: SharedString,
    pub trap: &'a FocusHandle,
    pub close: &'a FocusHandle,
}

impl Plasma {
    /// Render in the root's upper plane. Escape and Close request dismissal.
    /// Opening focus and restoration belong to the owning RootView.
    pub fn focus_dialog(
        self,
        dialog: Dialog<'_>,
        body: Div,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Div {
        self.dialog_actions(dialog, body, move |_, window, cx| dismiss(window, cx))
    }
    /// Preserve which action requested dismissal so the host can veto Escape.
    pub fn dialog_actions(
        self,
        dialog: Dialog<'_>,
        body: Div,
        dismiss: impl Fn(crate::dismissal::Reason, &mut Window, &mut App) + 'static,
    ) -> Div {
        use crate::dismissal::Reason;
        let p = self.palette();
        let dismiss = Rc::new(dismiss);
        let escape = dismiss.clone();
        let panel = self
            .column()
            .w_full()
            .max_w(px(368.))
            .gap(px(self.metrics().panel_gap))
            .bg(rgb(p.surface))
            .rounded(px(self.corners.dialog))
            .border(px(Interaction::default().stroke))
            .border_color(rgb(p.outline))
            .p(px(self.space.panel - Interaction::default().stroke))
            .child(
                self.row()
                    .child(
                        self.label(dialog.title.clone())
                            .flex_1()
                            .text_size(px(self.scale.heading))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        self.button("close", "Close", Action::Secondary, true)
                            .track_focus(dialog.close)
                            .focus(move |s| s.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                            .on_click(move |_, window, cx| dismiss(Reason::Close, window, cx)),
                    ),
            )
            .child(body);
        let host = div()
            .id("plasma-dialog")
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .p(px(self.space.group))
            .role(Role::Dialog)
            .aria_label(dialog.title)
            .a11y_synthetic_children(|builder| builder.parent_node().set_modal())
            .track_focus(dialog.trap)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
                    cx.stop_propagation();
                    window.prevent_default();
                    if !event.is_held {
                        escape(Reason::Escape, window, cx);
                    }
                }
            })
            .child(panel)
            .focus_trap("plasma-dialog", dialog.trap);
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(scrim_alpha(p.background)))
            .child(host)
    }
}
