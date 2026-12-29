# Virtual List and List

Draw only the rows in view. `VirtualRows` holds the geometry, `VirtualList` adds scrolling and a keyboard cursor, and `List` adds selection. The [gallery demo](../examples/gallery/virtual_list.blood) scrolls a million tracks.

```blood
let rows = plasma.VirtualRows.uniform(count,p.metrics().control)
let spec = plasma.VirtualSpec { viewport,overscan: 2 }
list.render(mut v,"tracks","Tracks",rows,spec,p,|e| send(.Rows(e)),
    |i| data.item(i),|i| data.name(i),{ mut v,i,move row,move text,move palette => draw_track(mut v,i,row,text,palette) })
```

`item(i)` returns a `VirtualItem` with a unique key and heading or disabled state. `index(key)` finds its current position, or the count if it is gone. Make both cheap, because scrolling calls them.

- **Heights:** `uniform` stores nothing per row. `variable(heights,estimate)` accepts measured heights and uses the estimate for missing ones. Rebuild it when the data changes.
- **Changes:** call `view.sync` after changing the order, heights or viewport. The first visible row that still exists stays in place.
- **Reveal:** `view.reveal` scrolls to a key without moving selection or focus.
- **Focus:** the list keeps native focus when the current row scrolls out of view.

`List.new` takes `.None`, `.Single` or `.Multiple`. A plain press selects one row, Ctrl toggles and Shift selects a range. Arrows, Page Up, Page Down, Home and End move. Selection stays with hidden keys while a filter is active. Set `loading` for a busy state.

## Limits

Row content must not be interactive. Selection holds one entry per key, so selecting a very large range costs memory.

[Tests](../examples/gallery/virtual_list_tests.blood) cover a million rows, mixed heights, filtering, reordering, empty and loading states. See the [window, speech and cost checks](workspace-checks.md).
