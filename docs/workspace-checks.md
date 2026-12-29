# Checks for the workspace, code and conversation examples

These checks cover [Status Bar](status-bar.md), [Toolbar and Menubar](toolbar.md), [Tree and File Tree](tree.md), [Virtual List and List](virtual-list.md), [Resizable](resizable.md), [Sidebar](sidebar.md), [Nav Stack](nav-stack.md), [Navigation Menu](navigation-menu.md), [Code Block](code-block.md), [Diff](diff.md), [messages](messages.md) and [Attachment](attachment.md). Open them from **Slider & Toggle → More**.

## Windows

**Measured on 2026-12-28.** All 16 pages behind More passed in dark, light and high contrast. That is 48 private Xvfb windows. Each window covers regular and compact density at 820 × 486 and 480 × 470. The [driver](../scripts/native/theme/more.py) uses real key and pointer events and reads names, states and values through the Linux accessibility bridge. The new pages have [276 captures](screenshots/README.md#workspace-examples).

## Speech

**Measured with Orca in one dark regular window.** These are synthesis commands. Physical playback was not monitored.

| Example | Spoken |
| --- | --- |
| Status Bar | “Mute mic button.” “BEACN Mic disconnected.” |
| Toolbar | “Project menus panel. File button.” “Mixer button. 1 of 2.” |
| Tree | “Microphone, level 2, 1 of 3. Live.” “Studio, level 1, 1 of 3, collapsed.” |
| Virtual List | “Tracks, track 1, 2 / 1000000.” |
| Workspace | “Tracks button. 8.” “Sources slider 76 50 percent.” |
| Navigation | “Browse button.” “Expanded.” “Browse panel. All albums button.” |
| Code & Diff | “Code copied.” “Change 2 of 2.” |
| Conversation | “Rio, new message.” “Reply complete.” |

## Cost

**Measured on Linux with Blood 0.0.25.** Redraws use the [headless release probe](../scripts/native/more.blood) with an 820 × 486 fake shell and outline text. Each of three runs measured 1,200 redraws after warm-up. The load average was about 6. Times exclude the window system, speech and GPU time. Idle CPU is one three-second sample per theme in a wide regular window.

| Example | Median µs per redraw | Allocations per redraw | Idle ms, dark | Idle ms, light | Idle ms, contrast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Status Bar | 42.304 | 0 | 0.357 | 0.368 | 0.322 |
| Toolbar | 61.659 | 0 | 0.327 | 0.313 | 0.361 |
| Tree | 79.992 | 0 | 0.725 | 0.306 | 0.584 |
| Virtual List | 49.845 | 0 | 0.532 | 0.334 | 0.356 |
| Workspace | 70.347 | 0 | 0.396 | 0.383 | 0.375 |
| Navigation | 55.347 | 0 | 0.343 | 0.358 | 0.335 |
| Code & Diff | 92.544 | 2 | 0.216 | 0.194 | 0.228 |
| Conversation | 67.861 | 0 | 0.164 | 0.143 | 0.167 |

No example drew a frame or allocated while idle. The Virtual List example holds one million rows.

The plain gallery executable grew from 2,578,960 bytes at `61ef96b` to 2,890,256, one build each. That includes all the new examples.

## Reproduce

Run these under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check --more` and `scripts/native/theme/check --more-speech`. For the timings run `scripts/native/build more` and execute `build/native/more` three times.

## Compatibility

The working tree passed `blood check`, both lints and all 486 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. Windows was not checked.
