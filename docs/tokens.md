# Theme tokens

## Inventory

**Measured by source inspection on 2026-12-27**, before migration. The gallery, buttons, checkboxes, field, chooser, notices, switches, navigation, chart and dialogs repeated the following values. Distances and font sizes are logical points. View-specific dimensions such as a slider's travel, canvas strokes, hit targets, sidebar width and wrapping breakpoints have separate geometry contracts.

| Family | Existing defaults | Where the defaults matter |
| --- | --- | --- |
| Type | Caption 11, body 12, label 13, title 14, heading 15, display 16 | Section labels, buttons and fields, settings, window title and chart values, dialogs, example heading |
| Spacing | Seam 1, mini 2, tight 3, stack 4, row 5, related 6, icon 7, inline gap 8, inset 9, group 10, block 12, panel 16 | Segments, field stacks, paired labels, compact and regular padding, adjacent actions, code blocks and dialog content |
| Corners | Mark 1, stripe 2, row 3, control 4, panel 5, code 6, dialog 8 | Toggle underline, notice stripe, list rows, buttons and editors, cards, gallery examples and modal panels |
| Elevation | Flat cards and dialogs with zero shadow. Modal black scrim at 52% opacity | Inline cards, expanded options and focus trap panels |
| Interaction | 1 point borders, 6% foreground on filled hover, 12% accent on selected actions, 7% tone on notices | Buttons, navigation, toggles, fields and alerts |
| State colors | Hover, focus, muted disabled text, selected text, accent and paired foregrounds already come from the palette | Keep custom palette colors in effect when a token group changes |

Before the [density pass](density.md), regular segments used 10 points horizontally and 3 vertically. Compact segments used 7 and 2. The working tree now centers their labels in the full control height.

## Scope and inheritance

[Tokens](../plasma/tokens.blood) travel with a `Palette`. A default palette, a literal with custom colors and every palette resolved from `Theme` all pick up the original measurements. To change a subtree, copy the parent's token value, edit only the relevant fields and pass the derived palette to its controls.

```blood
let t = p.tokens.clone()
t.type_scale.body = 13.0
t.space.inline_gap = 10.0
t.corners.control = 8.0
t.elevation.card = plasma.Shadow { blur: 8.0, dy: 2.0, alpha: 0.18 }
t.interaction.stroke = 2.0
let local = p.with_tokens(t)
plasma.button(mut v,"apply","Apply",.Normal,local,.Apply)
```

Start from `local.tokens` to nest another override. Starting from `plasma.Tokens {}` resets the metrics. Resolving a new palette from `Theme` also starts with default tokens. Pass the existing tokens to `with_tokens` again when changing modes. Tokens are application style values and the preference codec only stores mode, accent and density. Use finite, nonnegative sizes, positive type sizes, a visible stroke and mix amounts from zero through one. A shadow may have a signed vertical offset. Callers own contrast and available space for custom values.

**Measured** with the [scope tests](../examples/gallery/tokens_tests.blood). The initial gallery suite passed all 79 tests, including raw palettes and nested child and sibling values across all four requested modes and both densities. Applying shadow tokens preserved the radius and input blocking on an existing Blood style.

## Interactive comparison

Open **Appearance → Tokens**. Use Left and Right on **Inherit**, **Square** and **Soft**. Only the Local card changes. Tab moves from the preset controls into Mute, Solo and Clear. Space toggles each active control. Arm is disabled and skipped. Each card keeps its own selection. Clear affects one card. Reset inside Tokens restores the inherited style and starting samples without overwriting the saved appearance. Toggle Tokens again to return to preferences.

The [comparison](../examples/gallery/tokens.blood) uses the same shared controls in both rows. Square tightens the gaps and removes rounding. Soft raises the card, increases body type, spacing and radii, and reduces the selected tint. Both overrides thicken the interactive outline. The code excerpt highlights the spacing and corner changes.

**Measured** with [gallery tests](../examples/gallery/tokens_tests.blood) at widths 480 and 820 and height 470. Every preset retained visible focus and selected semantics in both densities and all three resolved palettes. The tests inspected actual button type size, radius, stroke, gap, card shadow, disabled state, code bounds and sibling geometry. The [color checks](../examples/gallery/state_tests.blood) use the same fill functions as the controls, with a minimum text ratio of 4.5 and a minimum focus ratio of 3 across all five accents. These checks cover the supplied palettes and examples.

**Measured** with an external AT-SPI client and synthetic X11 input. The [private test](../scripts/native/theme/check.py) verified selected and checked states, disabled Arm, Tab order, scope isolation, resize with focus, reset and persistence. It used a private home, session bus, registry and Xvfb at 1280 × 1024, 96 dpi and 1×. This verifies the opt-in Linux bridge. It does not test speech output or physical hardware.

### Private captures

| View | Dark | Light |
| --- | --- | --- |
| Before changes | [Appearance](screenshots/tokens/before-dark.png) | [Appearance](screenshots/tokens/before-light.png) |
| After changes | [Appearance](screenshots/tokens/after-dark.png) | [Appearance](screenshots/tokens/after-light.png) |
| Token example | [Soft at regular density](screenshots/tokens/dark.png) | [Square at compact density](screenshots/tokens/light.png) |
| Resized with focus | [Regular](screenshots/tokens/narrow-dark.png) | [Compact](screenshots/tokens/narrow-light.png) |

