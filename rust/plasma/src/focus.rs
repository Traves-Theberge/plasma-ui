//! In-place focus recovery for one active region, following Blood's
//! FocusScopes.repair. Keep stable IDs and list controls in their rendered order.
//! Omit removed controls, but retain disabled controls in the snapshot.

use gpui::{App, FocusHandle, Window};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FocusTarget<T> {
    pub id: T,
    pub disabled: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Recovery<T> {
    /// Leave live, absent or unrelated focus alone.
    Keep,
    Focus(T),
    /// The formerly focused region no longer has an enabled target.
    Clear,
}

/// Compare two snapshots of the same active region. Each ID must occur at most
/// once per snapshot. Replacing a control requires a new ID, even in the same slot.
pub fn recovery<T: Copy + Eq>(
    focused: Option<T>,
    before: &[FocusTarget<T>],
    after: &[FocusTarget<T>],
) -> Recovery<T> {
    let Some(id) = focused else {
        return Recovery::Keep;
    };
    let Some(old) = before.iter().position(|t| t.id == id && !t.disabled) else {
        return Recovery::Keep;
    };
    match landing(id, old, after) {
        Some(target) if target == id => Recovery::Keep,
        Some(target) => Recovery::Focus(target),
        None => Recovery::Clear,
    }
}

pub(crate) fn landing<T: Copy + Eq>(id: T, slot: usize, after: &[FocusTarget<T>]) -> Option<T> {
    let start = after
        .iter()
        .position(|t| t.id == id)
        .unwrap_or(slot.min(after.len()));
    let (previous, next) = after.split_at(start);
    next.iter()
        .chain(previous.iter().rev())
        .find(|t| !t.disabled)
        .map(|t| t.id)
}

/// Call synchronously in the mutation handler for the active region, before
/// notifying the view. Use the same per-window handles for track_focus and
/// both snapshots. Members outside this region never become fallback targets.
/// Returns true only when an explicit focus or blur was necessary.
pub fn repair_focus(
    before: &[FocusTarget<&FocusHandle>],
    after: &[FocusTarget<&FocusHandle>],
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let focused = before
        .iter()
        .find(|t| t.id.is_focused(window))
        .map(|t| t.id);
    match recovery(focused, before, after) {
        Recovery::Keep => return false,
        Recovery::Focus(handle) => handle.focus(window, cx),
        Recovery::Clear => window.blur(cx),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use Recovery::*;

    const fn live(id: char) -> FocusTarget<char> {
        FocusTarget {
            id,
            disabled: false,
        }
    }
    const fn off(id: char) -> FocusTarget<char> {
        FocusTarget { id, disabled: true }
    }
    const BEFORE: [FocusTarget<char>; 3] = [live('a'), live('b'), live('c')];

    #[test]
    fn ignores_absent_unrelated_and_previously_disabled_focus() {
        assert_eq!(recovery(None, &BEFORE, &[]), Keep);
        assert_eq!(recovery(Some('x'), &BEFORE, &[]), Keep);
        assert_eq!(recovery(Some('b'), &[off('b')], &BEFORE), Keep);
    }
    #[test]
    fn preserves_identity_on_reorder() {
        assert_eq!(recovery(Some('b'), &BEFORE, &[live('b'), live('a')]), Keep);
    }
    #[test]
    fn disabled_uses_new_slot_and_skips_disabled_neighbors() {
        let next = [live('a'), live('x'), off('b'), off('c'), live('d')];
        assert_eq!(recovery(Some('b'), &BEFORE, &next), Focus('d'));
        assert_eq!(recovery(Some('b'), &BEFORE, &next[..4]), Focus('x'));
    }
    #[test]
    fn replacement_and_removal_start_at_the_old_slot() {
        assert_eq!(
            recovery(Some('b'), &BEFORE, &[live('a'), live('r'), live('c')]),
            Focus('r')
        );
        assert_eq!(
            recovery(Some('b'), &BEFORE, &[live('a'), off('r'), live('c')]),
            Focus('c')
        );
        assert_eq!(
            recovery(Some('c'), &BEFORE, &[live('a'), off('b')]),
            Focus('a')
        );
        assert_eq!(recovery(Some('c'), &BEFORE, &[live('a')]), Focus('a'));
    }
    #[test]
    fn empty_or_all_disabled_clears_only_the_former_target() {
        assert_eq!(recovery(Some('b'), &BEFORE, &[]), Clear);
        assert_eq!(recovery(Some('b'), &BEFORE, &[off('b')]), Clear);
    }
}
