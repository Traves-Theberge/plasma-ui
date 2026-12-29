# Dock

Dock arranges up to four panels in tabs and splits that people can rearrange. Open **Slider & Toggle → More → Dock**, or read the [demo](../../examples/gallery/dock.blood).

## In a view

```blood
namespace demo

pub enum Msg { Dock(plasma.DockEvent) }

pub fn layout() -> plasma.DockLayout {
    let d = plasma.DockLayout.new([
        plasma.DockPanel { id: 1, title: "Mix" },
        plasma.DockPanel { id: 2, title: "Mic", locked: true },
        plasma.DockPanel { id: 3, title: "Cues" }
    ])
    let _ = d.place(3, 1, .Trailing)
    move d
}

pub fn draw(mut v: ui.View<Msg>, d: plasma.DockLayout, edit: plasma.DockEdit, p: plasma.Palette) {
    let frame = d.frame(560.0, 326.0)
    let root = frame.open(mut v, "dock", d, edit, p, |e| .Dock(e))
    for i in 1u64..8u64 {
        if move frame.body(mut v, d, i, p) is .Some(groups) {
            let (slot, body, _) = move groups
            plasma.typography(mut v, "value", if d.selected(i) == 1 { "Main mix" } else { "Other" }, .Body, p)
            v.end(move body)
            v.end(move slot)
        }
    }
    v.end(move root)
}

pub fn update(mut d: plasma.DockLayout, mut edit: plasma.DockEdit, parent: ui.Id,
    mut cmds: ui.Cmds<Msg>, e: plasma.DockEvent) {
    edit.handle(mut d, e, parent.child("dock"), mut cmds)
}
```

## API and states

Panels need short unique titles and IDs above zero. A `locked` panel cannot move or close. A `required` panel can move but not close. `DockEvent.Reopen(id)` brings back a closed panel.

`save()` returns the arrangement as text. `restore(text)` checks it and returns the original layout when it is damaged. Panels that no longer exist are left out. Your application stores the text.

Announce `edit.detail`, for example “Mix, tab 2”. Call `edit.cancel()` when the dock leaves the page.

## Keyboard

Choose a tab with Enter or Space. **Move** picks up the selected panel. The arrow keys then step through every tab position and edge, with a preview. Enter drops and Escape cancels. Dividers move with the arrow keys.

## Limits

Each pane needs 224 × 144 points. When they do not all fit, Dock shows one group and a **Show** button for the next. There are no floating windows.

[Tests](../../examples/gallery/dock_tests.blood) · [Window, speech and cost checks](../desktop-checks.md)
