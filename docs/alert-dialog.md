# Alert Dialog

## Contract

Use a short question, a required explanation and a specific action. Give Cancel initial focus. An outside click cannot confirm or dismiss. Escape cancels. Keep Cancel available while a cancellable request is pending and block repeated acceptance. In the gallery the request operates on simulated history only. No external data changes.

A window owner and a revision identify each interaction. Opening, starting work and receiving a failure change the valid set of messages. Only the active request may finish. On failure announce the result, return to Cancel and let the user choose Retry. On success or cancellation restore the opener or a surviving neighbor. A host that tears down the owner must also stop its work. The controller schedules no frames.

**Source finding on Blood 0.0.24.** The role list in `pkg/ui/a11y.blood` includes Dialog and omits Alert. The public flags omit Busy. `View.describe_dialog` in `pkg/ui/window/surface.blood` sets the generic dialog mark. The installed Linux ATK headers provide ATK_ROLE_ALERT and ATK_STATE_BUSY. Use the optional bridge for those semantics. Keep the heading, explanation, status, disabled action and cancel-first navigation available in the ordinary scene. Leave the legacy `plasma.confirmation` and its existing consumers unchanged.

## Controller checks

**Measured on Blood 0.0.24.** The gallery suite passed 163 tests. The package check and lints for the library, gallery, accessible host and Linux bridge passed. The [controller and scene tests](../examples/gallery/alert_tests.blood) verify both directions of keyboard use, cancellation, invalid explanations, disabled actions, duplicate acceptance, stale replies, retry, removal and restoration to a surviving neighbor. An independent [window ownership test](../examples/gallery/root_tests.blood) rejects messages sent from another window or a previous opening.

The [controller](../plasma/alert.blood) reuses the modal barrier and heading behavior of Dialog. The message handler accepts a request captured in the current phase and emits one ticket per attempt. Failure consumes the old ticket before enabling Retry. Cancel while pending returns the ticket to the host for cancellation. The host must actually stop the operation. Use synchronous confirmation for an irreversible commitment that cannot be aborted.

The [example](../examples/gallery/alert.blood) uses a one-shot deadline on the existing interruptible poll. The test advances synthetic time across the deadline, checks that a cancelled request cannot fire later and verifies that a stationary alert needs no frame. It covers all three palettes at both densities. A raw UTF-8 label comparison preserves the ellipsis in the pending status. Blood's test-only Access.speak helper substitutes question marks for non-ASCII bytes.

**Measured during development.** The first redraw test found 200 Blood allocation requests over 100 updates. A string conversion also tripped the explicit zero-allocation budget. Validation now scans borrowed string bytes in place. The test passes without relaxing the budget.

## Private gallery

The [driver](../scripts/native/theme/alert.py) uses a private 1280 × 1024 Xvfb display at 96 dpi and 1×, a separate D-Bus session and an isolated home. Windows measure 820 × 486 and 480 × 470. The [capture index](screenshots/README.md#alert-dialog) pairs Dark Regular and Light Compact at both sizes. No real history, audio or input devices participate.

The first pointer test found that clicking outside the old and new panels cleared the focused action while leaving the panel open. The [host filter](../plasma/alert.blood) now consumes the outside press and release before Blood can clear the focus. A separate check suppresses held activation and Escape keys while keeping Tab and unrelated inputs available. The previous release is the baseline for the shared keyboard paths. The protected outside click is a candidate-only assertion.

**Measured with Orca.** The [speech test](../scripts/native/theme/alert.py) recorded utterances sent to a private Speech Dispatcher sink. Both variants announced an alert with the question, explanation and Cancel. The destructive sequence announced the clearing status and failure, then Retry on Tab. Escape returned to the Clear history opener. An independent [AT-SPI suite](../scripts/native/atspi/client.py) also opened and cancelled through the accessibility bus, rejected stale actions and confirmed that a reconnected reader saw the same hierarchy, names, roles and focus.

**Implementation boundary.** The optional [Linux bridge](../linux/atspi/bridge.blood) uses the named panel, designated description and Cancel action to recognize a Plasma alert. The [ATK adapter](../linux/atspi/tree.h) publishes Alert and Modal, links the explanatory label through DescribedBy and derives Busy from the live pending label. A sparse child update or removal can change that state even when the parent itself did not change. The extra identifiers are private to the packed bridge copy. No Blood SDK symbols, installed host or consumer snapshot changed. Other platform readers and physical displays remain unverified.
