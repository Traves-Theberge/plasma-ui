//! Overlay lifetimes and focus commands from plasma/stack.blood.
use super::*;
use crate::dismissal::{Layer, Reason, Request};

#[derive(Clone, Copy, Debug)]
pub struct OverlayPolicy {
    pub outside: bool,
    pub escape: bool,
    pub focus_outside: bool,
}
impl Default for OverlayPolicy {
    fn default() -> Self {
        Self {
            outside: true,
            escape: true,
            focus_outside: false,
        }
    }
}
pub(super) struct Peer<T> {
    layer: Layer,
    opener: T,
    slot: usize,
}
pub(super) fn initial<T: Copy + Eq>(children: &[FocusTarget<T>], id: Option<T>) -> Option<T> {
    children
        .iter()
        .find(|t| !t.disabled && Some(t.id) == id)
        .or_else(|| children.iter().find(|t| !t.disabled))
        .map(|t| t.id)
}
impl<T: Copy + Eq> RootView<T> {
    pub(crate) fn registered_peer(&self, panel: u64, opener: T) -> Option<Layer> {
        self.panels
            .iter()
            .find(|p| p.layer.panel == panel && p.opener == opener)
            .map(|p| p.layer)
    }
    pub(crate) fn has_panel(&self, key: u64) -> bool {
        self.panels.iter().any(|f| f.layer.panel == key)
    }
    /// Visible peers in paint order. A modal suspends the entire peer plane.
    pub fn overlay_count(&self) -> usize {
        if self.depth() == 0 {
            self.panels.len()
        } else {
            0
        }
    }
    pub fn overlay_at(&self, index: usize) -> Option<Layer> {
        self.panels[..self.overlay_count()]
            .get(index)
            .map(|f| f.layer)
    }
    pub fn top_layer(&self) -> Option<Layer> {
        if !self.attached() {
            return None;
        }
        if self.depth() == 0 {
            return self.panels.last().map(|f| f.layer);
        }
        Some(Self::modal_layer(self.current()))
    }
    pub(crate) fn modal_layer(owner: Scope) -> Layer {
        // GPUI uses the scoped dialog key for the panel hit target.
        Layer {
            owner,
            panel: owner.key(),
            instance: 0,
            outside: true,
            escape: true,
            focus_outside: false,
        }
    }
    /// Retain the exact returned token for delayed actions and focus the returned child.
    pub fn show_overlay(
        &mut self,
        owner: Scope,
        entry: Entry<T>,
        parent: &[FocusTarget<T>],
        children: &[FocusTarget<T>],
        policy: OverlayPolicy,
    ) -> Option<(Layer, T)> {
        if !self.owns(owner)
            || self.depth() != 0
            || entry.key == 0
            || entry.key == owner.key()
            || self.has_panel(entry.key)
        {
            return None;
        }
        let slot = parent
            .iter()
            .position(|t| t.id == entry.opener && !t.disabled)?;
        let first = initial(children, entry.initial)?;
        self.generation = self.generation.checked_add(1)?;
        let layer = Layer {
            owner,
            panel: entry.key,
            instance: self.generation,
            outside: policy.outside,
            escape: policy.escape,
            focus_outside: policy.focus_outside,
        };
        self.panels.push(Peer {
            layer,
            slot,
            opener: entry.opener,
        });
        Some((layer, first))
    }
    /// Origin teardown is permitted while covered. It never redirects focus.
    pub fn forget_overlay(&mut self, layer: Layer) -> bool {
        let Some(index) = self.panels.iter().position(|f| f.layer == layer) else {
            return false;
        };
        self.panels.remove(index);
        true
    }
    /// None rejects the request. Some(Keep) preserves a real focus departure.
    pub fn dismiss_layer(
        &mut self,
        request: Request,
        parent: &[FocusTarget<T>],
    ) -> Option<Recovery<T>> {
        let top = self.top_layer()?;
        if !top.accepts(self, request) {
            return None;
        }
        if self.depth() > 0 {
            return Some(self.leave(top.owner, parent));
        }
        let peer = self.panels.pop()?;
        Some(if request.reason == Reason::FocusOutside {
            Recovery::Keep
        } else {
            crate::focus::landing(peer.opener, peer.slot, parent)
                .map_or(Recovery::Clear, Recovery::Focus)
        })
    }
    /// Rotate only the active lifetime. Preserve the parent's original return slot.
    pub fn replace_dialog(
        &mut self,
        owner: Scope,
        key: u64,
        children: &[FocusTarget<T>],
        preferred: Option<T>,
    ) -> Option<T> {
        if !self.owns(owner) || key == 0 || key == self.base.key || self.has_panel(key) {
            return None;
        }
        let (frame, ancestors) = self.frames.split_last_mut()?;
        if ancestors.iter().any(|f| f.owner.key() == key) {
            return None;
        }
        let target = initial(children, preferred)?;
        self.serial = self.serial.checked_add(1)?;
        frame.owner = Scope {
            key,
            instance: self.serial,
            ..owner
        };
        self.live = None;
        Some(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const fn live(id: u8) -> FocusTarget<u8> {
        FocusTarget {
            id,
            disabled: false,
        }
    }
    const P: [FocusTarget<u8>; 2] = [live(1), live(2)];
    fn entry(key: u64) -> Entry<u8> {
        Entry {
            key,
            opener: 1,
            initial: Some(8),
        }
    }
    fn peer(root: &mut RootView<u8>, key: u64) -> Layer {
        root.show_overlay(root.current(), entry(key), &P, &P, OverlayPolicy::default())
            .unwrap()
            .0
    }
    fn close(layer: Layer) -> Request {
        Request {
            layer,
            reason: Reason::Close,
        }
    }
    #[test]
    fn covered_peers_reject_requests_and_can_retire() {
        let mut r = RootView::new(10);
        let base = r.current();
        let a = peer(&mut r, 11);
        let b = peer(&mut r, 12);
        assert_eq!(r.overlay_at(0), Some(a));
        assert_eq!(r.overlay_at(1), Some(b));
        assert_eq!(r.dismiss_layer(close(a), &P), None);
        assert_eq!(r.enter(base, entry(11), &P, &P), None);
        assert_eq!(r.enter(base, entry(13), &P, &P), Some(1));
        assert_eq!(r.overlay_count(), 0);
        assert_eq!(r.overlay_at(0), None);
        assert_eq!(r.dismiss_layer(close(b), &P), None);
        assert!(r.forget_overlay(a));
        assert_eq!(r.replace_dialog(r.current(), 12, &P, None), None);
        assert_eq!(
            r.dismiss_layer(close(r.top_layer().unwrap()), &P),
            Some(Recovery::Focus(1))
        );
        assert_eq!(r.top_layer(), Some(b));
        assert_eq!(
            r.dismiss_layer(close(b), &[live(7)]),
            Some(Recovery::Focus(7))
        );
        let fresh = peer(&mut r, 12);
        assert_ne!(fresh, b);
        assert_eq!(r.dismiss_layer(close(b), &P), None);
        r.close();
        assert_eq!(r.overlay_count(), 0);
        assert!(!r.forget_overlay(fresh));
    }
    #[test]
    fn policy_and_window_are_part_of_the_token() {
        let mut r = RootView::new(10);
        let foreign = peer(&mut RootView::new(10), 11);
        let (layer, id) = r
            .show_overlay(
                r.current(),
                entry(11),
                &P,
                &P,
                OverlayPolicy {
                    outside: false,
                    escape: false,
                    focus_outside: true,
                },
            )
            .unwrap();
        assert_eq!(id, 1);
        assert_eq!(r.dismiss_layer(close(foreign), &P), None);
        for reason in [Reason::Outside, Reason::Escape] {
            assert_eq!(r.dismiss_layer(Request { layer, reason }, &P), None);
        }
        assert_eq!(
            r.dismiss_layer(
                close(Layer {
                    escape: true,
                    ..layer
                }),
                &P
            ),
            None
        );
        let request = layer.focus(&r, true, &[99], &[]).unwrap();
        assert_eq!(r.dismiss_layer(request, &P), Some(Recovery::Keep));
        assert_eq!(r.top_layer(), None);
    }
    #[test]
    fn replacement_is_atomic_and_preserves_parent_return() {
        let mut r = RootView::new(10);
        r.enter(r.current(), entry(11), &P, &P).unwrap();
        let parent = r.current();
        r.enter(parent, entry(12), &P, &P).unwrap();
        let old = r.top_layer().unwrap();
        assert_eq!(r.replace_dialog(parent, 13, &P, None), None);
        assert_eq!(r.replace_dialog(old.owner, 11, &P, None), None);
        assert_eq!(r.replace_dialog(old.owner, 12, &[], None), None);
        assert_eq!(r.top_layer(), Some(old));
        assert_eq!(r.replace_dialog(old.owner, 12, &P, Some(2)), Some(2));
        assert_eq!(r.dismiss_layer(close(old), &P), None);
        assert_eq!(r.depth(), 2);
        assert_eq!(r.leave(r.current(), &P), Recovery::Focus(1));
        assert_eq!(r.current(), parent);
    }
}
