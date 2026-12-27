# Density

## Baseline

**Measured on 2026-12-27** with Blood 0.0.24. The [private AT-SPI runner](../scripts/native/theme/density.py) read the actual exported rectangles in the gallery before the change. Regular used dark mode and Compact used light mode. The app was 820 × 486 at 1×. Units below are logical points. A segment's measurement covers the clickable option, excluding surrounding decoration.

| Control | Regular before | Compact before |
| --- | ---: | ---: |
| Reset, Add item and Filter components | 27 | 24 |
| Theme and density options | 23 | 21 |
| Color swatches | 20 | 20 |
| Source name editor | 30 | 26 |
| Select all and disabled Protected files | 28 | 28 |

**Measured in source.** Navigation buttons used 29 and 25. Sliders and toggles used 28 and 24. Switches with text details already supported wrapping and a 48 or 42 point default minimum. The short setting helper always requested 42 points. The checkbox painted its label directly on a single-line button, giving a long label no way to enlarge its target. The height of an open picker option depended on text metrics plus 6 or 4 points of vertical padding on each side. The 8 point slider end inset, 14 point switch knob, 16 point checkbox glyph and 20 point color disc are visual geometry independent of the input target.

## Shared measurements

[Palette.metrics()](../plasma/density.blood) derives a small value from the current density and spacing tokens. The parent can use the same gap and height as a child without another lookup or subscription. All library density branches for control geometry now live there.

| Metric | Regular | Compact | Use |
| --- | ---: | ---: | --- |
| `control` | 28 | 24 | Button, toggle, checkbox, navigation, switch without a detail, text editor, filter and segmented target. Minimum for wrapping rows. Slider cross axis. |
| `detail` | 48 | 42 | Switch with a description |
| `chart` | 48 | 32 | Activity plot |
| `gap` | 8 | 6 | Adjacent actions, checkbox label and field inset |
| `stack` | 4 | 3 | Gap between a label, editor and note |
| `inset` | 9 | 6 | Notice padding |
| `action_pad` | 10 | 7 | Horizontal button, segment and toggle padding |
| `row_pad` | 3 | 2 | Vertical checkbox and switch padding |
| `list_pad` | 5 | 3 | Vertical picker text padding |
| `panel_gap` | 6 | 5 | Modal content gap |

