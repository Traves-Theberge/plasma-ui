# Chat

`Chat` joins a [transcript](messages.md) and a [prompt](prompt.md) into one conversation that streams its replies. Open **Slider & Toggle → More → Chat**, or read the [demo](../examples/gallery/chat.blood).

```blood
chat.render(mut v,"chat",width,height,files.view_of(),p,|e| send(.Chat(e)))
```

Make one with `Chat.new(id)`. Use a different ID for each open conversation. `height` is the transcript's. The prompt adds its own below.

## Who owns what

| `Chat` | Your application |
| --- | --- |
| Messages and their order | Message keys, names and times |
| The draft and its focus | Attachments |
| Which reply is streaming | The request, its text and its errors |
| Scroll position and unread count | Older messages and where they are stored |

Keys rise in reading order and are never reused.

## Send and stream

`chat.handle(event,root,mut cmds)` returns work for your application, or nothing.

| Request | What to do |
| --- | --- |
| `Send(text)` | `push` your message with a new key and state `.Sending`, then start the request. The draft is already cleared. |
| `Stop` | Cancel the request. The reply is already marked Stopped. |
| `Retry(key)` | Start the request again. `key` is the failed message, or the failed reply. |
| `Attach`, `Draft(event)` | Change the files beside the draft. |
| `OpenFile(message,file)` | Open a file that was sent. |

As the reply arrives, call `begin(key,sender,time)` once, `append(key,text)` for each piece, then `finish(key)` or `fail()`. A failed reply that is retried keeps its key, so skip `begin` for it. Ask for a redraw after each call.

Each call returns false when it no longer applies. Text that arrives after Stop is dropped. Only one reply streams at a time. Typing continues while it does, and Enter keeps the draft until the reply ends. Retry is disabled until then too.

## Wire it into the window

1. Before the scene handles an event, call `chat.input(mut scene,root,event)` and stop if it returns true. Pass key, text and accessibility events. Blood cannot focus a control that is scrolled out of sight, so this scrolls to it when a screen reader asks.
2. After each scene step, call `chat.settle(mut scene,root)` and settle `chat.draft` at `chat_field(root)`. Step again when either returns true.
3. When `chat.take_earlier()` returns true, load older messages and pass them to `chat.earlier(items,complete)`.

With the keyboard, scroll the focused transcript with the arrow keys, Page Up, Page Down, Home or End, then use Tab to reach the buttons in view.

Focus returns to the prompt after sending, stopping and retrying. It also returns there if a reply ends while Stop has focus.

## Long conversations

Following the newest message mounts the last 128. Reaching the top adds 64 more that `Chat` already holds, and asks your application only when those run out. Returning to the newest message drops the older rows again. Someone reading earlier messages stays in place while a reply streams.

## Limits

Reading far back keeps those rows mounted until you return to the newest message. Adding older messages copies the ones already held. Bodies are plain text. Blood 0.0.25 does not read new messages aloud by itself on the desktop, so announce the start and end of a reply yourself, as the demo does. Labels are in English.

[Tests](../examples/gallery/chat_tests.blood) · [Window, speech and cost checks](agent-checks.md)
