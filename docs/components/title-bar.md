# Title Bar

`TitleBar` draws a window title, window buttons and a drag area. Open **Slider & Toggle → More → Title Bar**, or read the [demo](../../examples/gallery/title_bar.blood).

**Keep the system title bar for now.** Blood 0.0.25 has no public call to move, minimize or maximize a window. The bar reports what was asked for and your application decides what to do. The gallery simulates it.

## In a view

```blood
namespace demo

pub enum Msg { Bar(plasma.TitleEvent) }

pub fn bar() -> plasma.TitleBar {
    plasma.TitleBar { caps: plasma.TitleBarCaps { native: false, close: true } }
}

pub fn draw(mut v: ui.View<Msg>, b: plasma.TitleBar, width: f32, p: plasma.Palette) {
    b.render(mut v, "bar", "Recording studio", width, p, |e| .Bar(e), 0.0, 0.0,
        { mut _, move _ => () }, { mut _, move _ => () })
}

pub fn update(mut b: plasma.TitleBar, e: plasma.TitleEvent) -> bool {
    b.handle(e) is .Some(.Close)
}
```

## API and states

`TitleBarCaps` lists what your window can really do. A button appears only when its capability is on. With `native: true`, the default, nothing is drawn and the system keeps its own bar.

| Request | Sent when |
| --- | --- |
| `Move(point)` | The title is dragged. Sent once per drag, with the original press. |
| `Maximize`, `Restore` | The button is pressed or the title is double-clicked. |
| `Minimize`, `Close` | The button is pressed. |
| `SystemMenu(point)` | The title is right-clicked. |

Set `active`, `maximized` and `fullscreen` from your window. `leading_controls` puts the buttons first. The two numbers before the closures are the widths of your own leading and trailing content. On a narrow window the trailing content goes first.

Send `Cancel` before hiding the bar. A long title is cut short on screen. Its accessible name stays complete.

[Tests](../../examples/gallery/title_bar_tests.blood) · [Window, speech and cost checks](../desktop-checks.md)
