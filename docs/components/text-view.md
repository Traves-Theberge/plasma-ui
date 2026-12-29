# Text View

`TextView` shows Markdown or HTML as text people can select and copy. Open **Slider & Toggle → More → Text View**, or read the [demo](../../examples/gallery/text_view.blood).

## In a view

```blood
namespace demo

pub enum Msg { Notes(plasma.TextViewEvent) }

pub fn notes() -> plasma.TextView {
    plasma.TextView.new("# Sound check\n**Voice** first.\n[Mix guide](https://example.org/mix)", .Markdown)
}

pub fn draw(mut v: ui.View<Msg>, d: plasma.TextView, p: plasma.Palette) {
    d.render(mut v, "notes", 320.0, p, |e| .Notes(e))
}

pub fn update(mut d: plasma.TextView, e: plasma.TextViewEvent) -> Option<str> {
    match d.handle(e) {
        .Copy => .Some(d.selected()) // Write this to the clipboard.
        .Open(link) => d.url(link)   // Decide whether to open it.
        _ => .None
    }
}
```

## API and states

Before layout, call `fit` with the same width you draw at. The [demo](../../examples/gallery/text_view.blood) shows how to pass the window's text measurement. `replace` updates the source. When Markdown only grows at the end, earlier lines keep their layout, so it suits streamed text.

Supported: headings, paragraphs, bold, italic, strikethrough, inline code, code blocks, lists, tasks, quotes, tables, rules and links. For italics, load an italic font and set `italic_face`. Without one, italic text uses the medium weight.

## Safety

Scripts, styles, frames and embedded objects are dropped. Images show their description and nothing is downloaded. Only `http`, `https` and `mailto` links work. The view never opens a link itself.

## Keyboard

Tab moves between blocks and links. Arrows move the caret and Shift selects. Ctrl+A selects the block and Ctrl+C copies.

## Limits

A selection stays within one block or table cell. Text past 16 KiB or 256 blocks is left out and `truncated` is set.

[Tests](../../examples/gallery/text_view_tests.blood) · [Window, speech and cost checks](../desktop-checks.md)
