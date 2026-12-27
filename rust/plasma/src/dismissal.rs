//! Controlled dismissal, translated from layer.blood. The host supplies
//! committed geometry and forwards only primary pointer events.
use crate::{
    placement::Rect,
    root::{RootView, Scope},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    pub owner: Scope,
    pub panel: u64,
    pub instance: u64,
    pub outside: bool,
    pub escape: bool,
    pub focus_outside: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Outside,
    FocusOutside,
    Escape,
    Close,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub layer: Layer,
    pub reason: Reason,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Pass,
    Consume,
    Request(Request),
}
impl Layer {
    pub fn live<T: Copy + Eq>(self, root: &RootView<T>) -> bool {
        root.owns(self.owner) && self.panel != 0 && (root.depth() > 0 || self.instance != 0)
    }
    pub fn accepts<T: Copy + Eq>(self, root: &RootView<T>, request: Request) -> bool {
        self == request.layer
            && self.live(root)
            && match request.reason {
                Reason::Outside => self.outside,
                Reason::FocusOutside => self.focus_outside,
                Reason::Escape => self.escape,
                Reason::Close => true,
            }
    }
    /// Called from on_focus_out after a committed GPUI focus transition.
    /// Blur without a new target must leave the layer open.
    pub fn focus_departure<T: Copy + Eq>(
        self,
        root: &RootView<T>,
        panel: &gpui::FocusHandle,
        branches: &[gpui::FocusHandle],
        window: &gpui::Window,
        cx: &gpui::App,
    ) -> Option<Request> {
        if !self.live(root)
            || !self.focus_outside
            || window.focused(cx).is_none()
            || panel.contains_focused(window, cx)
            || branches.iter().any(|b| b.contains_focused(window, cx))
        {
            return None;
        }
        Some(Request {
            layer: self,
            reason: Reason::FocusOutside,
        })
    }
    pub fn focus<T: Copy + Eq>(
        self,
        root: &RootView<T>,
        mounted: bool,
        path: &[u64],
        branches: &[u64],
    ) -> Option<Request> {
        (self.live(root)
            && self.focus_outside
            && mounted
            && !path.is_empty()
            && !path
                .iter()
                .any(|id| *id == self.panel || branches.contains(id)))
        .then_some(Request {
            layer: self,
            reason: Reason::FocusOutside,
        })
    }
}
#[derive(Clone, Copy)]
pub enum Pointer {
    Down,
    Move,
    Up,
    Cancel,
}
#[derive(Default)]
pub struct Gesture(Option<(Layer, (f32, f32), bool)>);
pub struct Geometry<'a> {
    pub viewport: Rect,
    pub panel: Option<Rect>,
    pub branches: &'a [Rect],
}
fn contains(r: Rect, (x, y): (f32, f32)) -> bool {
    x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}
impl Gesture {
    pub fn cancel(&mut self) {
        self.0 = None
    }
    pub fn active(&self) -> bool {
        self.0.is_some()
    }
    pub fn route<T: Copy + Eq>(
        &mut self,
        root: &RootView<T>,
        layer: Layer,
        g: Geometry<'_>,
        event: Pointer,
        p: (f32, f32),
    ) -> Route {
        self.route_with_trigger(root, layer, g, event, p, None)
    }
    /// An origin press belongs to the trigger, just like a registered branch.
    pub fn route_with_trigger<T: Copy + Eq>(
        &mut self,
        root: &RootView<T>,
        layer: Layer,
        g: Geometry<'_>,
        event: Pointer,
        p: (f32, f32),
        trigger: Option<Rect>,
    ) -> Route {
        if matches!(event, Pointer::Cancel) || !layer.live(root) {
            self.cancel();
            return Route::Pass;
        }
        let usable =
            contains(g.viewport, p) && g.panel.is_some_and(|r| r.width > 0. && r.height > 0.);
        let outside = usable
            && !trigger.is_some_and(|r| contains(r, p))
            && !contains(g.panel.unwrap(), p)
            && !g.branches.iter().any(|r| contains(*r, p));
        if matches!(event, Pointer::Down) {
            self.cancel();
            if !usable {
                return Route::Consume;
            }
            if !outside {
                return Route::Pass;
            }
            self.0 = Some((layer, p, layer.outside));
            return Route::Consume;
        }
        let Some((owner, start, valid)) = self.0.take() else {
            return Route::Pass;
        };
        let valid = valid
            && owner == layer
            && outside
            && (p.0 - start.0).powi(2) + (p.1 - start.1).powi(2) <= 16.;
        if matches!(event, Pointer::Move) {
            self.0 = Some((owner, start, valid))
        } else if valid {
            return Route::Request(Request {
                layer,
                reason: Reason::Outside,
            });
        }
        Route::Consume
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_drags_stale_requests_and_branches() {
        let root = RootView::<usize>::new(1);
        let l = Layer {
            owner: root.current(),
            panel: 2,
            instance: 1,
            outside: true,
            escape: true,
            focus_outside: true,
        };
        let r = Rect {
            x: 0.,
            y: 0.,
            width: 100.,
            height: 100.,
        };
        let branch = [Rect {
            x: 60.,
            width: 10.,
            ..r
        }];
        let mut g = Gesture::default();
        let mut route = |e, x| {
            g.route(
                &root,
                l,
                Geometry {
                    viewport: r,
                    panel: Some(Rect { width: 20., ..r }),
                    branches: &branch,
                },
                e,
                (x, 10.),
            )
        };
        use Pointer::*;
        for x in [10., 62.] {
            assert_eq!(route(Down, x), Route::Pass);
            assert_eq!(route(Up, 40.), Route::Pass)
        }
        route(Down, 40.);
        route(Move, 45.);
        assert_eq!(route(Up, 40.), Route::Consume);
        route(Down, 40.);
        route(Cancel, 40.);
        assert_eq!(route(Up, 40.), Route::Pass);
        route(Down, 40.);
        let Route::Request(req) = route(Up, 44.) else {
            panic!()
        };
        assert!(l.accepts(&root, req));
        assert!(!Layer { instance: 2, ..l }.accepts(&root, req));
        assert!(l.focus(&root, true, &[4, 3], &[3]).is_none());
        assert!(l.focus(&root, true, &[], &[]).is_none());
        assert!(l.focus(&root, true, &[4], &[]).is_some());
    }
}
