# Grid Layout

`GridLayout` places dashboard widgets on a grid that people can rearrange and resize. Open **Slider & Toggle → More → Grid Layout**, or read the [demo](../examples/gallery/grid_layout.blood).

```blood
let layout = plasma.GridLayout { columns: 3,rows: 4 }
let items = [plasma.GridWidget { key: 1,title: "Meters",cell: plasma.GridCell { wide: 2 } }]
```

Save the `GridWidget` list to keep a layout. Call `layout.valid(items)` before using a saved one. It rejects repeated keys, overlaps and anything outside the grid.

## Move and resize

| Input | Result |
| --- | --- |
| Drag a title | Move the widget. |
| Drag **+** | Resize it, down to `min_wide` and `min_tall`. |
| Enter or Space on either | Start, then place. |
| Arrows | Move, or resize from **+**. |
| Shift + arrows on a title | Resize. |
| Escape | Put everything back. |

Other widgets slide down to make room, and the preview shows the result before it is placed. A move that cannot fit is refused. Starting on another widget cancels an edit left open. Right-to-left layouts mirror the grid and the arrows.

## Use it

Keep the widgets and a `GridEdit` in your state.

- `edit.handle(layout,mut items,event)` returns true when the widgets changed, which is the time to save.
- Draw `edit.preview` while `edit.active` is set, and your own widgets otherwise. For each one, call `layout.widget`, draw its content, then `grid_close`. The [demo](../examples/gallery/grid_layout.blood) shows the loop.
- After layout, call `edit.sync(layout,items,width)`. Call `edit.cancel()` when the page goes away.
- Announce `edit.announcement`, such as “Tempo, column 3, row 2, 1 wide, 1 tall”.

## Narrow windows

Below 128 points per column, widgets stack in reading order and cannot be edited. The saved layout stays as it was.

## Limits

Rows are 86 points tall. Each placement compares every pair of widgets, so this suits dashboards rather than long lists.

[Tests](../examples/gallery/grid_layout_tests.blood) · [Window, speech and cost checks](settings-checks.md)
