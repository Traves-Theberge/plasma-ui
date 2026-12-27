//! Logical window lifetime and owner checks from root.blood and scopes.blood.
//! Store one per window. The host applies returned focus commands to its handles.
mod stack;
use crate::{
    Plasma,
    focus::{FocusTarget, Recovery, recovery},
};
use gpui::{Div, div, prelude::*};
pub use stack::OverlayPolicy;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    lifetime: u64,
    key: u64,
    instance: u64,
}
impl Scope {
    pub fn key(self) -> u64 {
        self.key
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<T> {
    pub key: u64,
    pub opener: T,
    pub initial: Option<T>,
}
struct Frame<T> {
    owner: Scope,
    opener: T,
    slot: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Status,
    Validation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Announcement {
    Silent,
    Polite,
    Assertive,
}

pub struct RootView<T> {
    base: Scope,
    serial: u64,
    pub(crate) generation: u64,
    frames: Vec<Frame<T>>,
    panels: Vec<stack::Peer<T>>,
    live: Option<(Kind, String)>,
}

impl<T: Copy + Eq> RootView<T> {
    /// A zero key is inert. Reusing a key in another window still creates a new lifetime.
    pub fn new(key: u64) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let lifetime = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
            .expect("root lifetime space exhausted");
        Self {
            base: Scope {
                lifetime,
                key,
                instance: 0,
            },
            serial: 0,
            generation: 0,
            frames: vec![],
            panels: vec![],
            live: None,
        }
    }
    pub(crate) fn modal_owner(&self, key: u64, opener: T) -> Option<Scope> {
        self.frames
            .iter()
            .find(|f| f.owner.key == key && f.opener == opener)
            .map(|f| f.owner)
    }
    pub(crate) fn contains_scope(&self, owner: Scope) -> bool {
        self.frames.iter().any(|f| f.owner == owner)
    }
    pub fn attached(&self) -> bool {
        self.base.key != 0
    }
    pub fn current(&self) -> Scope {
        self.frames.last().map_or(self.base, |frame| frame.owner)
    }
    pub fn depth(&self) -> usize {
        self.frames.len()
    }
    pub fn owns(&self, owner: Scope) -> bool {
        self.attached() && self.current() == owner
    }
    pub fn close(&mut self) {
        self.frames.clear();
        self.panels.clear();
        self.live = None;
        self.base.key = 0;
    }
    /// None rejects a stale or invalid request without mutating the stack.
    pub fn enter(
        &mut self,
        owner: Scope,
        entry: Entry<T>,
        parent: &[FocusTarget<T>],
        children: &[FocusTarget<T>],
    ) -> Option<T> {
        if !self.owns(owner)
            || entry.key == 0
            || self.has_panel(entry.key)
            || entry.key == self.base.key
            || self.frames.iter().any(|f| f.owner.key == entry.key)
        {
            return None;
        }
        let slot = parent
            .iter()
            .position(|t| t.id == entry.opener && !t.disabled)?;
        let target = stack::initial(children, entry.initial)?;
        self.serial = self.serial.checked_add(1)?;
        let next = Scope {
            lifetime: self.base.lifetime,
            key: entry.key,
            instance: self.serial,
        };
        self.frames.push(Frame {
            owner: next,
            opener: entry.opener,
            slot,
        });
        self.live = None;
        Some(target)
    }
    pub fn leave(&mut self, owner: Scope, parent: &[FocusTarget<T>]) -> Recovery<T> {
        if !self.owns(owner) {
            return Recovery::Keep;
        }
        self.unmount(owner, parent)
    }
    pub fn unmount(&mut self, owner: Scope, parent: &[FocusTarget<T>]) -> Recovery<T> {
        let Some(i) = self.frames.iter().position(|f| f.owner == owner) else {
            return Recovery::Keep;
        };
        let frame = &self.frames[i];
        let target = crate::focus::landing(frame.opener, frame.slot, parent);
        self.frames.truncate(i);
        self.live = None;
        target.map_or(Recovery::Clear, Recovery::Focus)
    }
    pub fn repair(
        &self,
        owner: Scope,
        focused: Option<T>,
        before: &[FocusTarget<T>],
        after: &[FocusTarget<T>],
    ) -> Recovery<T> {
        if self.owns(owner) {
            recovery(focused, before, after)
        } else {
            Recovery::Keep
        }
    }
    /// Return a delivery request for the host. Painting never emits an announcement.
    pub fn notify(&mut self, owner: Scope, kind: Kind, message: &str) -> Announcement {
        if !self.owns(owner) {
            return Announcement::Silent;
        }
        if message.is_empty() {
            self.live = None;
            return Announcement::Silent;
        }
        if self
            .live
            .as_ref()
            .is_some_and(|(k, s)| *k == kind && s == message)
        {
            return Announcement::Silent;
        }
        self.live = Some((kind, message.into()));
        match kind {
            Kind::Status => Announcement::Polite,
            Kind::Validation => Announcement::Assertive,
        }
    }
    /// Compose the content and only the top layer under the same resolved theme.
    pub fn render(
        &self,
        ui: Plasma,
        content: impl FnOnce(Plasma) -> Div,
        layer: impl FnOnce(Plasma, Scope) -> Div,
    ) -> Div {
        let mut stack = div().relative().size_full();
        if self.attached() {
            // Preserve the visual backdrop, but exclude its entire accessibility
            // subtree until the final managed dialog leaves.
            let base = content(ui);
            if self.depth() > 0 {
                stack = stack
                    .child(
                        div()
                            .id("plasma-backdrop")
                            .size_full()
                            .role(gpui::Role::Group)
                            .a11y_synthetic_children(|builder| builder.parent_node().set_hidden())
                            .child(base),
                    )
                    .child(layer(ui, self.current()));
            } else {
                stack = stack.child(base);
            }
        }
        stack
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn live(id: u8) -> FocusTarget<u8> {
        FocusTarget {
            id,
            disabled: false,
        }
    }
    fn entry(key: u64) -> Entry<u8> {
        Entry {
            key,
            opener: 1,
            initial: Some(2),
        }
    }
    #[test]
    fn nested_lifetimes_and_return() {
        let mut r = RootView::new(1);
        let base = r.current();
        let order = [live(1), live(2)];
        assert_eq!(r.enter(base, entry(2), &order, &order), Some(2));
        let outer = r.current();
        assert_eq!(r.enter(outer, entry(2), &order, &order), None);
        assert_eq!(r.enter(outer, entry(3), &order, &order), Some(2));
        let inner = r.current();
        assert_eq!(r.leave(outer, &order), Recovery::Keep);
        assert_eq!(r.unmount(outer, &[live(5)]), Recovery::Focus(5));
        assert_eq!(r.depth(), 0);
        assert_eq!(r.leave(inner, &order), Recovery::Keep);
        assert_eq!(r.enter(base, entry(2), &order, &order), Some(2));
        assert!(!r.owns(outer));
        assert_eq!(r.leave(r.current(), &[]), Recovery::Clear);
        assert!(!RootView::<u8>::new(1).owns(base));
        r.close();
        assert_eq!(r.enter(base, entry(2), &order, &order), None);
        assert!(!r.attached());
    }
    #[test]
    fn disabled_entry_and_invalid_targets() {
        let mut r = RootView::new(1);
        let parent = [live(3), live(1), live(4)];
        let disabled = FocusTarget {
            id: 2,
            disabled: true,
        };
        assert_eq!(r.enter(r.current(), entry(2), &parent, &[disabled]), None);
        assert_eq!(
            r.enter(r.current(), entry(2), &parent, &[disabled, live(5)]),
            Some(5)
        );
        assert_eq!(
            r.leave(r.current(), &[live(3), live(4)]),
            Recovery::Focus(4)
        );
        assert_eq!(r.enter(r.current(), entry(2), &[], &parent), None);
    }
    #[test]
    fn live_region_is_owned_and_rearmed() {
        use Announcement::*;
        let mut r = RootView::new(1);
        let base = r.current();
        assert_eq!(r.notify(base, Kind::Status, "Ready"), Polite);
        assert_eq!(r.notify(base, Kind::Status, "Ready"), Silent);
        r.enter(base, entry(2), &[live(1)], &[live(1)]);
        let owner = r.current();
        assert_eq!(r.notify(owner, Kind::Status, "Ready"), Polite);
        assert_eq!(r.notify(base, Kind::Status, ""), Silent);
        assert_eq!(r.notify(owner, Kind::Status, "Ready"), Silent);
        assert_eq!(r.notify(owner, Kind::Validation, "Ready"), Assertive);
        r.close();
        assert_eq!(r.notify(owner, Kind::Validation, "Other"), Silent);
    }
}
