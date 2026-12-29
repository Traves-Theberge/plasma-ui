# Nav Stack

Pages that push, pop and return to where the reader was. The [gallery demo](../examples/gallery/navigation.blood) moves from a library to albums and tracks.

```blood
let pages = [plasma.NavPage { key: 0,title: "Library",back: "Back to Library" },
    plasma.NavPage { key: 1,title: "Albums",back: "Back to Albums" }]
v.col("pages",ui.Box { h: .Fill }) { mut v =>
    stack.header(mut v,pages,p,|a| send(.Stack(a)))
    stack.body(mut v,p,{ mut v,move key => draw_page(mut v,key) })
}
```

Send a `StackAction`: `Push`, `Pop`, `PopTo`, `Replace` or `Reset`. `destination(action)` gives the next key without changing anything. Then call `handle` with the pages and the next page's focus targets in order. After each scene step call `settle` with the column's ID.

Only the current page is mounted. Going back restores its scroll position and focused control. If that control is gone or disabled, focus moves to the first available one. The Back button names its destination. Alt with the arrow pointing back also returns, and the arrow reverses in right-to-left layouts.

Application state on hidden pages stays with the application. There is no page transition.

[Tests](../examples/gallery/nav_stack_tests.blood) cover restoration, invalid keys and deep stacks. See the [window, speech and cost checks](workspace-checks.md).
