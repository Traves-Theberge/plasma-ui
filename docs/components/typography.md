# Typography

Give a section heading enough emphasis to separate it from the text below.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    let size = p.tokens.type_scale.heading
    let title = plasma.type_style(mut v, size, ui.FACE_SEMIBOLD, p.text)
    v.text("title", "Recent files", title)
}
```

## API and states

`type_style` registers a font size, SDK face and RGB color in the current view. Pass its style ID to a text node. The palette supplies the type scale and foreground. Layout and wrapping belong to the node.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip this display element. |
| Enter / Space | No action is attached. |

## Accessibility

A larger font alone does not create a semantic heading. Keep the title in reading order and test long translations.

**Use** the theme’s scale. **Avoid** caching a style ID across unrelated views.

[Control helpers](../../plasma/controls.blood)
