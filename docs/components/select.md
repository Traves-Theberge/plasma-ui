# Select

Use Select for one choice from a short list. It opens an anchored panel with group headings, disabled options and typing to find a name. Open **Slider & Toggle → More → Select**, or read the [demo](../../examples/gallery/select_menu.blood).

## In a view

```blood
namespace demo

pub enum Msg { Output(plasma.SelectMenuEvent) }

pub fn outputs() -> plasma.SelectMenuState {
    plasma.SelectMenuState.new([
        plasma.SelectMenuItem { key: 1, label: "Speakers", group: "Desk" },
        plasma.SelectMenuItem { key: 2, label: "Monitor", group: "Desk", disabled: true },
        plasma.SelectMenuItem { key: 3, label: "Headset", group: "Studio" }
    ], 1)
}

pub fn menu(host: ui.Id, parent: ui.Id) -> plasma.SelectMenu {
    plasma.SelectMenu.new(host, parent, "output", "Music audio")
}

pub fn field(mut v: ui.View<Msg>, host: ui.Id, state: plasma.SelectMenuState,
    root: plasma.RootView, p: plasma.Palette) {
    menu(host, v.scope_id()).trigger(mut v, state, root, p, { e => .Output(e) })
}

pub fn panel(mut v: ui.View<Msg>, parent: ui.Id, state: plasma.SelectMenuState,
    root: plasma.RootView, p: plasma.Palette) {
    let _ = menu(v.scope_id(), parent).render(mut v, state, root, p, { e => .Output(e) })
}

pub fn update(host: ui.Id, parent: ui.Id, mut state: plasma.SelectMenuState,
    mut root: plasma.RootView, mut cmds: ui.Cmds<Msg>, e: plasma.SelectMenuEvent) {
    let m = menu(host, parent)
    if m.handle(mut state, mut root, mut cmds, e, [plasma.FocusTarget { id: m.id() }]) is .Some(key) {
        // Save the chosen key here.
        let _ = key
    }
}
```

`field` goes in the page. Draw `panel` last in the window's outer stack, whose ID is `host`.

## API and states

`SelectMenuState` belongs to the application. Keys must be unique and above zero. Zero as the `selected` key means no choice. An inventory with a blank label, a repeated key or a repeated name in one group is rejected and the control stays disabled. Set `error`, `placeholder`, `empty` or `disabled` as needed.

`handle` returns a key only when the choice is committed. After each scene step call `settle` and handle the event it returns. Pass host events to `host` so an outside press closes the panel. Call `unmount` before removing the control or replacing its items.

## Compact version

Pass `native: true` to `SelectMenu.new` for the counterpart of a platform select. Plasma draws it, because Blood 0.0.25 has no platform select. It is shorter, and arrows, Home, End and typing change the value while the list is closed.

## Keyboard

| Key | Result |
| --- | --- |
| Enter / Space | Open the list, or pick the highlighted option. |
| Up / Down | Open the list, then move between enabled options. In the compact version, change the value while closed. |
| Home / End | First or last enabled option. |
| Letters | Find a name. Repeat one letter to step through its matches. |
| Escape / Tab | Close without changing the choice. |

## Accessibility

The button's name includes its label and the current choice. Each option reports its group and position, such as “Speakers, Desk button. 1 of 6.” Blood 0.0.25 has no list box role, so options are buttons. An error is part of the description.

**Use** a [combobox](combobox.md) for long lists. **Avoid** the compact version when each change has a costly effect.

The older inline `select` stays available. It has no anchored panel, groups or typing.

[Tests](../../examples/gallery/select_menu_tests.blood) · [Window, speech and cost checks](../picker-checks.md) · [Source](../../plasma/select_menu.blood)
