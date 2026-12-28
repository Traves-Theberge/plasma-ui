# Dialog footer

Keep a short summary or action row below the scrolling body of a dialog.

## In a view

```blood
namespace demo

pub enum Msg { Dismiss(plasma.DismissRequest), Apply }

pub fn draw(mut v: ui.View<Msg>, root: plasma.RootView,
    portal: plasma.Portal, p: plasma.Palette) -> bool {
    let panel = plasma.Dialog {
        title: "Review",
        description: "Review these items before applying your changes.",
        max_height: 250.0
    }
    panel.with_footer(mut v, root, portal, "review", p, plasma.Labels {},
        { request => .Dismiss(request) }, { mut v =>
        plasma.button(mut v, "item", "Review item", .Normal, p, .Apply)
    }, { mut v =>
        plasma.button(mut v, "apply", "Apply", .Primary, p, .Apply)
    })
}
```

## API and states

`Dialog.with_footer` takes the same arguments as `Dialog.render`, followed by a footer callback. It returns false for an empty title or an unsuitable portal. The footer stays below the scroll viewport while the body scrolls. While pinned, the body keeps a minimum height of `p.metrics().control`. Below 200 logical points of panel height, the description moves into the scroll body. `dialog_footer(owner)` returns `owner.child("panel").child("footer")` and `dialog_body(owner)` returns the scroll viewport. Use `Dialog.with_intro` for a callback above the scroll viewport.

Append footer action IDs to the dialog focus order. For a button keyed `apply`, use `plasma.dialog_footer(owner.id()).child("apply")`. Moving focus into the footer preserves the body scroll position. Close returns the viewport to the top.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Route through dialog_tab to wrap through enabled body, footer and Close targets. |
| Page Up / Page Down | Route to dialog_page to scroll the body when the focused child does not consume the key. |
| Escape | Request dismissal, subject to `outside` and `escape`. |
| Enter / Space | Activate the focused action. |

## Accessibility

The modal barrier hides the parent from input and the accessibility tree. The heading supplies the name. Keep the footer short enough to leave room for body content at the smallest supported height. Include the footer in the enabled focus order so keyboard and assistive paths reach its actions.

**Use** one action or a short summary in the footer. **Avoid** long text or the only action in the footer.

[Dialog guide](dialog.md) · [Dialog source](../../plasma/dialog.blood) · [Tests](../../examples/gallery/dialog_tests.blood)
