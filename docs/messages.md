# Messages

`Message`, `Bubble`, `Marker` and `MessageScroller` build a conversation. The [gallery demo](../examples/gallery/conversation.blood) combines them with an [Attachment](attachment.md).

```blood
let (group,card) = bubble.open(mut v,"bubble",p)
let message = msg.open(mut v,"message",p)
let actions = msg.actions(mut v,p,send(.Retry))
v.end(move actions)
v.end(move message)
v.end(move card)
v.end(move group)
```

- **Message** shows the sender, time, delivery state and body. Draw attachments after `open` and extra actions after `actions`. A failed message adds Retry.
- **Bubble** aligns a message to the start or end and mirrors in right-to-left layouts. Set `previous` and `next` to join messages from one sender. `reaction` draws a toggle with its count.
- **Marker** labels a date or the first unread message.

## Message Scroller

Call `open`, then `rows`, draw each message with its key, then call `finish`. Send events to `handle` and call `settle` after each scene step until it returns false.

The list follows new messages while the reader is at the end. After they scroll up, it stays put and shows **Jump to latest** with a count. Call `incoming` once for each new message. Reaching the top asks for earlier messages. Poll `take_earlier`, load them and set `history`. The row being read stays in place when they arrive.

## Limits

Up to 128 messages are mounted. Page older conversations in the application. Blood cannot focus a control that is scrolled out of sight. Pass a screen reader's focus request to `reveal` first, as [Chat](chat.md) does. Labels such as “Sent”, “Retry” and “Jump to latest” are in English. The gallery font has no emoji, so they appear as empty boxes there. Desktop Blood 0.0.25 does not speak polite live regions. Send new messages through [live announcements](api.md#live-announcements), as the demo does.

[Tests](../examples/gallery/conversation_tests.blood) cover following, history, focus, delivery states and 5,000 messages. See the [window, speech and cost checks](workspace-checks.md).
