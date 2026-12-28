# Popover

Use a popover for a small task tied to a trigger, such as choosing visible columns. The panel supplies a heading, optional description and Close button.

## In a view

```blood
namespace demo

pub enum Msg { Panel(plasma.PopoverEvent) }

pub fn draw(mut v: ui.View<Msg>, root: plasma.RootView,
    host: ui.Id, trigger: ui.Id, p: plasma.Palette) {
    let panel = plasma.Popover.new(host, trigger, "columns",
        "Visible columns", .Nonmodal, "Choose details for recent files.")
    panel.trigger(mut v, root, "options", "View options",
        plasma.ButtonSpec {}, p, { event => .Panel(event) })
}
```

## API and states

`Popover.new` takes the host and trigger IDs, destination key, title, mode and description. Mode defaults to `.Nonmodal` and description to empty. The trigger sends `.Show` or `.Dismiss`. Supply a current placement and enabled focus targets when accepting a request.

## Keyboard

| Key | Result |
| --- | --- |
| Enter / Space | Activate the trigger. |
| Tab / Shift+Tab | Leave a nonmodal panel in native order or wrap inside a modal panel. |
| Escape | Request close and return to the opener. |

## Accessibility

Pass the actual trigger ID for `options`. The heading names the panel. Use the separate description for guidance. On opening, an unavailable initial target falls back to Close.

**Use** the same owner and mode through resize. **Avoid** restoring focus to the trigger when someone has deliberately tabbed to another control.

[Popover guide](../popover.md) · [Source](../../plasma/popover.blood)
