//! Pure, typed message composition for single-child slots.
//!
//! This is a no-GPUI port of `plasma/slot.blood`. A host draws a child, builds
//! a [`SlotView`] snapshot around the result, and asks a [`Slot`] whether a
//! fallback click, an explicit click composition or a focus-owned key message
//! may be attached. The host applies the returned message to its control.
//!
//! A rejected slot never targets a neighbor: `Empty`, `Multiple`, disabled and
//! stale slots reject every composition.

use std::marker::PhantomData;

/// Number of top-level nodes drawn by the child callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotState {
    /// The child drew nothing.
    Empty,
    /// The child drew several siblings or left a container open.
    Multiple,
    /// The child drew exactly one closed subtree.
    Attached,
}

/// Stable identity of a rendered node or scope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SlotId(u64);

impl SlotId {
    /// Absent identity, matching `ui.Id.none()` in Blood.
    pub const NONE: Self = Self(0);

    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Modifier state used by slot key handling.
///
/// Blood's slot only inspects Ctrl, Cmd and Opt for Tab fallback and compares
/// the whole modifier set for Enter/Space and key conflicts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub ctrl: bool,
    pub cmd: bool,
    pub opt: bool,
    pub shift: bool,
}

impl Modifiers {
    pub const NONE: Self = Self {
        ctrl: false,
        cmd: false,
        opt: false,
        shift: false,
    };

    pub const fn new(ctrl: bool, cmd: bool, opt: bool) -> Self {
        Self {
            ctrl,
            cmd,
            opt,
            shift: false,
        }
    }

    pub const fn is_empty(self) -> bool {
        !self.ctrl && !self.cmd && !self.opt && !self.shift
    }
}

/// Host key identity, independent of GPUI types.
///
/// The host is responsible for keeping one canonical representation per key
/// so key-binding conflict checks compare equal keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Tab,
    Enter,
    Space,
    /// Function key, for example `F1` as `Function(1)`.
    Function(u8),
    /// A host-registered hotkey.
    Hotkey(u32),
    /// A printable character.
    Char(char),
    /// Any other named key, such as `"delete"` or `"escape"`.
    Named(&'static str),
}

impl Key {
    /// Blood allows function keys and hotkeys to reach a slot around a field.
    pub const fn is_function_or_hotkey(self) -> bool {
        matches!(self, Self::Function(_) | Self::Hotkey(_))
    }
}

/// Key plus modifiers passed to [`Slot::on_key`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyStroke {
    pub key: Key,
    pub mods: Modifiers,
}

impl KeyStroke {
    pub const fn new(key: Key, mods: Modifiers) -> Self {
        Self { key, mods }
    }
}

/// Existing key binding in the scene snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyBinding {
    pub owner: SlotId,
    pub key: Key,
    pub mods: Modifiers,
}

/// One node in the declaration list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotNode<M> {
    pub id: SlotId,
    /// Exclusive end of this node's subtree in the declaration list.
    pub end: usize,
    /// Message already attached to this node, if any.
    pub message: Option<M>,
}

/// Snapshot of the scene facts needed to validate a slot and its bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotView<M> {
    window: u64,
    scope: SlotId,
    depth: usize,
    nodes: Vec<SlotNode<M>>,
    keys: Vec<KeyBinding>,
}

impl<M> SlotView<M> {
    pub fn new(
        window: u64,
        scope: SlotId,
        depth: usize,
        nodes: Vec<SlotNode<M>>,
        keys: Vec<KeyBinding>,
    ) -> Self {
        Self {
            window,
            scope,
            depth,
            nodes,
            keys,
        }
    }

    pub fn window(&self) -> u64 {
        self.window
    }

    pub fn scope(&self) -> SlotId {
        self.scope
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn nodes(&self) -> &[SlotNode<M>] {
        &self.nodes
    }

    pub fn keys(&self) -> &[KeyBinding] {
        &self.keys
    }

    pub fn node(&self, index: usize) -> Option<&SlotNode<M>> {
        self.nodes.get(index)
    }

    pub fn key(&self, index: usize) -> Option<&KeyBinding> {
        self.keys.get(index)
    }
}

/// Metadata captured when a single child subtree was accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotTarget {
    pub id: SlotId,
    /// Disabled state from the child marks or the slot argument.
    pub disabled: bool,
    pub window: u64,
    pub scope: SlotId,
    /// Index of the first node drawn by the child.
    pub index: usize,
    pub depth: usize,
    /// Whether the child node carries a field label.
    pub field: bool,
    /// First key binding declared after drawing the child.
    pub first_key: usize,
}

