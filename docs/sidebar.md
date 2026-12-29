# Sidebar

A navigation column with sections, badges and an icon-only mode. The [workspace demo](../examples/gallery/workspace.blood) can switch mode and side.

```blood
let items = [
    plasma.SidebarItem { key: "studio",label: "Studio",section: true },
    plasma.SidebarItem { key: "tracks",label: "Tracks",icon: .Some(.Music),badge: "8",current: true }
]
side.render(mut v,"nav","Workspace",items,p,|e| send(.Nav(e)),header,footer)
```

Place it before the main content for a leading sidebar, or after it with `trailing: true`. A section runs to the next heading. Set `collapsible` and `open` to let people fold it. Keep a `SidebarFocus` in state. Its `handle` returns an index when an item or section is activated, and the application changes the page.

The list is one Tab stop between the header and footer. Up, Down, Home, End and typing move through it. Disabled items are skipped. `sidebar_toggle` draws the collapse button and `sidebar_action` a named icon button. In icon mode, items keep their full names for screen readers. Draw `SidebarFocus.tooltip` last in the window stack to show the name.

When `Sidebar.overlay(width)` is true, mount the sidebar in the [Sheet](sheet.md) returned by `Sidebar.sheet`. The application opens and closes that sheet.

[Tests](../examples/gallery/sidebar_tests.blood) cover movement, icon mode, right-to-left layouts and the sheet for narrow windows. The gallery demo does not open the sheet. See the [window, speech and cost checks](workspace-checks.md).
