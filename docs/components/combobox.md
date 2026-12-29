# Combobox

Use Combobox when a list is too long to scan or comes from a search. Open **Slider & Toggle → More → Combobox**, or read the [demo](../../examples/gallery/combobox.blood).

## In a view

```blood
namespace demo

pub enum Msg { Track(plasma.ComboEvent), Load(u64) }

pub fn tracks() -> plasma.Combobox {
    plasma.Combobox.new(plasma.ComboSpec { multiple: true, create: true })
}

pub fn draw(mut v: ui.View<Msg>, box: plasma.Combobox, root: plasma.RootView, p: plasma.Palette) {
    box.render(mut v, root, "tracks", "Find tracks", 280.0, p,
        { move e => .Track(move e) }, { _ => .None })
}

pub fn update(mut box: plasma.Combobox, mut root: plasma.RootView, parent: ui.Id,
    mut cmds: ui.Cmds<Msg>, move e: plasma.ComboEvent) {
    match move box.handle(mut root, parent.child("tracks"), mut cmds, move e) {
        .Search(revision) => {
            // Start the request. Answer with the same revision.
            let _ = box.resolve(revision, [plasma.ComboItem { id: 18, label: "Drums", status: "Live" }])
        }
        .Create(label) => { let _ = box.created(100, move label) }
        .None => ()
    }
}
```

## API and states

`handle` returns work for the application. For `Search`, call `resolve` with the results or `fail` when the request fails. An answer to an older search is ignored. For `Create`, store the item and call `created` with its new ID.

IDs must be unique and above zero. Choices follow the ID, so they survive new searches and a new order. `status` adds a short note beside a name. `selected(id)` reports a choice. With `multiple`, choices appear below the closed field, each with a Remove button.

After each scene step call `settle`, and dismiss with the request it returns. Pass host events to `host`. Call `unmount` before removing the control. The control takes 300 points of height so its results stay beside the field.

The last argument of `render` can supply a button that loads results by hand. Return `.None` when the application answers searches itself.

## Keyboard

| Key | Result |
| --- | --- |
| Typing | Search. Focus stays in the field. |
| Up / Down | Open the results, then move the highlight past disabled ones. |
| Enter | Pick the highlight, create the item or retry a failed search. |
| Backspace in an empty field | Remove the last choice, when several are allowed. |
| Escape | Close the results. When closed, clear the text. |

## Accessibility

Blood 0.0.25 cannot link a field to its highlighted result. Announce `notice()` from the window when it changes. It returns the highlighted result, the progress of the search or the last pick, such as “Results, Drums, not selected, 3 of 4”. See [live announcements](../api.md#live-announcements).

**Use** a [select](select.md) for a few known options. **Avoid** reusing an ID for a different item.

The older `search_select` stays available for one choice from a list already in memory. See [filtering](../filtering.md).

[Tests](../../examples/gallery/combobox_tests.blood) · [Window, speech and cost checks](../picker-checks.md) · [Source](../../plasma/combobox.blood)
