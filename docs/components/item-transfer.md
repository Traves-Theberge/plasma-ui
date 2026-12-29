# Moving items between lists

`ItemTransfer` moves items between lists by pointer or keyboard. Open **Slider & Toggle → More → Drag & Drop**, or read the [demo](../../examples/gallery/transfer.blood).

## In a view

```blood
namespace demo

@derive(Copy)
pub enum Clip { Track(u64), Note(u64) }

pub enum Msg { Move(plasma.TransferEvent) }

// Decides what each other list does with an item.
pub fn rule(c: Clip, list: u64) -> plasma.TransferRule {
    if list == 2 && c is .Note(_) { .Refuse } else { .Either }
}

pub fn shelf(mut v: ui.View<Msg>, t: plasma.ItemTransfer<Clip>, p: plasma.Palette) {
    let groups = t.open_list(mut v, 1, "Shelf", 1, 200.0, 34.0, p)
    t.row(mut v, 18, plasma.TransferSpot { list: 1, index: 0 }, "Drums", "Track", 34.0, false, p, |e| .Move(e))
    t.close_list(mut v, move groups, 1, 34.0, p)
}

pub fn update(mut t: plasma.ItemTransfer<Clip>, e: plasma.TransferEvent) {
    let lists = [plasma.TransferList { id: 1, name: "Shelf", items: 1 },
        plasma.TransferList { id: 2, name: "Set", items: 0 }]
    if t.handle(e, .Some(.Track(18)), "Drums", lists, 0, rule) is .Some(drop) {
        // Remove from drop.from unless drop.copy, then insert at drop.to.
        let _ = drop
    }
}
```

Create the state with `plasma.item_transfer<Clip>()`. The payload is your own `Copy` type, so a list can match on it to accept or refuse.

## API and states

- After layout, call `track` with the scene, the scope that holds the lists, their IDs and the row height.
- Draw `ghost` last, in a Stack that the scope fills.
- `handle` returns a drop once. Your application changes the lists. Pass `.None` as the payload when the item has gone.
- Change `revision` when the lists change for another reason. That cancels a move in progress.
- After a drop, focus `transfer_item(parent, list, key)`. Give a copy its own key.
- Announce `notice`. It names the item, the list and the position, such as “Move Drums to Set, position 2 of 2”.

A list that refuses the item turns red under the pointer. An item can always move within its own list.

## Keyboard

| Key | Result |
| --- | --- |
| Enter, Space | Pick up, then drop. |
| Up, Down, Home, End | Choose a position. |
| Left, Right | Choose the previous or next list that accepts the item. Mirrored in right-to-left layouts. |
| Ctrl+Enter | Drop a copy, where the list allows it. |
| Escape | Cancel. Leaving the item also cancels. |

With the pointer, hold Ctrl or Shift to copy.

## Limits

Rows share one height. One item moves at a time. For groups and free layouts use the [drag session](../gestures.md).

Files from other applications cannot be dropped on a Blood 0.0.25 window. Its Wayland host ignores the drop, its X11 host has no drop protocol and the `HostCap.FileDrop` flag is reserved but inactive.

[Tests](../../examples/gallery/transfer_tests.blood) · [Window, speech and cost checks](../desktop-checks.md)
