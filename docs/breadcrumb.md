# Breadcrumb

Pass a root-first slice of names. The final name is selected static text. Earlier items are underlined links. Longer paths show the first name, an overflow button and the last name.

From the [tested files demo](../examples/gallery/breadcrumb.blood).

```blood
plasma.breadcrumb(mut v,"path",names[0..depth],plasma.BreadcrumbSpec { disabled: s.disabled },p,|e| send(.Path(e)))
```

Tab visits links and overflow. Space or Enter sends `Visit(index)` or `Overflow`. Indices start at zero. The application opens its own ancestor list, handles dismissal and restores focus as needed. The demo shows hidden links inline. Disabled paths skip Tab.

Supply nonblank, single-line names. Set `width` as the longest visible name and localize `current` and `overflow`. Visible names shorten at grapheme boundaries while the accessible targets retain full names. RTL reverses the row and separator arrows. The native bridge depends on the same face key as Plasma Link.

[Fake-shell tests](../examples/gallery/breadcrumb_tests.blood) check an abbreviated file name and ancestor navigation. See the [shared window, speech and cost checks](example-checks.md).