/// Semantic mark summary for the first node drawn by the child.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotMarks {
    /// A `DISABLED` mark is already present on the child node.
    pub disabled: bool,
    /// The child node has a field label.
    pub field_label: bool,
    /// The child node already describes a non-empty value.
    pub described: bool,
}

/// Facts reported after drawing the child callback, mirroring the checks in
/// `slot()` in `plasma/slot.blood`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotDraw<'a> {
    /// Index of the first node added by the child.
    pub first: usize,
    /// Exclusive subtree end of the first added node, if any.
    pub first_end: Option<usize>,
    /// Open container depth before the child callback.
    pub depth_before: usize,
    /// Open container depth after the child callback.
    pub depth_after: usize,
    /// Total node count after the child callback.
    pub node_count: usize,
    pub marks: SlotMarks,
    /// Value passed to `slot()` for a missing accessibility description.
    pub value: &'a str,
}

/// Accessibility description the attach step asks the host to apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotDescription<'a> {
    /// Set the `DISABLED` description flag.
    pub disabled: bool,
    /// Value to describe; empty means "preserve the existing description".
    pub value: &'a str,
}

/// Resolved slot reference. Typed by the message type so click and key
/// composition stay checked by Rust.
pub struct Slot<M> {
    state: SlotState,
    id: SlotId,
    disabled: bool,
    window: u64,
    scope: SlotId,
    index: usize,
    depth: usize,
    field: bool,
    first_key: usize,
    message: PhantomData<fn() -> M>,
}

impl<M> Clone for Slot<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Slot<M> {}

impl<M> Slot<M> {
    /// A slot whose child drew nothing. Defaults match Blood's `SlotRef`.
    pub fn empty() -> Self {
        Self::with_state(SlotState::Empty)
    }

    /// A slot whose child drew several siblings or an unbalanced subtree.
    pub fn multiple() -> Self {
        Self::with_state(SlotState::Multiple)
    }

    fn with_state(state: SlotState) -> Self {
        Self {
            state,
            id: SlotId::NONE,
            disabled: false,
            window: 0,
            scope: SlotId::NONE,
            index: 0,
            depth: 0,
            field: false,
            first_key: 0,
            message: PhantomData,
        }
    }

    /// A slot already validated against one closed child subtree.
    pub fn attached(target: SlotTarget) -> Self {
        Self {
            state: SlotState::Attached,
            id: target.id,
            disabled: target.disabled,
            window: target.window,
            scope: target.scope,
            index: target.index,
            depth: target.depth,
            field: target.field,
            first_key: target.first_key,
            message: PhantomData,
        }
    }

    /// Resolve a completed child draw into a slot and an optional accessibility
    /// description update, following `slot()` in `plasma/slot.blood`.
    ///
    /// The host reports the child's subtree shape and marks from its own scene.
    pub fn attach(
        id: SlotId,
        window: u64,
        scope: SlotId,
        disabled: bool,
        first_key: usize,
        draw: SlotDraw<'_>,
    ) -> (Self, Option<SlotDescription<'_>>) {
        let state = if draw.first >= draw.node_count {
            SlotState::Empty
        } else if draw.depth_before != draw.depth_after || draw.first_end != Some(draw.node_count) {
            SlotState::Multiple
        } else {
            SlotState::Attached
        };
        if state != SlotState::Attached {
            return (Self::with_state(state), None);
        }

        let locked = draw.marks.disabled;
        let field = draw.marks.field_label;
        let preserve = field || draw.marks.described;
        let lock = disabled && !locked;
        let description = if lock || (!preserve && !draw.value.is_empty()) {
            Some(SlotDescription {
                disabled: lock,
                value: if preserve { "" } else { draw.value },
            })
        } else {
            None
        };
        let slot = Self::attached(SlotTarget {
            id,
            disabled: locked || disabled,
            window,
            scope,
            index: draw.first,
            depth: draw.depth_before,
            field,
            first_key,
        });
        (slot, description)
    }

    pub fn state(&self) -> SlotState {
        self.state
    }

    pub fn id(&self) -> SlotId {
        self.id
    }

