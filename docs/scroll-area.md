# Scroll area

Keep a `ScrollArea.new()` in application state for each stable key. The checked [patch bay](../examples/gallery/scroll_area.blood) uses this call inside a message scope.

```blood
s.area.render(mut v,"routes","Audio routes",s.spec,p,|e| ScrollDemoEvent.Scroll(e)) { mut v =>
    // Declare the patch bay rows here.
}
```

Forward accepted events to `area.handle(e)`. After every scene step call `area.settle(mut scene,root)`, including after wheel input. The root is the parent's ID followed by the key. The demo adds the scope "patch" before "routes". Settle samples layout, applies pending vertical changes, reveals new focus and invalidates only on change. Allow the next frame to reflect the new position and bars.

- Set `ScrollSpec.width` and `height` in points. Allow a related-spacing gutter on each edge for fades and one control width per overflowing bar. Turn off `bars` or `fades` independently.
- Vertical is the default. For Horizontal or Both, set `content_width`. Use fixed or naturally sized rows and leave space for rings inside the content. Keep horizontal-only content within the viewport height.
- Tab reaches the named viewport button and then children. Arrows move one control size. Page Up/Down and Shift+Space/Space move a page. Home/End go to the bounds. Both uses vertical paging. Child keys belong to the child. Disable child actions separately when disabling scrolling.
- Blood 0.0.25 has a vertical native scroll lane (`pkg/ui/step.blood:423,4167–4209`). Vertical wheels chain at the boundary. Horizontal movement uses end alignment (`pkg/ui/slab/layout.blood:878–891`) and a sibling button handler because Scroll cannot register one (`pkg/ui/view.blood:1735–1739`). In Both, horizontal wheel input takes priority if it moves. A single event cannot dispatch a horizontal message and pass a vertical delta simultaneously.

Blood routes Tab through displayed hits (`pkg/ui/routing/routes.blood:307`, `pkg/ui/step.blood:3776–3792`). A fully clipped control can be absent from that list. For explicit navigation call `area.reveal(mut scene,root,target)`, step if it returns true, then request focus. Blood ignores direct focus input without a live displayed control (`pkg/ui/step.blood:4450–4460`). The area does not override Tab or trap focus. A child's own wheel handler can take precedence over horizontal scrolling (`pkg/ui/step.blood:2982–2991,3335–3356`).

See [headless tests](../examples/gallery/scroll_area_tests.blood). See the [shared window, speech and cost checks](example-checks.md). Touch was not checked.

Mapping messages through `View.scope`, as the example does, costs three heap allocations per redraw. The area allocates nothing when its messages are sent directly.
