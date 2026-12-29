# Checks for menus, agent steps, results and prompts

These checks cover [menus](api.md#menu), [agent steps](agent-steps.md), [results](results.md) and [prompts](prompt.md).

## Windows

**Measured on 2026-12-28.** All 19 pages behind More passed in dark, light and high contrast. That is 57 private Xvfb windows. The Menus page passed in the same three themes. Each window covers regular and compact density at 820 × 486 and 480 × 470. The drivers ([more](../scripts/native/theme/more.py), [menus](../scripts/native/theme/menus.py)) use real key and pointer events and read names and states through the Linux accessibility bridge. There are [216 captures](screenshots/README.md#agent-examples).

## Speech

**Measured with Orca in one dark regular window per page.** These are synthesis commands. Physical playback was not monitored.

| Example | Spoken |
| --- | --- |
| Menus | “Save button.” “More ways to save button.” “Save as copy button. 1 of 3.” |
| Agent Steps | “Build, failed, 2 of 2.” “Approve Save draft button.” “Save draft button. Approved.” |
| Results | “set_gain, mix.blood:14:8, 1 of 2.” “Failed with exit code 1, Check gain, 4 of 6.” |
| Prompt | “Message entry.” “Fern · Mosswell · Selected button.” “[1] button. Mix log.” |

Orca also read a submenu and the context menu opened with Shift+F10.

## Cost

**Measured on Linux.** Redraw times are the median of three runs of 1,200 updates without a display. Idle is process CPU time over one 3-second sample per theme.

| Example | Median µs per redraw | Allocations per redraw | Idle ms, dark | Idle ms, light | Idle ms, contrast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Agent Steps | 73.673 | 0 | 0.341 | 0.279 | 0.315 |
| Results | 51.830 | 0 | 0.426 | 0.342 | 0.397 |
| Prompt | 53.535 | 0 | 0.417 | 0.412 | 0.385 |
| Menus | not measured | not measured | 0.337 | 0.351 | 0.342 |

No example drew a frame or allocated while idle. The plain gallery executable grew from 2,890,256 bytes at `be4b0c2` to 3,004,944, one build each.

## Reproduce

Run these under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check` with `--more`, `--more-speech`, `--menus` and `--menus-speech`. For the timings run `scripts/native/build more` and execute `build/native/more` three times.

## Compatibility

The working tree passed `blood check`, both lints and all 507 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. Windows was not checked.
