# Checks for settings, carousels, questionnaires and grid layouts

These checks cover [settings pages](settings-page.md), [carousels](carousel.md), [questionnaires](questionnaire.md) and [grid layouts](grid-layout.md).

## Windows

**Measured on 2026-12-29.** All 24 pages behind More passed in dark, light and high contrast. That is 72 private Xvfb windows. Each window covers regular and compact density at 820 × 486 and 480 × 470. The [driver](../scripts/native/theme/more.py) uses real key and pointer events and reads names and states through the Linux accessibility bridge. There are [180 captures](screenshots/README.md#settings-forms-and-layouts) of the four new pages. The narrow Grid Layout windows capture only the resting board. The Menus page was not rerun.

One earlier Carousel window failed when a node disappeared while the driver was reading the accessibility tree. The driver now reads the tree again, for up to 8 seconds, and still fails if the control never appears.

## Speech

**Measured with Orca in one dark regular window per page.** These are synthesis commands. Physical playback was not monitored.

| Example | Spoken |
| --- | --- |
| Settings | “Sounds check box checked. Play a sound for new messages.” “Reset Sounds button.” |
| Carousel | “Next slide button.” “Mixer, slide 2 of 4” |
| Questionnaire | “WAV not selected radio button.” “Choose one answer.” |
| Grid Layout | “Move Tempo button.” “Tempo, column 3, row 2, 1 wide, 1 tall” |

## Cost

**Measured on Linux.** Redraw times are the median of three runs of 1,200 updates without a display. Idle is process CPU time over one 3-second sample per theme.

| Example | Median µs per redraw | Allocations per redraw | Idle ms, dark | Idle ms, light | Idle ms, contrast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Settings | 111.794 | 0 | 0.300 | 0.247 | 0.244 |
| Carousel | 77.058 | 0 | 0.225 | 0.225 | 0.254 |
| Questionnaire | 80.056 | 0 | 0.596 | 0.582 | 0.636 |
| Grid Layout | 91.471 | 0 | 0.550 | 0.550 | 0.657 |

The redraw times are inflated because other programs were using the processor heavily (load average 79–86). Prompt measured 84.809 µs in the same runs, against 53.535 µs in the [earlier checks](agent-checks.md#cost). Compare these examples with each other, not with earlier tables.

No example drew a frame or allocated while idle. The plain gallery executable grew from 3,021,328 bytes at `cc07c47` to 3,123,728, one build each.

## Reproduce

Run these under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check` with `--more` and `--more-speech`. For the timings run `scripts/native/build more` and execute `build/native/more` three times.

## Compatibility

The working tree passed `blood check`, both lints and all 541 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. Windows was not checked.