    pub fn disabled(&self) -> bool {
        self.disabled
    }

    pub fn window(&self) -> u64 {
        self.window
    }

    pub fn scope(&self) -> SlotId {
        self.scope
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn field(&self) -> bool {
        self.field
    }

    pub fn first_key(&self) -> usize {
        self.first_key
    }

    /// Whether this slot still targets the same single closed node in `view`.
    pub fn is_ready(&self, view: &SlotView<M>) -> bool {
        if self.state != SlotState::Attached || self.disabled {
            return false;
        }
        if self.window != view.window
            || self.depth != view.depth
            || self.scope != view.scope
            || self.index >= view.nodes.len()
        {
            return false;
        }
        let node = &view.nodes[self.index];
        node.id == self.id && node.end == view.nodes.len()
    }

    /// Fallback press for a passive child. Returns the message the host should
    /// attach, or `None` when the child already owns a message or the slot is
    /// not ready. A child's own handler always wins.
    pub fn on_click(&self, view: &SlotView<M>, message: M) -> Option<M> {
        if !self.is_ready(view) || view.nodes[self.index].message.is_some() {
            return None;
        }
        Some(message)
    }

    /// Compose an existing child press into one message. Returns `None` unless
    /// the slot is ready and the child already has a message.
    pub fn map_click(&self, view: &SlotView<M>, compose: impl FnOnce(&M) -> M) -> Option<M> {
        if !self.is_ready(view) {
            return None;
        }
        let existing = view.nodes[self.index].message.as_ref()?;
        Some(compose(existing))
    }

    /// Focus-owned key fallback. Returns the message the host should attach, or
    /// `None` for disabled/stale slots, Tab without modifiers, field typing,
    /// an activation key already owned by a child click message, or a duplicate
    /// binding declared after the child.
    pub fn on_key(&self, view: &SlotView<M>, input: KeyStroke, message: M) -> Option<M> {
        if !self.is_ready(view) {
            return None;
        }
        // Focus-owned keys run before normal editing and activation.
        // Traversal stays with the child unless a modifier makes it explicit.
        if input.key == Key::Tab && !input.mods.ctrl && !input.mods.cmd && !input.mods.opt {
            return None;
        }
        if self.field && !input.key.is_function_or_hotkey() {
            return None;
        }
        if matches!(input.key, Key::Enter | Key::Space)
            && input.mods.is_empty()
            && view.nodes[self.index].message.is_some()
        {
            return None;
        }
        let start = self.first_key.min(view.keys.len());
        for bind in &view.keys[start..] {
            if bind.owner == self.id && bind.key == input.key && bind.mods == input.mods {
                return None;
            }
        }
        Some(message)
    }
}

/// GPUI owns a single typed child at construction. Resolve one handler before
/// installing it on that child, preserving its native focus, role and ID.
pub fn compose_press<M>(
    enabled: bool,
    child: Option<M>,
    fallback: M,
    map: impl FnOnce(M) -> M,
) -> Option<M> {
    if !enabled {
        return None;
    }
    Some(child.map_or(fallback, map))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Msg {
        Child(u32),
        Fallback,
        Composed(u32),
        Key,
    }

    const WINDOW: u64 = 7;
    const SCOPE: SlotId = SlotId::new(99);
    const EARLIER: SlotId = SlotId::new(4);
    const NODE: SlotId = SlotId::new(5);

    fn target() -> SlotTarget {
        SlotTarget {
            id: NODE,
            disabled: false,
            window: WINDOW,
            scope: SCOPE,
            index: 1,
            depth: 2,
            field: false,
            first_key: 1,
        }
    }

    fn nodes(message: Option<Msg>) -> Vec<SlotNode<Msg>> {
        vec![
            SlotNode {
                id: EARLIER,
                end: 1,
                message: None,
            },
            SlotNode {
                id: NODE,
                end: 2,
                message,
            },
        ]
    }

    fn keys() -> Vec<KeyBinding> {
        vec![KeyBinding {
            owner: EARLIER,
            key: Key::Char('x'),
            mods: Modifiers::NONE,
        }]
    }

    fn view(message: Option<Msg>) -> SlotView<Msg> {
        SlotView::new(WINDOW, SCOPE, 2, nodes(message), keys())
    }

    fn compose_child(existing: &Msg) -> Msg {
        match existing {
            Msg::Child(n) => Msg::Composed(*n),
            _ => Msg::Composed(0),
        }
    }

    fn draw<'a>(
        first: usize,
        first_end: Option<usize>,
        depth_before: usize,
        depth_after: usize,
        node_count: usize,
        marks: SlotMarks,
        value: &'a str,
    ) -> SlotDraw<'a> {
        SlotDraw {
            first,
            first_end,
            depth_before,
            depth_after,
            node_count,
            marks,
            value,
        }
    }

    #[test]
    fn shift_tab_stays_native_and_shift_enter_is_distinct() {
        let slot = Slot::attached(target());
        let mods = Modifiers {
            shift: true,
            ..Modifiers::NONE
        };
        let child = view(Some(Msg::Child(1)));
        assert_eq!(
            slot.on_key(&child, KeyStroke::new(Key::Tab, mods), Msg::Key),
            None
        );
        assert_eq!(
            slot.on_key(&child, KeyStroke::new(Key::Enter, mods), Msg::Key),
            Some(Msg::Key)
        );
        assert_eq!(compose_press(false, Some(1), 3, |_| panic!()), None);
        assert_eq!(compose_press(true, Some(1), 3, |v| v + 1), Some(2));
        assert_eq!(compose_press(true, None, 3, |_| panic!()), Some(3));
    }

    #[test]
    fn passive_child_gets_the_fallback_click() {
        let slot = Slot::<Msg>::attached(target());
        let passive = view(None);
        assert_eq!(slot.state(), SlotState::Attached);
        assert_eq!(slot.id(), NODE);
        assert!(slot.is_ready(&passive));
        assert_eq!(slot.on_click(&passive, Msg::Fallback), Some(Msg::Fallback));
    }

    #[test]
    fn child_click_wins_and_composition_is_explicit() {
        let slot = Slot::<Msg>::attached(target());
        let active = view(Some(Msg::Child(21)));
        assert_eq!(slot.on_click(&active, Msg::Fallback), None);
        assert_eq!(
            slot.map_click(&active, compose_child),
            Some(Msg::Composed(21))
        );

        let passive = view(None);
        assert_eq!(slot.map_click(&passive, compose_child), None);
    }

    #[test]
    fn disabled_empty_multiple_and_stale_slots_reject_composition() {
        let passive = view(None);
        let disabled = Slot::<Msg>::attached(SlotTarget {
            disabled: true,
            ..target()
        });
        let empty = Slot::<Msg>::empty();
        let multiple = Slot::<Msg>::multiple();
        let key = KeyStroke::new(Key::Function(1), Modifiers::NONE);

        for slot in [disabled, empty, multiple] {
            assert!(!slot.is_ready(&passive));
            assert_eq!(slot.on_click(&passive, Msg::Fallback), None);
            assert_eq!(slot.map_click(&passive, compose_child), None);
            assert_eq!(slot.on_key(&passive, key, Msg::Key), None);
        }
        assert_eq!(empty.state(), SlotState::Empty);
        assert_eq!(multiple.state(), SlotState::Multiple);
        assert_eq!(empty.id(), SlotId::NONE);
        assert_eq!(disabled.disabled(), true);

        let slot = Slot::<Msg>::attached(target());
        let stale_cases = [
            SlotView::new(8, SCOPE, 2, nodes(None), keys()),
            SlotView::new(WINDOW, SlotId::new(100), 2, nodes(None), keys()),
            SlotView::new(WINDOW, SCOPE, 3, nodes(None), keys()),
            SlotView::new(
                WINDOW,
                SCOPE,
                2,
                vec![
                    SlotNode {
                        id: EARLIER,
                        end: 1,
                        message: None,
                    },
                    SlotNode {
                        id: SlotId::new(6),
                        end: 2,
                        message: None,
                    },
                ],
                keys(),
            ),
            SlotView::new(
                WINDOW,
                SCOPE,
                2,
                vec![
                    SlotNode {
                        id: EARLIER,
                        end: 1,
                        message: None,
                    },
                    SlotNode {
                        id: NODE,
                        end: 2,
                        message: None,
                    },
                    SlotNode {
                        id: SlotId::new(6),
                        end: 3,
                        message: None,
                    },
                ],
                keys(),
            ),
        ];
        for stale in stale_cases {
            assert!(!slot.is_ready(&stale));
            assert_eq!(slot.on_click(&stale, Msg::Fallback), None);
            assert_eq!(slot.on_key(&stale, key, Msg::Key), None);
        }
    }

    #[test]
    fn key_conflicts_preserve_innermost_binding_and_child_activation() {
        let slot = Slot::<Msg>::attached(target());
        let passive = view(None);
        let active = view(Some(Msg::Child(1)));
        let plain = |key| KeyStroke::new(key, Modifiers::NONE);

        // Plain Tab and field editing belong to the child.
        assert_eq!(slot.on_key(&passive, plain(Key::Tab), Msg::Key), None);
        assert_eq!(
            slot.on_key(
                &passive,
                KeyStroke::new(Key::Tab, Modifiers::new(true, false, false)),
                Msg::Key
            ),
            Some(Msg::Key)
        );

        // Enter and Space activate an existing child click message unless modified.
        assert_eq!(slot.on_key(&active, plain(Key::Enter), Msg::Key), None);
        assert_eq!(slot.on_key(&active, plain(Key::Space), Msg::Key), None);
        assert_eq!(
            slot.on_key(&active, plain(Key::Function(2)), Msg::Key),
            Some(Msg::Key)
        );
        assert_eq!(
            slot.on_key(
                &active,
                KeyStroke::new(Key::Enter, Modifiers::new(true, false, false)),
                Msg::Key
            ),
            Some(Msg::Key)
        );
        assert_eq!(
            slot.on_key(&passive, plain(Key::Enter), Msg::Key),
            Some(Msg::Key)
        );

        // A field only forwards function keys and hotkeys to the slot.
        let field = Slot::<Msg>::attached(SlotTarget {
            field: true,
            ..target()
        });
        assert_eq!(
            field.on_key(&passive, plain(Key::Char('a')), Msg::Key),
            None
        );
        assert_eq!(
            field.on_key(&passive, plain(Key::Named("escape")), Msg::Key),
            None
        );
        assert_eq!(
            field.on_key(&passive, plain(Key::Function(1)), Msg::Key),
            Some(Msg::Key)
        );
        assert_eq!(
            field.on_key(&passive, plain(Key::Hotkey(1)), Msg::Key),
            Some(Msg::Key)
        );

        // An earlier binding before first_key is not scanned; a duplicate
        // owner/key/mods after the child blocks the fallback.
        let earlier_owner = SlotView::new(
            WINDOW,
            SCOPE,
            2,
            nodes(None),
            vec![KeyBinding {
                owner: NODE,
                key: Key::Char('k'),
                mods: Modifiers::NONE,
            }],
        );
        assert_eq!(
            slot.on_key(&earlier_owner, plain(Key::Char('k')), Msg::Key),
            Some(Msg::Key)
        );

        let duplicate = SlotView::new(
            WINDOW,
            SCOPE,
            2,
            nodes(Some(Msg::Child(1))),
            vec![
                KeyBinding {
                    owner: EARLIER,
                    key: Key::Char('x'),
                    mods: Modifiers::NONE,
                },
                KeyBinding {
                    owner: NODE,
                    key: Key::Char('k'),
                    mods: Modifiers::NONE,
                },
            ],
        );
        assert_eq!(duplicate.node_count(), 2);
        assert_eq!(
            slot.on_key(&duplicate, plain(Key::Char('k')), Msg::Key),
            None
        );
        assert_eq!(
            slot.on_key(
                &duplicate,
                KeyStroke::new(Key::Char('k'), Modifiers::new(true, false, false)),
                Msg::Key
            ),
            Some(Msg::Key)
        );

        let other_owner = SlotView::new(
            WINDOW,
            SCOPE,
            2,
            nodes(None),
            vec![
                KeyBinding {
                    owner: EARLIER,
                    key: Key::Char('x'),
                    mods: Modifiers::NONE,
                },
                KeyBinding {
                    owner: EARLIER,
                    key: Key::Char('k'),
                    mods: Modifiers::NONE,
                },
            ],
        );
        assert_eq!(
            slot.on_key(&other_owner, plain(Key::Char('k')), Msg::Key),
            Some(Msg::Key)
        );
        // Earlier bindings before first_key are ignored even for the same owner.
        let earlier_owner_ignored = SlotView::new(
            WINDOW,
            SCOPE,
            2,
            nodes(None),
            vec![KeyBinding {
                owner: NODE,
                key: Key::Char('z'),
                mods: Modifiers::NONE,
            }],
        );
        assert_eq!(
            slot.on_key(&earlier_owner_ignored, plain(Key::Char('z')), Msg::Key),
            Some(Msg::Key)
        );
    }

    #[test]
    fn attach_classifies_children_and_merges_marks() {
        let (empty, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            false,
            0,
            draw(2, None, 0, 0, 2, SlotMarks::default(), "Name"),
        );
        assert_eq!(empty.state(), SlotState::Empty);
        assert_eq!(empty.id(), SlotId::NONE);
        assert!(description.is_none());

        let (siblings, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            false,
            0,
            draw(1, Some(2), 0, 0, 3, SlotMarks::default(), "Name"),
        );
        assert_eq!(siblings.state(), SlotState::Multiple);
        assert!(description.is_none());

        let (unbalanced, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            false,
            0,
            draw(1, Some(3), 0, 1, 3, SlotMarks::default(), "Name"),
        );
        assert_eq!(unbalanced.state(), SlotState::Multiple);
        assert!(description.is_none());

        let (attached, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            false,
            4,
            draw(1, Some(3), 2, 2, 3, SlotMarks::default(), "Name"),
        );
        assert_eq!(attached.state(), SlotState::Attached);
        assert_eq!(attached.id(), NODE);
        assert_eq!(attached.window(), WINDOW);
        assert_eq!(attached.scope(), SCOPE);
        assert_eq!(attached.index(), 1);
        assert_eq!(attached.depth(), 2);
        assert_eq!(attached.first_key(), 4);
        assert!(!attached.disabled());
        assert!(!attached.field());
        assert_eq!(
            description,
            Some(SlotDescription {
                disabled: false,
                value: "Name"
            })
        );

        // Disabled adds the flag when the child has not marked itself disabled.
        let (disabled, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            true,
            0,
            draw(1, Some(3), 2, 2, 3, SlotMarks::default(), "Name"),
        );
        assert!(disabled.disabled());
        assert_eq!(
            description,
            Some(SlotDescription {
                disabled: true,
                value: "Name"
            })
        );

        // An already disabled child keeps its lock; no DISABLED flag is needed.
        let locked = SlotMarks {
            disabled: true,
            ..SlotMarks::default()
        };
        let (child_disabled, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            true,
            0,
            draw(1, Some(3), 2, 2, 3, locked, "Name"),
        );
        assert!(child_disabled.disabled());
        assert_eq!(
            description,
            Some(SlotDescription {
                disabled: false,
                value: "Name"
            })
        );

        // A field label preserves the child's value while still adding DISABLED.
        let field = SlotMarks {
            field_label: true,
            ..SlotMarks::default()
        };
        let (field_slot, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            true,
            0,
            draw(1, Some(3), 2, 2, 3, field, "Name"),
        );
        assert!(field_slot.field());
        assert!(field_slot.disabled());
        assert_eq!(
            description,
            Some(SlotDescription {
                disabled: true,
                value: ""
            })
        );

        // An empty value and no lock needs no description update.
        let (_, description) = Slot::<Msg>::attach(
            NODE,
            WINDOW,
            SCOPE,
            false,
            0,
            draw(1, Some(3), 2, 2, 3, SlotMarks::default(), ""),
        );
        assert!(description.is_none());
    }
}

/// Captured field shortcut target. A replacement entity, a new root lifetime
/// or a disabled field invalidates the old binding. The editor keeps typing,
/// Tab and activation. Dispatch only from the focused editor's event path.
#[derive(Clone, Copy)]
pub struct FieldSlot {
    entity: gpui::EntityId,
    owner: crate::root::Scope,
}
impl FieldSlot {
    pub fn capture<T: 'static>(field: &gpui::Entity<T>, owner: crate::root::Scope) -> Self {
        Self {
            entity: field.entity_id(),
            owner,
        }
    }
    pub fn resolve<T: 'static, I: Copy + Eq>(
        self,
        current: &gpui::Entity<T>,
        root: &crate::root::RootView<I>,
        enabled: bool,
        input: Key,
    ) -> bool {
        enabled
            && root.owns(self.owner)
            && current.entity_id() == self.entity
            && input.is_function_or_hotkey()
    }
}
