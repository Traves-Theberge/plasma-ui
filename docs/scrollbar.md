# Scrollbar

A controlled, named range. The [area](../plasma/scroll_area.blood) mounts its vertical bar after the viewport so Blood mirrors placement in RTL.

```blood
s.vertical.render(mut v,"vertical",label,y,.Vertical,h,spec.disabled,p,|c| send(.Y(c)))
```

Start with `Scrollbar.new()`. Supply a `ScrollRange` in points and accept both `change.bar` and `change.offset` before the next event. A thumb press remembers the grab point through captured moves. Track presses page once. Home/End jump, arrows follow the physical axis, Page Up/Down and Shift+Space/Space page. Horizontal zero is at reading start.

The minimum thumb is one control size. Shorter tracks cannot travel. Provide at least that much space. Empty ranges draw nothing. Disabled ranges retain their mark and skip input. Blood's slider mark carries current, minimum and maximum. Desktop role fallback is a button (`pkg/ui/view.blood:3147`). No separate native scrollbar role is assumed.

See [geometry and gesture tests](../examples/gallery/scrollbar_tests.blood). See the [shared window, speech and cost checks](example-checks.md). The window check reads both bars' values while keys scroll the area. Dragging a thumb was tested only in the fake shell, and Orca was not run on a bar.
