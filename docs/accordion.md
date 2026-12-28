# Accordion and collapsible

Open **Slider & Toggle → More → Accordion**. The [example](../examples/gallery/accordion.blood) has three device sections and one separate section below them.

## Collapsible

One section with a header button. The application owns `open`.

```blood
plasma.Collapsible { open: s.details }.render(mut v,"details","Session details",p,.Details,{ mut v =>
    // Declare the section content here.
})
```

- Closed content is not declared, so it has no Tab stops and nothing for a reader to find.
- The header reports expanded or disabled. While closed it also speaks `closed_note`, “collapsed” by default. Localize that text.
- Before closing a section from code, focus `collapsible_id(root)` if focus is inside it.
- A blank key or label draws nothing.

## Accordion

Give `accordion` a slice of `AccordionItem` with stable, distinct keys. It sends each `NavEvent` to the application, and `body` receives the index of each open section.

In the message handler, pass the headers in order to `accordion_handle`, using `accordion_id(root,key)` for each. It moves focus, or returns the index of the pressed section. Then work out every section from the same slice:

```blood
let next = plasma.accordion_change(mode,items,index,at)
```

| `ToggleMode` | Result of a press |
| --- | --- |
| `Required` | Opens the pressed section and closes the rest. One stays open. |
| `Optional` | The same, but pressing the open section closes it. |
| `Multiple` | Changes only the pressed section. |

Up, Down, Home and End move between enabled headers and wrap. Space or Enter opens or closes. Every enabled header is also a Tab stop, because the content of an open section comes between them.

## Limits

- Sections open and close without a height animation.
- Blood has no heading role, so a reader hears a button with its state.
- Windows was not checked.

See the [tests](../examples/gallery/accordion_tests.blood) and the [shared window, speech and cost checks](example-checks.md).
