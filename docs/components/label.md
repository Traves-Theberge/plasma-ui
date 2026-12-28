# Label

For a text field, put the name on the field itself. Plasma repeats it above the editor so it stays visible after typing.

## In a view

```blood
namespace demo

pub enum Msg { Replace(str) }

pub fn draw(mut v: ui.View<Msg>, code: str, p: plasma.Palette) {
    plasma.field(mut v, "code", "Booking code", code,
        .Help("Six letters"), p, { move text => .Replace(move text) })
}
```

## API and states

`field` takes a stable key, label, value, note, palette and edit mapper. Keep the label when changing from an empty to a filled value. Optional help text can clarify the expected format. There is no standalone label association helper.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Focus the input. The printed label is skipped. |
| Typing | Change the value while the name remains visible. |

## Accessibility

The SDK uses the field label for the accessible name and the empty placeholder. Clicking a separate text node does not automatically focus an editor.

**Use** “Booking code” for the name and “Six letters” for help. **Avoid** making a format hint the only name.

[Label implementation](../../plasma/forms.blood) · [Field](field.md)
