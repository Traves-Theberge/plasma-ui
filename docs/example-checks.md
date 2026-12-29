# Checks for the examples behind More

These checks cover [Accordion and Collapsible](accordion.md), [Range Slider](range-slider.md), [Color Picker](color-picker.md), [Rating](rating.md), [Pagination](pagination.md), [Breadcrumb](breadcrumb.md), [Stepper](stepper.md), [Scroll Area](scroll-area.md), [Scrollbar](scrollbar.md) and [Scroll Fade](scroll-fade.md). Open them from **Slider & Toggle → More**.

## Windows

**Measured on 2026-12-28.** The [240 private captures](screenshots/README.md#examples-behind-more) come from private Xvfb windows. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed. The [driver](../scripts/native/theme/more.py) uses real key and pointer events and reads names, states and values through the Linux accessibility bridge. It also checks that Back returns focus to the example's button.

## Speech

**Measured with Orca in one dark regular window.** These are synthesis commands. Physical playback was not monitored.

| Example | Spoken |
| --- | --- |
| Accordion | “Input expanded button.” Space spoke “collapsed”. |
| Range Slider | “Loop start slider 25 s 25 percent.” “Loop end slider 75 s 75 percent.” |
| Color Picker | “Color swatches button. 1 of 8, #00e5ffc0, selected.” |
| Rating | “Sound quality slider 3 of 5 60 percent.” Delete spoke “unrated”. |
| Pagination | “Page 1 button. Current page.” |
| Breadcrumb | “Library link.” “Show ancestors button.” |
| Stepper | “Room button. Complete.” “Input button. Current.” |
| Scroll Area | “Audio routes button.” |

An earlier run read the loop end as 108 percent, because each thumb reported limits narrowed by the other. Both thumbs now report the whole rail.

## Cost

**Measured on Linux with Blood 0.0.25.** Redraws use the [headless release probe](../scripts/native/more.blood) with an 820 × 486 fake shell and outline text. Each of three runs measured 1,200 redraws after warm-up. The machine had other work, with a load average of about 15 on 24 cores. Times exclude the window system, speech and GPU time. Idle CPU is one three-second sample per theme in a wide regular window.

| Example | Median µs per redraw | Allocations per redraw | Idle ms, dark | Idle ms, light | Idle ms, contrast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Accordion | 57.913 | 0 | 0.360 | 0.388 | 0.347 |
| Range Slider | 40.118 | 0 | 0.322 | 0.331 | 0.349 |
| Color Picker | 73.287 | 0 | 0.376 | 0.426 | 0.391 |
| Rating | 45.253 | 0 | 0.454 | 0.480 | 0.517 |
| Pagination | 50.531 | 0 | 0.357 | 0.436 | 0.435 |
| Breadcrumb | 44.386 | 0 | 0.362 | 0.387 | 0.357 |
| Stepper | 50.562 | 0 | 0.472 | 0.455 | 0.541 |
| Scroll Area | 73.254 | 3 | 0.553 | 0.561 | 0.514 |

No example drew a frame while idle. The accessible build made up to 66 small allocations in some idle samples. **Inferred:** these come from accessibility bus messages, because nothing was redrawn.

The three allocations for Scroll Area come from the example [mapping its messages through a scope](scroll-area.md).

The plain gallery executable grew from 2,423,312 bytes at `b7cc82d` to 2,578,960, one build each. That includes all the examples.

## Reproduce

Run these under the shared Blood lock. Build with `scripts/native/build accessible`, then run `scripts/native/theme/check --more` and `scripts/native/theme/check --more-speech`. For the timings run `scripts/native/build more` and execute `build/native/more` three times.

## Compatibility

The working tree passed `blood check`, both lints and all 440 gallery tests on Linux. The [working-tree consumer check](../scripts/test-overlay) passed the Input Overlay tests and the private offline demo. Windows was not checked.
