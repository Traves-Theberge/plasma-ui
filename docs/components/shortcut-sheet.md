# Shortcut sheet

Show a searchable list of keyboard commands in a dialog.

## In a view

```blood
namespace demo

pub enum Msg { Dismiss(plasma.DismissRequest), Filter(str) }

pub fn draw(mut v: ui.View<Msg>, root: plasma.RootView,
    portal: plasma.Portal, query: str, p: plasma.Palette) -> bool {
    let sheet = plasma.ShortcutSheet {}
    let rows = [
        plasma.ShortcutEntry { group: "Files", command: "Open", keys: "Ctrl+O", spoken: "Control O" },
        plasma.ShortcutEntry { group: "Files", command: "Save", keys: "Ctrl+S", spoken: "Control S" }
    ]
    let words = plasma.Labels {}
    sheet.dialog.with_intro(mut v, root, portal, "shortcuts", p, words,
        { request => .Dismiss(request) }, { mut v =>
        sheet.search(mut v, p, query, { move text => .Filter(move text) })
    }) { mut v =>
        plasma.shortcut_rows(mut v, p, rows, query, words.empty)
    }
}
```

## API and states

`ShortcutEntry` has `group`, `command` and `keys` strings and an optional `spoken` string that defaults to empty. `ShortcutSheet` has a `dialog` with title "Keyboard shortcuts", width `428.0`, height limit `428.0` and body padding of `6.0` at the top and `8.0` at the bottom. Its `filter` string defaults to "Filter shortcuts". `shortcut_filter_id(owner)` returns `owner.child("panel").child("intro").child("filter")`.

`shortcut_rows` takes the palette, entries, query and empty message. It trims the query, ignores case and filters against each entry's command, keys, group and spoken text. Keep each group's entries together in display order. An empty group omits its heading. An empty trimmed query shows all entries. When no entry matches, it draws the empty message as a polite live region. `ShortcutSheet.search` draws the filter field with `sheet.filter` and sends the edited text to its callback. The sheet is controlled reference only: commands never register key bindings or add tab stops.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Move between the filter field and Close through dialog_tab. |
| Page Up / Page Down | Scroll the shortcut rows through dialog_page. |
| Escape | Request dismissal of the dialog. |
| Text entry | Update the query and filter the rows. |

## Accessibility

Follow the [Dialog](dialog.md) steps for modal ownership, dismissal and focus return. Put `shortcut_filter_id(owner.id())` and `focus_close_id(owner.id())` in the focus order, and start on the filter. Group labels are headings. A `spoken` string is read as the description of the key combination. Keep the query in the host, ignore edits from a dismissed scope and clear it on close. Localize `sheet.dialog.title`, `sheet.filter`, the entries and the [Labels](../localization.md) values for Close and no matches.

**Use** `spoken` for abbreviations and symbols. **Avoid** using the sheet to register shortcuts.

[Gallery host](../../examples/gallery/focus.blood) · [Source](../../plasma/shortcut_sheet.blood) · [Tests](../../examples/gallery/shortcut_sheet_tests.blood)
