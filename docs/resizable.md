# Resizable

Split panes with draggable, keyboard-operable dividers. The [workspace demo](../examples/gallery/workspace.blood) nests a vertical split in a horizontal one.

```blood
let hit = plasma.resize_fit(mut panes,width)
plasma.resizable(mut v,"split",panes,["Sources","Output"],hit,.Horizontal,drag,p,
    |i,e| send(.Split(i,e)),{ mut v,i => draw_pane(mut v,i) })
```

Keep the `Pane` array and a `ResizeDrag` in application state. Each `Pane` has a size, reset size, minimum, maximum and an optional collapse `threshold`. Supply one name per divider. Handle events with `drag.handle(mut panes,i,event)` and call `resize_fit` again when the available size changes. Cancel an active drag first.

- Drag a divider, or focus it and use the arrows. Home and End reach the limits.
- Enter collapses or restores a pane that has a threshold. Double-click resets both panes.
- A drag continues outside the divider. Cancelling restores the sizes from the press.
- If the panes cannot all fit, they share the shortage in proportion to their minimums.

`resize_id(root,i)` returns a divider's focus target. The optional Linux bridge reports each divider as a slider.

[Tests](../examples/gallery/resizable_tests.blood) cover limits, collapse, nesting, cancellation and very small windows. See the [window, speech and cost checks](workspace-checks.md).
