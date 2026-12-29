# Attachment

A file row with open, progress, retry and remove. The [gallery demo](../examples/gallery/conversation.blood) places one in a [message](messages.md).

```blood
let file = plasma.Attachment { id: 1,name: "take-2.wav",detail: "WAV · 4 MB",state: .Uploading(.Some(0.4)),mark: .Symbol(.Music) }
file.render(mut v,"file",width,p,|e| send(.File(e)),{ mut _v,_size => () })
```

`state` is `Ready`, `Failed` or `Uploading` with an optional fraction. Ready files offer Open and failed ones offer Retry. Events carry the attachment's `id`. The application transfers and opens the file.

`mark` draws a file icon or another `Glyph`. Use `.Preview` with the drawing function for a thumbnail. Long names shorten in the row, and every button includes the full name for screen readers. Set `disabled` to block all actions. Button labels are in English.

[Tests](../examples/gallery/conversation_tests.blood) cover retry, removal, unknown progress and disabled files. See the [window, speech and cost checks](workspace-checks.md).
