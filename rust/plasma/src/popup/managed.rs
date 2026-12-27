pub(super) mod popover;
use crate::{
    dismissal::{Geometry, Gesture, Pointer, Route},
    placement::Rect,
};
// Root-managed nonmodal surfaces from popup.blood. One registration per destination.
use super::{Portal, RootView, Scope};
use crate::{
    dismissal::{Layer, Reason, Request},
    focus::{FocusTarget, Recovery},
    placement::Placed,
    root::{Entry, OverlayPolicy},
};
use gpui::{Div, prelude::*, px};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManagedPopup {
    host: u64,
    trigger: usize,
    destination: u64,
}
#[derive(Clone, Copy)]
pub struct PopupOpen {
    popup: ManagedPopup,
    owner: Scope,
    generation: u64,
}
fn offered(p: Placed) -> bool {
    let r = p.rect;
    r.width > 0.
        && r.height > 0.
        && r.x >= 0.
        && r.y >= 0.
        && (r.x + r.width).is_finite()
        && (r.y + r.height).is_finite()
}
impl ManagedPopup {
    /// GPUI uses a single stable destination ID for the panel and its hit target.
    pub const fn new(host: u64, trigger: usize, destination: u64) -> Self {
        Self {
            host,
            trigger,
            destination,
        }
    }
    pub fn request(self, root: &RootView<usize>) -> PopupOpen {
        PopupOpen {
            popup: self,
            owner: root.current(),
            // An open trigger must never enqueue a later reopening.
            generation: if root.has_panel(self.destination) {
                0
            } else {
                root.generation
            },
        }
    }
    pub fn registered(self, root: &RootView<usize>) -> Option<Layer> {
        root.registered_peer(self.destination, self.trigger)
    }
    pub fn layer(self, root: &RootView<usize>) -> Option<Layer> {
        if root.depth() == 0 {
            self.registered(root)
        } else {
            None
        }
    }
    /// Route plain Escape only. Modified keys belong to the host or editor.
    pub fn escape(self, root: &RootView<usize>, held: bool, trigger_focused: bool) -> Route {
        if held
            && trigger_focused
            && self.trigger != 0
            && root.attached()
            && root.top_layer().is_none()
        {
            return Route::Consume;
        }
        let Some(layer) = self.layer(root) else {
            return Route::Pass;
        };
        if root.top_layer() != Some(layer) {
            return Route::Pass;
        }
        if held || !layer.escape {
            return Route::Consume;
        }
        Route::Request(Request {
            layer,
            reason: Reason::Escape,
        })
    }
    /// Forward primary events in the same coordinate space as the panel.
    pub fn pointer(
        self,
        root: &RootView<usize>,
        gesture: &mut Gesture,
        geometry: Geometry<'_>,
        event: Pointer,
        point: (f32, f32),
        trigger: Option<Rect>,
    ) -> Route {
        let Some(layer) = self.layer(root) else {
            return Route::Pass;
        };
        if root.top_layer() != Some(layer) {
            return Route::Pass;
        }
        gesture.route_with_trigger(root, layer, geometry, event, point, trigger)
    }
    fn permits(self, root: &RootView<usize>, request: PopupOpen) -> bool {
        !(request.popup != self
            || request.generation != root.generation
            || self.host == 0
            || self.trigger == 0
            || self.destination == 0
            || self.host == self.destination
            || [self.host, self.destination].contains(&(self.trigger as u64)))
    }
    pub fn open(
        self,
        root: &mut RootView<usize>,
        request: PopupOpen,
        offer: Option<Placed>,
        parent: &[FocusTarget<usize>],
        children: &[FocusTarget<usize>],
        initial: Option<usize>,
        policy: OverlayPolicy,
    ) -> Option<(Layer, usize)> {
        if !self.permits(root, request) || !offered(offer?) {
            return None;
        }
        root.show_overlay(
            request.owner,
            Entry {
                key: self.destination,
                opener: self.trigger,
                initial,
            },
            parent,
            children,
            policy,
        )
    }
    pub fn dismiss(
        self,
        root: &mut RootView<usize>,
        request: Request,
        parent: &[FocusTarget<usize>],
    ) -> Option<Recovery<usize>> {
        if self.layer(root)? != request.layer {
            return None;
        }
        root.dismiss_layer(request, parent)
    }
    /// Query focus on the committed panel before removing its origin.
    pub fn unmount(
        self,
        root: &mut RootView<usize>,
        layer: Layer,
        focus_inside: bool,
        parent: &[FocusTarget<usize>],
    ) -> Option<Recovery<usize>> {
        if self.registered(root)? != layer {
            return None;
        }
        if focus_inside && root.top_layer() == Some(layer) {
            return root.dismiss_layer(
                Request {
                    layer,
                    reason: Reason::Close,
                },
                parent,
            );
        }
        root.forget_overlay(layer).then_some(Recovery::Keep)
    }
    /// Declare last inside the local stack. Physical offsets are already mirrored
    /// by placement. The child keeps its own content direction and ancestor clip.
    pub fn render(
        self,
        root: &RootView<usize>,
        host: u64,
        declared: &[u64],
        offer: Option<Placed>,
        draw: impl FnOnce(Layer, Placed) -> Div,
    ) -> Option<Div> {
        let layer = self.layer(root)?;
        let out = offer.filter(|p| offered(*p))?;
        let portal = Portal {
            host: self.host,
            origin: self.trigger as u64,
            owner: layer.owner,
        };
        if !portal.accepts(root, host, declared, self.destination, false) {
            return None;
        }
        let r = out.rect;
        Some(
            draw(layer, out)
                .absolute()
                .left(px(r.x))
                .top(px(r.y))
                .w(px(r.width))
                .h(px(r.height))
                .occlude(),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::PlacementSpec;
    const P: ManagedPopup = ManagedPopup::new(1, 2, 3);
    const ORDER: [FocusTarget<usize>; 2] = [
        FocusTarget {
            id: 2,
            disabled: false,
        },
        FocusTarget {
            id: 5,
            disabled: false,
        },
    ];
    fn offer() -> Option<Placed> {
        let a = Rect {
            x: 5.,
            y: 5.,
            width: 10.,
            height: 10.,
        };
        PlacementSpec::default().place(
            a,
            Rect {
                x: 0.,
                y: 0.,
                width: 100.,
                height: 100.,
            },
            (25., 30.),
        )
    }
    fn show(r: &mut RootView<usize>, request: PopupOpen) -> Option<Layer> {
        P.open(
            r,
            request,
            offer(),
            &ORDER,
            &ORDER,
            None,
            Default::default(),
        )
        .map(|x| x.0)
    }
    #[test]
    fn close_rejects_open_trigger_requests_and_absorbs_escape_repeats() {
        let mut root = RootView::new(1);
        let request = P.request(&root);
        show(&mut root, request).unwrap();
        let stale = P.request(&root);
        let Route::Request(close) = P.escape(&root, false, false) else {
            panic!()
        };
        assert_eq!(
            P.dismiss(&mut root, close, &ORDER),
            Some(Recovery::Focus(2))
        );
        assert_eq!(show(&mut root, stale), None);
        assert_eq!(P.escape(&root, true, true), Route::Consume);
        assert_eq!(P.escape(&root, true, false), Route::Pass);
        assert_eq!(P.escape(&root, false, true), Route::Pass);
    }
    #[test]
    fn expired_requests_cannot_mutate_a_replacement() {
        let mut root = RootView::new(1);
        let request = P.request(&root);
        assert!(
            P.open(
                &mut root,
                request,
                None,
                &ORDER,
                &ORDER,
                None,
                Default::default()
            )
            .is_none()
        );
        let layer = show(&mut root, request).unwrap();
        assert_eq!(
            P.unmount(&mut root, layer, true, &ORDER[1..]),
            Some(Recovery::Focus(5))
        );
        assert_eq!(show(&mut root, request), None);
        let next = P.request(&root);
        let new = show(&mut root, next).unwrap();
        assert_eq!(P.unmount(&mut root, layer, true, &ORDER), None);
        assert_eq!(
            P.dismiss(
                &mut root,
                Request {
                    layer,
                    reason: Reason::Escape
                },
                &ORDER
            ),
            None
        );
        assert_eq!(root.top_layer(), Some(new));
    }
    #[test]
    fn local_host_clipping_and_retirement_under_modal() {
        let mut r = RootView::new(1);
        let token = P.request(&r);
        let l = show(&mut r, token).unwrap();
        for (host, ids) in [(4, &[2][..]), (1, &[2, 3][..]), (1, &[][..])] {
            assert!(P.render(&r, host, ids, offer(), |_, _| panic!()).is_none());
        }
        let mut rtl = offer().unwrap();
        rtl.rect.x = 22.;
        let panel = P.render(&r, 1, &[2], Some(rtl), |_, placed| {
            assert_eq!(placed.rect.x, 22.);
            gpui::div().flex().flex_row_reverse()
        });
        assert!(panel.is_some());
        r.enter(
            r.current(),
            Entry {
                key: 6,
                opener: 2,
                initial: None,
            },
            &ORDER,
            &ORDER,
        )
        .unwrap();
        assert!(P.layer(&r).is_none());
        assert_eq!(P.registered(&r), Some(l));
        assert_eq!(P.unmount(&mut r, l, true, &ORDER), Some(Recovery::Keep));
        assert_eq!(r.depth(), 1);
    }
}

#[cfg(test)]
mod routing {
    use super::*;
    #[test]
    fn trigger_passes_and_escape_stops_at_top() {
        let mut root = RootView::new(1);
        let p = ManagedPopup::new(1, 2, 3);
        let order = [FocusTarget {
            id: 2usize,
            disabled: false,
        }];
        let trigger = Rect {
            x: 5.,
            y: 5.,
            width: 20.,
            height: 20.,
        };
        let viewport = Rect {
            x: 0.,
            y: 0.,
            width: 120.,
            height: 120.,
        };
        let offer = crate::placement::PlacementSpec::default()
            .place(trigger, viewport, (25., 20.))
            .unwrap();
        let token = p.request(&root);
        let (l, _) = p
            .open(
                &mut root,
                token,
                Some(offer),
                &order,
                &order,
                None,
                Default::default(),
            )
            .unwrap();
        let mut gesture = Gesture::default();
        let mut route = |event, x| {
            p.pointer(
                &root,
                &mut gesture,
                Geometry {
                    viewport,
                    panel: Some(offer.rect),
                    branches: &[],
                },
                event,
                (x, 10.),
                Some(trigger),
            )
        };
        assert_eq!(route(Pointer::Down, 10.), Route::Pass);
        assert_eq!(route(Pointer::Down, 45.), Route::Consume);
        assert_eq!(
            route(Pointer::Up, 45.),
            Route::Request(Request {
                layer: l,
                reason: Reason::Outside
            })
        );
        assert_eq!(p.escape(&root, true, false), Route::Consume);
        assert_eq!(
            p.escape(&root, false, false),
            Route::Request(Request {
                layer: l,
                reason: Reason::Escape
            })
        );
        root.show_overlay(
            root.current(),
            Entry {
                key: 4,
                opener: 2,
                initial: None,
            },
            &order,
            &order,
            Default::default(),
        )
        .unwrap();
        assert_eq!(p.escape(&root, false, false), Route::Pass);
    }
}
