//! Controlled dialog over a managed popup. The host owns data and focus handles.
use super::*;
use crate::{Action, Plasma};
use gpui::{
    App, FocusHandle, FontWeight, Role, Window,
    base::{Button, FocusTrapElement},
    div, rgb, rgba,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PopoverMode {
    Nonmodal,
    Modal,
}
#[derive(Clone, Copy)]
pub struct PopoverOpen {
    request: PopupOpen,
    mode: PopoverMode,
}
#[derive(Clone, Copy)]
pub enum PopoverEvent {
    Show(PopoverOpen),
    Dismiss(Request),
}
#[derive(Clone, Copy)]
pub struct Popover<'a> {
    pub popup: ManagedPopup,
    pub mode: PopoverMode,
    pub title: &'a str,
    pub description: &'a str,
    /// Stable application focus ID reserved for the built-in Close button.
    pub close_id: usize,
    pub close_label: &'a str,
}
type Root = RootView<usize>;
type Target = FocusTarget<usize>;
impl Popover<'_> {
    pub fn request(self, root: &Root) -> PopoverOpen {
        PopoverOpen {
            request: self.popup.request(root),
            mode: self.mode,
        }
    }
    pub fn registered(self, root: &Root) -> Option<Layer> {
        match self.mode {
            PopoverMode::Nonmodal => self.popup.registered(root),
            PopoverMode::Modal => root
                .modal_owner(self.popup.destination, self.popup.trigger)
                .map(Root::modal_layer),
        }
    }
    pub fn layer(self, root: &Root) -> Option<Layer> {
        match self.mode {
            PopoverMode::Nonmodal => self.popup.layer(root),
            PopoverMode::Modal => self.registered(root).filter(|l| root.owns(l.owner)),
        }
    }
    pub fn trigger(
        self,
        root: &Root,
        id: usize,
        enabled: bool,
        button: Button,
        send: impl Fn(&PopoverEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        let open = self.layer(root);
        let event = match open {
            Some(layer) => PopoverEvent::Dismiss(Request {
                layer,
                reason: Reason::Close,
            }),
            None => PopoverEvent::Show(self.request(root)),
        };
        let enabled = enabled && !self.title.is_empty() && self.popup.trigger == id;
        button
            .disabled(!enabled)
            .tab_stop(enabled)
            .aria_expanded(open.is_some())
            .when(enabled, |b| b.on_click(move |_, w, cx| send(&event, w, cx)))
    }
    pub fn open(
        self,
        root: &mut Root,
        token: PopoverOpen,
        offer: Option<Placed>,
        parent: &[Target],
        children: &[Target],
        initial: Option<usize>,
    ) -> Option<(Layer, usize)> {
        if self.title.is_empty()
            || self.close_id == 0
            || self.close_id == self.popup.trigger
            || token.mode != self.mode
            || !self.popup.permits(root, token.request)
            || self.registered(root).is_some()
            || !offered(offer?)
        {
            return None;
        }
        let id = initial
            .filter(|&id| children.iter().any(|t| t.id == id && !t.disabled))
            .unwrap_or(self.close_id);
        let targets = [Target {
            id,
            disabled: false,
        }];
        if self.mode == PopoverMode::Nonmodal {
            return self.popup.open(
                root,
                token.request,
                offer,
                parent,
                &targets,
                Some(id),
                OverlayPolicy {
                    focus_outside: true,
                    ..Default::default()
                },
            );
        }
        let next = root.generation.checked_add(1)?;
        let target = root.enter(
            token.request.owner,
            Entry {
                key: self.popup.destination,
                opener: self.popup.trigger,
                initial: Some(id),
            },
            parent,
            &targets,
        )?;
        root.generation = next;
        Some((root.top_layer()?, target))
    }
    pub fn dismiss(
        self,
        root: &mut Root,
        request: Request,
        parent: &[Target],
    ) -> Option<Recovery<usize>> {
        if self.layer(root)? != request.layer {
            return None;
        }
        root.dismiss_layer(request, parent)
    }
    pub fn unmount(
        self,
        root: &mut Root,
        layer: Layer,
        inside: bool,
        parent: &[Target],
    ) -> Option<Recovery<usize>> {
        if self.registered(root)? != layer {
            return None;
        }
        match self.mode {
            PopoverMode::Nonmodal => self.popup.unmount(root, layer, inside, parent),
            PopoverMode::Modal => Some(root.unmount(layer.owner, parent)),
        }
    }
    /// Call from the window host before ordinary dispatch. When the trigger
    /// is clickable beneath a nonmodal panel, supply its live bounds. A modal
    /// treats the same press as an outside action on the barrier.
    pub fn pointer(
        self,
        root: &Root,
        gesture: &mut Gesture,
        geometry: Geometry<'_>,
        event: Pointer,
        position: (f32, f32),
        trigger: Option<Rect>,
    ) -> Route {
        let Some(layer) = self.layer(root) else {
            return Route::Pass;
        };
        if root.top_layer() != Some(layer) {
            return Route::Pass;
        }
        match self.mode {
            PopoverMode::Modal => gesture.route(root, layer, geometry, event, position),
            PopoverMode::Nonmodal => self
                .popup
                .pointer(root, gesture, geometry, event, position, trigger),
        }
    }
    pub fn departure(
        self,
        root: &Root,
        panel: &FocusHandle,
        pressed_trigger: bool,
        window: &Window,
        cx: &App,
    ) -> Option<Request> {
        let layer = self.layer(root)?;
        if pressed_trigger || root.top_layer() != Some(layer) || self.mode == PopoverMode::Modal {
            return None;
        }
        layer.focus_departure(root, panel, &[], window, cx)
    }
    /// Put this surface last in the window stack. Use RootView::render to
    /// isolate background accessibility for a modal.
    pub fn render(
        self,
        root: &Root,
        host: u64,
        declared: &[u64],
        offer: Option<Placed>,
        ui: Plasma,
        trap: &FocusHandle,
        close: &FocusHandle,
        body: Div,
        send: impl Fn(&PopoverEvent, &mut Window, &mut App) + 'static,
    ) -> Option<Div> {
        let layer = self.layer(root)?;
        let modal = self.mode == PopoverMode::Modal;
        let portal = Portal {
            host: self.popup.host,
            origin: self.popup.trigger as u64,
            owner: layer.owner,
        };
        if !portal.accepts(root, host, declared, self.popup.destination, modal) {
            return None;
        }
        let r = offer.filter(|p| offered(*p))?.rect;
        let p = ui.palette();
        let send = Rc::new(send);
        let escape = send.clone();
        let title: gpui::SharedString = self.title.to_owned().into();
        let description = self.description.to_owned();
        let panel = ui
            .column()
            .absolute()
            .left(px(r.x))
            .top(px(r.y))
            .w(px(r.width))
            .h(px(r.height))
            .overflow_hidden()
            .occlude()
            .bg(rgb(p.surface))
            .rounded(px(ui.corners.panel))
            .border_1()
            .border_color(rgb(p.outline))
            .p(px(ui.space.block - 1.))
            .gap(px(ui.metrics().gap))
            .child(
                ui.row()
                    .child(
                        ui.label(title.clone())
                            .flex_1()
                            .text_size(px(ui.scale.heading))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        ui.button(
                            "close",
                            self.close_label.to_owned(),
                            Action::Secondary,
                            true,
                        )
                        .track_focus(close)
                        .focus(move |s| s.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                        .on_click(move |_, w, cx| {
                            send(
                                &PopoverEvent::Dismiss(Request {
                                    layer,
                                    reason: Reason::Close,
                                }),
                                w,
                                cx,
                            )
                        }),
                    ),
            )
            .when(!description.is_empty(), |d| {
                d.child(
                    ui.label(description.clone())
                        .text_color(rgb(p.muted))
                        .text_size(px(ui.scale.body))
                        .line_height(px(ui.scale.body + 5.)),
                )
            })
            .child(body)
            .id(("popover", self.popup.destination))
            .role(Role::Dialog)
            .aria_label(title)
            .a11y_synthetic_children(move |b| {
                if modal {
                    b.parent_node().set_modal();
                }
                if !description.is_empty() {
                    b.parent_node().set_description(description.clone());
                }
            })
            .track_focus(trap)
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" && !e.keystroke.modifiers.modified() {
                    cx.stop_propagation();
                    w.prevent_default();
                    if !e.is_held {
                        escape(
                            &PopoverEvent::Dismiss(Request {
                                layer,
                                reason: Reason::Escape,
                            }),
                            w,
                            cx,
                        );
                    }
                }
            });
        Some(if modal {
            div()
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgba(crate::layer::scrim_alpha(p.background)))
                .child(panel.focus_trap(("popover-trap", self.popup.destination), trap))
        } else {
            div().absolute().inset_0().child(panel)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::PlacementSpec;
    const MODES: [PopoverMode; 2] = [PopoverMode::Nonmodal, PopoverMode::Modal];
    fn pop(mode: PopoverMode) -> Popover<'static> {
        Popover {
            popup: ManagedPopup::new(1, 2, 3),
            mode,
            title: "Spalten",
            description: "",
            close_id: 4,
            close_label: "Schließen",
        }
    }
    fn offer() -> Option<Placed> {
        PlacementSpec {
            rtl: true,
            ..Default::default()
        }
        .place(
            Rect {
                x: 25.,
                y: 5.,
                width: 48.,
                height: 24.,
            },
            Rect {
                x: 0.,
                y: 0.,
                width: 320.,
                height: 240.,
            },
            (100., 100.),
        )
    }
    const A: Target = Target {
        id: 2,
        disabled: false,
    };
    const B: Target = Target {
        id: 5,
        disabled: false,
    };
    const OFF: Target = Target {
        disabled: true,
        ..A
    };
    #[test]
    fn rejects_invalid_inputs_and_never_replays_an_open() {
        for mode in MODES {
            let mut r = Root::new(1);
            let p = pop(mode);
            let token = p.request(&r);
            let other = pop(if mode == MODES[0] { MODES[1] } else { MODES[0] });
            for invalid in [other, Popover { title: "", ..p }] {
                assert_eq!(invalid.open(&mut r, token, offer(), &[A], &[], None), None);
            }
            for invalid in [OFF, B] {
                assert_eq!(p.open(&mut r, token, offer(), &[invalid], &[], None), None);
            }
            assert_eq!(p.open(&mut r, token, None, &[A], &[], None), None);
            let (layer, id) = p
                .open(&mut r, token, offer(), &[A], &[OFF], Some(2))
                .unwrap();
            assert_eq!(id, 4);
            let during = p.request(&r);
            let req = Request {
                layer,
                reason: Reason::Escape,
            };
            assert_eq!(other.dismiss(&mut r, req, &[A]), None);
            assert_eq!(p.dismiss(&mut r, req, &[OFF, B]), Some(Recovery::Focus(5)));
            for stale in [token, during] {
                assert_eq!(p.open(&mut r, stale, offer(), &[A], &[], None), None);
            }
            let new = p.request(&r);
            let (replacement, id) = p.open(&mut r, new, offer(), &[A], &[B], Some(5)).unwrap();
            assert_eq!(id, 5);
            assert_ne!(layer, replacement);
            assert_eq!(p.dismiss(&mut r, req, &[A]), None);
            assert_eq!(r.top_layer(), Some(replacement));
        }
    }
    #[test]
    fn only_the_modal_barrier_intercepts_the_opener() {
        for mode in MODES {
            let mut root = Root::new(1);
            let p = pop(mode);
            let token = p.request(&root);
            let (layer, _) = p.open(&mut root, token, offer(), &[A], &[], None).unwrap();
            let trigger = Rect {
                x: 25.,
                y: 5.,
                width: 48.,
                height: 24.,
            };
            let mut gesture = Gesture::default();
            let mut route = |event| {
                p.pointer(
                    &root,
                    &mut gesture,
                    Geometry {
                        viewport: Rect {
                            x: 0.,
                            y: 0.,
                            width: 320.,
                            height: 240.,
                        },
                        panel: offer().map(|p| p.rect),
                        branches: &[],
                    },
                    event,
                    (30., 12.),
                    Some(trigger),
                )
            };
            let modal = mode == PopoverMode::Modal;
            assert_eq!(
                route(Pointer::Down),
                if modal { Route::Consume } else { Route::Pass }
            );
            assert_eq!(
                route(Pointer::Up),
                if modal {
                    Route::Request(Request {
                        layer,
                        reason: Reason::Outside,
                    })
                } else {
                    Route::Pass
                }
            );
        }
    }
    #[test]
    fn retirement_removes_only_owned_descendants() {
        for mode in MODES {
            let mut r = Root::new(1);
            let p = pop(mode);
            let token = p.request(&r);
            let (layer, id) = p.open(&mut r, token, offer(), &[A], &[], None).unwrap();
            assert_eq!(id, p.close_id);
            r.enter(
                r.current(),
                Entry {
                    key: 6,
                    opener: id,
                    initial: None,
                },
                &[Target {
                    id,
                    disabled: false,
                }],
                &[B],
            )
            .unwrap();
            let child = r.current();
            assert_eq!(p.layer(&r), None);
            assert_eq!(p.registered(&r), Some(layer));
            assert_eq!(
                p.dismiss(
                    &mut r,
                    Request {
                        layer,
                        reason: Reason::Close
                    },
                    &[A]
                ),
                None
            );
            let result = p.unmount(&mut r, layer, true, &[B]);
            assert_eq!(p.unmount(&mut r, layer, true, &[A]), None);
            if mode == PopoverMode::Modal {
                assert_eq!(result, Some(Recovery::Focus(5)));
                assert_eq!(r.depth(), 0);
                assert_eq!(r.leave(child, &[A]), Recovery::Keep);
            } else {
                assert_eq!(result, Some(Recovery::Keep));
                assert!(r.owns(child));
                assert_eq!(r.leave(child, &[B]), Recovery::Focus(5));
            }
        }
    }
}