**Measured** in 820 × 486 captures. The token migration alone produced byte-identical Appearance and embedded overlay PNGs in both themes. After adding the Tokens control the Appearance differences were confined to its 61 × 28 header rectangle. The embedded overlay images still matched byte for byte. The resized captures, including [high contrast](screenshots/tokens/narrow-contrast.png), use 480 × 470. The private token example registered zero presentations, zero failed presents and zero intercepted heap calls over a settled three seconds in each of dark, light and high contrast. Each sample had one timed poll return.

## Release measurements

**Measured on 2026-12-27.** The private Xvfb [release probe](../scripts/native/theme/check.py) compared the working tree before tokens (SHA-256 prefix `637562d49405`) to the finished gallery (`c3109f493bc4`). The plain executable grew from 1,604,048 to 1,620,432 bytes. The intermediate build with tokenized controls and the original gallery UI was 1,604,048 bytes. The optional accessible example grew from 1,620,496 to 1,628,688 bytes. Sizes exclude shared libraries.

The [native samples](tokens-performance.csv) use three alternating pairs of 820 × 486 gallery processes and three more running System with a private portal. Startup ends at the first successful presentation observed by the driver polling every millisecond. The portal may respond later. Idle samples start after 1.2 seconds and a color check. Medians are over three five-second intervals per condition. CPU is a share of one core for the whole process. RSS includes rendering support.

| Gallery | First observed presentation | Idle CPU | RSS | Idle presentations | Intercepted idle allocations |
| --- | ---: | ---: | ---: | ---: | ---: |
| Before | 534.830 ms | 0.00443% | 231,088 KiB | 0 | 0 |
| After | 537.787 ms | 0.00430% | 231,168 KiB | 0 | 0 |
| After following System | 549.078 ms | 0.00548% | 232,092 KiB | 0 | 0 |

**Measured** across all nine intervals. Each recorded three timed poll returns and no presentation failures. A first presentation took 2.957 ms longer at the median and RSS rose 80 KiB. Both shifts were within the variation between launches. During 20 manual light and dark changes per process, both builds recorded 20 presentations and 2,438 intercepted malloc, calloc or realloc requests for 533,664 bytes in every run. Median process CPU per change went from 10,150.94 to 10,108.62 µs, including native input, saving preferences and presentation. The small sample does not establish a speedup. The [interposer](../scripts/native/idle/count.c) tracks glibc calls across all child threads. There is no direct measurement of GPU latency or a physical display.

**Measured** with the [headless probe](../scripts/native/theme.blood) at 820 × 486, using a fake shell and outline text. Five runs of the sequence before, after, after, before produced [ten samples per build and density](tokens-updates.csv). Each sample warmed 20 updates and timed 1,000. Appearance alternates dark and light readings and checks duplicate suppression. The separate comparison cycles Inherit, Square and Soft. The table reports the median of each block's mean update time. All 60,000 measured changes used zero Blood heap allocations and zero bytes. This excludes native window, portal, storage and GPU work.

| Scene | Regular | Compact |
| --- | ---: | ---: |
| Appearance before | 88.2025 µs | 87.8105 µs |
| Appearance after | 89.733 µs | 89.614 µs |
| Changing a local preset | 56.746 µs | 56.622 µs |

**Measured separately.** The main comparison added 1.5305 µs per regular Appearance change and 1.8035 µs per compact change. To isolate the gallery entry, a temporary build omitted only the Tokens toggle and adjacent spacer. Using the same ten-block protocol, restoring those two declarations moved the regular median from 89.887 to 91.4535 µs and compact from 89.9895 to 92.6425 µs. Both versions used zero Blood allocations in those additional 40,000 updates. The CSV labels this separate experiment `omitted` and `opener`. **Inferred** the added header accounts for a substantial part of the change. The two experiments have different baselines and do not establish the exact cost of passing tokens.

## Repeat locally

Use the [Linux setup](../README.md#linux-prerequisites) and [accessibility prerequisites](semantics.md#repeat-locally), including PyGObject and Pillow. Keep a copy of the prior native and headless binaries before making changes for a paired run. The binaries used here came from the local working tree. No release incorporates the new API yet.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/build accessible
flock --close "$lock" scripts/native/theme/check --tokens
flock --close "$lock" scripts/native/build theme
flock --close "$lock" build/native/theme
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --readme build/tokens/latest --seconds 3
flock --close "$lock" scripts/test-overlay
```

For a paired comparison, pass the previous plain executable to `scripts/native/theme/check` instead of `--tokens`. For the headless comparison use the same warm-up and measurement lengths in both executables. Run the original, new, new and original probes in that order five times under the same lock. The isolated opener check repeats this sequence with a temporary gallery copy omitting the two header declarations in [view.blood](../examples/gallery/view.blood). Keep the rest of the view and the probe unchanged.

## Verification

**Measured on Blood 0.0.24.** Blood check, all five lints, 80 gallery tests, both gallery release builds, the independent AT-SPI suite and the token interaction checks passed. The first lint warned about implicit copies of a 152-byte `Tokens` struct. The final implementation borrows parameters and explicitly clones the values when deriving a style. The final lints reported zero findings. The stock Linux capability probe still returned `CAP_A11Y=0`. Desktop semantics here use the opt-in bridge.

The isolated Input Overlay run passed 67 tests, built the executable and passed the offline Xvfb demo. The local package test independently verified the committed core at `4e9fd11a471a`. That revision predates these changes. The working-tree core digest from `(cd plasma && sha256sum *.blood | sha256sum)` is `2e30b59bb8a88a7aaf2efd833440b6a421d5520e4f2aef139ab29ba814b7c8f4`. Neither consumer was repinned.
