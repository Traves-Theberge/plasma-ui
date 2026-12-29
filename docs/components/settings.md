# Settings

Add a single preference with a short description of its effect. The host owns the setting and any storage.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, keep: bool, p: plasma.Palette) {
    plasma.setting_row(mut v, "drafts", "Keep drafts",
        "Store unfinished edits on this device", keep, 0.0, p, .Save)
}
```

## API and states

`setting` takes a key, label, checked Boolean, palette and message. `setting_row` adds detail, height and optional availability. Height zero follows density. A positive height respects the [row minimum](../../plasma/density.blood). See `switch_row` for the equivalent spec. `.Disabled` keeps the value visible but prevents activation. The default is `.Enabled`.

`plasma.SettingsRow` pairs a label and optional detail with a trailing control supplied by the caller. Its fields are `label: str`, `detail: str` defaulting to empty and `row_min: f32` defaulting to `320.0`. `render` takes the parent `plasma.Container`, palette and a callback that receives the view and `Axis`. At or above `row_min` the trailing control hugs its content in a horizontal row. Below `row_min` it stacks under the text and uses the full width. The row adds no focus stop, activation or disabled state; the trailing control owns its name, input bindings and disabled state.

## Trailing control

```blood
namespace demo

pub enum Msg { Reset }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    let space = plasma.Container.new(v.width())
    let row = plasma.SettingsRow {
        label: "Default settings",
        detail: "Turn on the keyboard and end the session."
    }
    row.render(mut v, "defaults", space, p) { mut v, _axis =>
        plasma.button(mut v, "restore", "Restore defaults", .Normal, p, .Reset)
        v.describe(0u8, row.detail)
    }
}
```

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Visit enabled preferences. |
| Enter / Space | Request a change. Redraw from the accepted value. |

## Accessibility

The button reports the switch state. Include the reason in the detail when another setting makes this row unavailable.

**Use** a short label and explain dependencies. **Avoid** assuming that the row saves preferences. For search, sections and reset, use a [settings page](../settings-page.md).

[Control helpers](../../plasma/controls.blood)
