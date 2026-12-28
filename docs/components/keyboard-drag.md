# Keyboard drag

Pick up an item with the keyboard, choose a destination and drop or cancel.

## In a view

```blood
namespace demo

@derive(Copy)
pub struct FileMove {
    drag: plasma.KeyboardDrag = plasma.KeyboardDrag.new()
    folder: u64 = 0
    cancelled: bool = false
    moved: bool = false
}

pub enum Msg { Move(plasma.DragKey) }

pub fn apply(mut file: FileMove, key: plasma.DragKey) {
    let sites = [
        plasma.DropSite { id: 0, disabled: file.folder == 0 },
        plasma.DropSite { id: 1, disabled: file.folder == 1 },
        plasma.DropSite { id: 2, disabled: file.folder == 2 }
    ]
    match file.drag.route(key, 7, file.folder, sites) {
        .Drop(_, id) => { file.folder = id; file.moved = true; file.cancelled = false }
        .Cancel => file.cancelled = true
        _ => ()
    }
}

pub fn draw(mut v: ui.View<Msg>, file: FileMove, p: plasma.Palette) {
    let active = file.drag.destination() is .Some(_)
    let label = if active { "Drop Notes" } else { "Move Notes" }
    plasma.button(mut v, "move-file", label, .Normal, p,
        .Move(if active { .Drop } else { .PickUp }))
    file.drag.bind(mut v, { key => .Move(key) })
}
```

## API and states

`DropSite` has an `id: u64` and `disabled: bool` defaulting to false. Use stable, unique IDs in reading order. `DragKey` has `.PickUp`, `.Previous`, `.Next`, `.First`, `.Last`, `.Drop` and `.Cancel`. `KeyboardDrag.new()` starts a session with no source, revision or destination. `destination()` returns the current `Option<u64>` target. `cancel()` clears the session.

`KeyboardDrag.route` takes the key, source ID, revision and sites and returns a `DragAction`. `.PickUp` while idle chooses the first enabled unique destination, records the source and revision and returns `.Grab(source, false)`. While holding an item, `.Previous`, `.Next`, `.First` and `.Last` move the target to the previous, next, first or last enabled unique destination. `.Drop` clears the session and returns `.Drop(source, destination)`. `.Cancel`, a changed source or revision, or an unavailable current destination clears the session and returns `.Cancel`. Repeated `.Drop`, `.PickUp` while holding and movement while idle return `.None`. Advance the revision when eligibility or membership changes.

`KeyboardDrag.bind` does nothing while idle. Otherwise it sends `.Cancel` on focus loss and binds Up, Down, Home, End and Escape to `.Previous`, `.Next`, `.First`, `.Last` and `.Cancel`. Call it immediately after the source button. The source button's ordinary activation sends `.PickUp` while idle and `.Drop` while holding for keyboard, pointer and accessibility clients.

## Keyboard

| Key | Result |
| --- | --- |
| Enter / Space | Pick up from the focused source, or drop on the current destination. |
| Up / Down | Choose the previous or next enabled destination. |
| Home / End | Choose the first or last enabled destination. |
| Escape | Cancel and keep the source in place. |
| Tab | Move focus normally and cancel the pickup. |

## Accessibility

The source keeps focus while choosing a destination. Announce `destination()` as it changes and commit only on `.Drop`. A cancelled or repeated drop does not move the item. Disabled and duplicate destination IDs are skipped. If no valid destinations exist, disable the source button and explain why. Keep one session per active source and cancel it on teardown, loss of the source or a switch to pointer dragging.

**Use** unique destination IDs in reading order. **Avoid** reusing a stale revision after the available destinations change.

[Keyboard drag source](../../plasma/keyboard_drag.blood) · [Gallery example](../../examples/gallery/keyboard_drag.blood) · [Tests](../../examples/gallery/keyboard_drag_tests.blood)
