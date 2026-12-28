# Absolute placement

Fit a known rectangle inside an inset viewport without an anchor.

## In a view

```blood
namespace demo

pub enum Msg { Anchor(ui.Rect) }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette, width: f32,
    right: bool, bottom: bool) {
    let spec = plasma.Placement {
        edge: .Start, align: .End, gap: 80.0, scale: 1.25,
        inset: ui.Insets.all(p.tokens.space.block)
    }
    let board = ui.Rect.new(0.0, 0.0, width, 212.0)
    let m = p.metrics()
    let requested = ui.Rect.new(if right { width - 84.0 } else { 0.0 },
        if bottom { board.h - m.control } else { 0.0 }, 84.0, m.control)
    let .Some(origin) = spec.absolute(requested, board) else { return }
    let anchor = origin.rect
    v.stack("board", ui.Box { h: .Fixed(board.h) }) { mut v =>
        v.col("origin", ui.Box { h: .Fill, pad: origin.layout().pad }) { mut v =>
            plasma.button_with(mut v, "anchor", "Anchor",
                plasma.ButtonSpec { kind: .Primary, width: .Fixed(anchor.w) },
                p, .Anchor(anchor))
        }
    }
}
```

## API and states

`Placement` has `edge` defaulting to `.Below`, `align` to `.Start`, `direction` to `.LeftToRight`, `gap` to `0.0`, `inset` to `ui.Insets.zero()` and `scale` to `1.0`. `Edge` is `.Below`, `.Above`, `.Start` or `.End`. `InlineAlign` is `.Start`, `.Center` or `.End`.

`Placement.absolute(request, viewport)` returns `Option<Placed>`. Both rectangles must have positions within `ui.MAX_LAYOUT_F32` and positive lengths no larger than that bound, or the result is `.None`. The viewport shrinks by the insets with `ui.nonneg_f32`, so negative insets count as `0.0`. An exhausted viewport returns `.None`. The result width and height are the request size limited to the inset viewport. The result x and y keep the requested origin when possible and clamp to the inset viewport. Fractional origins survive when unshifted.

`direction`, `align`, `gap` and `scale` do not change the rectangle. `Placed.edge` keeps the policy edge as metadata and `Placed.flipped` is always false. `shifted` reports a changed origin and `shrunk` reports reduced dimensions. `Placed.layout` returns a left-to-right `PortalLayout` with zero align and justify and padding equal to the result x and y. Apply `Placed.rect.w` and `Placed.rect.h` to the panel. Use the same coordinate space for both rectangles.

## Keyboard

| Key | Result |
| --- | --- |
| None | The function adds no focus stop or key handling. |

## Accessibility

`Placement.absolute` returns geometry only and adds no role, name or accessible node. The caller owns the placed control, its reading order, focus and dismissal. Check `shifted` and `shrunk`, and decide whether to reflow or reject a smaller offer.

**Use** a trigger-relative placement when the panel follows a control. **Avoid** passing a request and viewport from different coordinate spaces.

[Source](../../plasma/placement.blood) · [Placement tests](../../examples/gallery/absolute_tests.blood) · [API guide](../api.md#absolute-placement)
