# Settings page

`SettingsPage` groups settings into sections, searches them, explains why one is unavailable and resets them. Open **Slider & Toggle → More → Settings**, or read the [demo](../examples/gallery/settings.blood). For a single row, use [`setting_row`](components/settings.md).

## Describe the settings

```blood
const ITEMS: [plasma.SettingItem;2] = [
    plasma.SettingItem { key: "sounds",section: "Sound",label: "Sounds",words: "audio mute",
        unmet: "Turn on Sounds first" },
    plasma.SettingItem { key: "volume",section: "Sound",label: "Volume",detail: "How loud alerts are.",needs: "sounds" }]
```

Keep the items of one section together and give each a unique, stable key. `words` adds search terms that are never shown. `needs` names a setting that must be on first, and `unmet` on that setting is what its dependents say while it is off.

## Who owns what

| `SettingsPage` | Your application |
| --- | --- |
| Search text and matches | Values, defaults and storage |
| Which row is blocked, and why | Whether each value is on, and whether it differs from its default |
| Whether Undo is offered | The values from before the last reset |

## Draw it

Pass one `SettingState { on,changed }` per item on every redraw. In a column whose ID is `root`, call `page.tools` first. For each item, call `page.heading` and then `page.row`. The row's callback draws the control and receives whether the row is blocked:

```blood
page.row(mut v,ITEMS,states,i,space,spec,p,send) { mut v,off =>
    plasma.Switch { checked: values[i],disabled: off,placement: .Hidden }
        .render(mut v,"switch",ITEMS[i].label,p,.Flip(i),plasma.setting_note(ITEMS,states,i))
}
```

A reader does not connect a control to the text beside it, so pass `setting_note` as the control's detail.

## Reset and undo

`page.handle(...)` returns what your application must put back, or nothing.

| Request | What to do |
| --- | --- |
| `One(i)` | Save the old values, restore one default, then focus that row's control. Its Reset button is gone. |
| `Section(i)` | Save the old values, then restore every item whose `section` matches item `i`. |
| `All` | Save the old values, then restore everything. |
| `Undo` | Put the saved values back. |

After a section or full reset, focus moves to **Undo reset**. Call `page.edited()` when a value changes, so an old reset can no longer be undone.

## Search

Every word must match a label, detail, section or search word. A match brings the settings it depends on, so it can always be turned on. Section and full resets are hidden during a search because they would also change rows out of view. Call `page.refresh(items,spec)` after changing the items, such as for a new language.

## Limits

A setting can need one other setting. Chains work. A loop or an unknown key never blocks a row. Results are not announced on their own, because desktop Blood 0.0.25 does not read changes aloud.

[Tests](../examples/gallery/settings_tests.blood) · [Window, speech and cost checks](settings-checks.md)
