# Status Bar

A single row of short readouts and actions along the bottom of a window. The [gallery demo](../examples/gallery/status_bar.blood) shows a device connection.

```blood
let items = [
    plasma.StatusItem { key: "link",text: "BEACN Mic connected",tone: .Some(.Success) },
    plasma.StatusItem { key: "rate",text: "48 kHz",side: .Trailing,optional: true },
    plasma.StatusItem { key: "mute",text: "Mute mic",side: .Trailing,action: true }
]
plasma.status_bar(mut v,"bar","Device status",items,width,p,|i| send(.Act(i)))
```

`act` receives the item's index. Only actions take Tab focus. `status_item_id(bar,key)` returns an action's focus target. A bar without a name or key draws nothing.

- `tone` adds a colored dot. Put the same meaning in the text, because color alone does not carry it.
- When space runs out, the last `optional` readout leaves first. Actions and other readouts always stay.
- The bar never speaks by itself. Send a change worth hearing through [live announcements](api.md#live-announcements), as the demo does when the device disconnects.

[Tests](../examples/gallery/status_bar_tests.blood) cover the order readouts leave, focus and a lost device. See the [window, speech and cost checks](workspace-checks.md).
