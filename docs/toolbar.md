# Toolbar and Menubar

Both use one `Bar` model and one Tab stop. The [gallery demo](../examples/gallery/toolbar.blood) shows a transport toolbar below a row of project menus.

```blood
let tools = plasma.toolbar(host,parent,"tools","Transport",group,84.0)
tools.tool(plasma.MenuEntry { label: "Add track" },plasma.ToolFace { icon: "+" })
tools.tool(plasma.MenuEntry { kind: .Rule })
tools.tool(plasma.MenuEntry { label: "Loop",kind: .Check(true) })
```

Build the bar once and keep it in application state with a `BarState`. `host` is the full-window stack that holds the menus. The last argument is the width of every button, so choose one that fits the longest label.

Each frame, call `render` with `visible(extent,p)`, then draw `layer` last in the host stack. Pass host events through `filter` before ordinary input. After each step call `settle` with the same count and dispatch any event it returns. Call `unmount` before removing the bar. `handle` returns a `BarPick` only when something is activated. The application performs the action and changes a check mark.

## Toolbar

Arrow keys move between enabled tools, Home and End reach the ends, and the bar remembers the last tool. Set `group.axis` to `.Vertical` for a vertical bar. Tools that do not fit move into a **More** menu with their original labels and order. If the focused tool moves there, focus goes to More.

## Menubar

Create one with `plasma.menubar` and add titles with `heading(label,entries,disabled)`. Left and Right move between titles. Down, Enter or Space opens a menu. With a menu open, Left and Right move to the next menu unless a submenu uses the key first. Hover switches menus only after one is open. Escape and an outside press close it and return focus to the title.

[Toolbar tests](../examples/gallery/toolbar_tests.blood) and [menubar tests](../examples/gallery/menubar_tests.blood) cover overflow, resizing, disabled items, submenus and dismissal. See the [window, speech and cost checks](workspace-checks.md).