These are the shipped values in logical points. The spacing entries inherit the [scope's tokens](tokens.md). A control's content can require more space. Fixed action widths remain caller-owned. A positive finite button height takes precedence with a 24 point floor. A switch's requested height is a minimum, subject to a 24 point floor without details and 42 with details. Slider length and bar dimensions remain independent.

Blood 0.0.24's `View.button_box` has no minimum width argument. For content-sized buttons the library sets the last emitted declaration's `min_w`, the same constraint used for a Blood box. The [short-label test](../examples/gallery/density_tests.blood) exercises one-character options and both ends of their clickable bounds. This compatibility detail needs checking on SDK updates. Short action labels remain single-line. Use wrapping checkbox, switch or picker rows for long copy.

The checkbox now has one semantic control over a decorative row. Its visible label wraps beside the glyph. Field labels, help and errors measure against the available width. [Scene checks](../examples/gallery/density_tests.blood) covered both densities and three palettes in a 190 point form. They verified wrap, neighboring controls, clicks on the final line, disabled state, error text, tab order and focus after resizing the editor. The existing slider alignment checks still verify the travel and level bar endpoints.

## Keyboard and assistive bounds

**Measured after the change.** The external client reported 28 points for all regular controls in the baseline table and 24 in compact mode, with the exception of the swatches. Each swatch now reserves a 24 × 24 target around the 20 point disc. The sidebar fits all pages by reducing row heights when necessary, down to 24 points. The header's Compact toggle is available on every component page. It changes the saved gallery preference. Appearance retains its Default and Compact segmented control.

At 480 × 470, the private reader observed the Compact toggle retaining focus through a Space activation. Select all changed from 28 to 24 in one direction and from 24 to 28 in the other. Two Tabs moved past Reset to Select all. Space and an opposite-corner click changed the selection. The disabled checkbox remained unavailable. Both directions wrote the requested density and retained the theme. During a settled three-second interval in each mode, the accessible process made zero presentations and zero intercepted heap requests. The isolation uses a private home, D-Bus session, accessibility registry and Xvfb display at 1280 × 1024, 96 dpi and 1×.

**Measured in the scene suite.** Keyboard activation preserved focus across both density changes on all 14 component pages at minimum size. The title, Compact and Reset rectangles did not overlap. On Appearance, the selected density followed the arrow key, and an edge click reached the swatch. The first geometry test compared two different coordinate spaces. In Blood 0.0.24, `pkg/ui/a11y.blood` expresses `Sem.bounds` relative to its semantic parent. `Scene.rect_of` returns window coordinates. The corrected test adds the parent origin and compares both the position and size. The independent AT-SPI suite also passed.

## Private screenshots

The [capture index](screenshots/README.md#density) includes every before and after PNG. Regular uses dark mode and Compact uses light mode. Compare the same column within each view to isolate a change. The checkbox example now has a deliberately long label. The shorter code snippet keeps the example readable at minimum width.

| View | Dark, regular | Light, compact |
| --- | --- | --- |
| Appearance | [Before](screenshots/density/before-appearance-dark.png) · [After](screenshots/density/after-appearance-dark.png) | [Before](screenshots/density/before-appearance-light.png) · [After](screenshots/density/after-appearance-light.png) |
| Checkbox | [Before](screenshots/density/before-checks-dark.png) · [After](screenshots/density/after-checks-dark.png) | [Before](screenshots/density/before-checks-light.png) · [After](screenshots/density/after-checks-light.png) |
| Minimum window | [Before](screenshots/density/before-narrow-dark.png) · [After](screenshots/density/after-narrow-dark.png) | [Before](screenshots/density/before-narrow-light.png) · [After](screenshots/density/after-narrow-light.png) |

## Release measurements

**Measured in private Xvfb on 2026-12-27.** The plain release stayed at 1,620,432 bytes. The previous SHA-256 prefix was `c3109f493bc4` and the current one is `67ca58e33cca`. The opt-in accessibility executable grew from 1,628,688 to 1,632,784 bytes. These sizes exclude shared libraries.

The [native comparison](density-performance.csv) ran three alternating pairs of plain releases and three additional sessions following a controlled desktop portal. Each process used an 820 × 486 gallery. Startup covers launch to the first successful presentation observed by the probe at millisecond intervals. It may precede portal resolution. After 1.2 seconds and a color check, the driver recorded five seconds of idle process CPU and presentations. The table reports medians. RSS includes the renderer. CPU is a percentage of one core.

| Condition | Startup | Idle CPU | RSS | Idle presentations | Intercepted idle allocations |
| --- | ---: | ---: | ---: | ---: | ---: |
| Before | 555.246 ms | 0.00451% | 231,284 KiB | 0 | 0 |
| After | 551.627 ms | 0.00478% | 231,336 KiB | 0 | 0 |
| After following System | 552.391 ms | 0.00504% | 232,064 KiB | 0 | 0 |

Each interval recorded three main-thread blocking poll returns and no failed presentation. The small sample does not establish a sustained startup or idle improvement. For native input, the same manual mode test as the [token baseline](tokens.md#release-measurements) alternated light and dark 20 times after warm-up. Median process CPU per change was 10,173.22 µs before and 10,141.68 µs after. Both builds presented 20 times and made 2,438 intercepted glibc allocation requests for 533,664 bytes per run. This includes native input, preference writes, rendering and presentation. It does not establish hardware input latency or GPU execution time.

## Density update costs

**Measured with the [headless probe](../scripts/native/density.blood)** on a 480 × 470 gallery, fake shell and outline text. Each process switched between the two densities 20 times to warm up and then 1,000 times per page. The first experiment ran five sequences of old, new, new, old. A separate experiment used the same sequence with the new build, omitting or including only its Compact toggle and adjacent spacer. Each cell reports the median across ten block means in microseconds per update. All 160,000 timed changes across [both experiments](density-updates.csv) reported zero Blood heap calls and zero bytes. No native display, GPU, portal, disk writes or audio ran in this probe.

| Page | Before | After | Separate run without toggle | Separate run with toggle |
| --- | ---: | ---: | ---: | ---: |
| Appearance | 67.161 | 67.782 | 67.007 | 66.995 |
| Checkbox | 46.097 | 49.409 | 46.242 | 48.687 |
| Switch | 42.484 | 45.550 | 42.566 | 44.646 |
| Text field | 38.211 | 42.113 | 39.090 | 41.135 |

**Inferred from the separate experiment.** The additional header control explains about 2.0 to 2.5 µs of the 3.1 to 3.9 µs increase on component pages. Appearance keeps its existing header, and its result was almost unchanged in that experiment. The header lets someone compare a component in place. Checkbox also gained a wrapping row and longer sample text. The experiments do not isolate the exact cost of every other change.

## Repeat locally

Use the [Linux prerequisites](../README.md#linux-prerequisites) and the [accessibility setup](semantics.md#repeat-locally). Run each command under the shared lock. Keep copies of your prior plain, accessible and headless builds before rebuilding to make paired measurements.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/build accessible
flock --close "$lock" scripts/native/theme/check --density
flock --close "$lock" scripts/native/build density
flock --close "$lock" build/native/density
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" scripts/test-overlay
```

Pass an earlier trusted accessible executable after `--density` for baseline geometry and captures. Pass an earlier plain release as the only argument to `scripts/native/theme/check` for the startup and idle comparison. Use the same density probe source and build mode in both headless binaries. The extra toggle comparison removes just the component header toggle and spacer in a disposable gallery copy.

## Verification

**Measured on Blood 0.0.24.** Blood check, five lints with zero findings, all 84 gallery tests, independent assistive checks, the private appearance and token regressions, all 67 isolated Input Overlay tests and the offline demo passed. The stock Linux host still reports `CAP_A11Y=0`. Native assistive measurements used the opt-in bridge.

The frozen Git package check passed on the previously committed core at `4e9fd11a471a`. These density changes are local and outside that revision. The working-tree core digest from `(cd plasma && sha256sum *.blood | sha256sum)` is `9583f7fedccc30e70819d2d57c21a55a420a68a6b44df37870a6df3a2a434d4c`. The consumer worktrees and pins were left alone.
