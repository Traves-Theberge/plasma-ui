# Text and font metrics

## Reproduction

**Measured with Blood 0.0.24 on Linux.** The [small fixture](../scripts/native/text/fixture.blood) declares three plain text labels in the default 20 pt face. The [native test](../scripts/native/theme/metrics.py) ran an independent AT-SPI client and captured [dark](screenshots/text/fixture-dark.png) and [light](screenshots/text/fixture-light.png) windows at 480 × 210, 96 dpi, 1× on private Xvfb. All three names reached the client intact.

The [probe](../scripts/native/text/probe.c) calls the pinned SDK's width function and the actual internal shaping function used by the Linux renderer. Both resolved Noto Sans for the primary **and** reserve face on this host. The results in logical points were the same at backing scales 1× and 2×.

| Logical string | Measured width | Shaped advance | Missing glyphs | Visual Latin order | AT-SPI bounds at 1× |
| --- | ---: | ---: | ---: | --- | --- |
| Launch 🚀 | 85.578 | 85.578 | 1 | Launch | 86 × 28 |
| קיצורים · Shortcuts | 189.438 | 189.438 | 7 | stuctrohS | 189 × 28 |
| Shortcuts | 89.672 | 89.672 | 0 | Shortcuts | 90 × 28 |

The numeric agreement hid two defects. The rocket was a missing-glyph box. The mixed line reversed the English word and lost all Hebrew glyphs. The bounds are integer window coordinates returned by the bridge. The probe records advances, not ink extents.

## Host boundary

**Measured by source inspection.** At Blood revision `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`, `pkg/ui/linux/text_linux.c` lines 483–504 and `wgpu_linux.c` lines 2588–2605 shape the whole string in one HarfBuzz buffer with guessed properties. Both paths retry a missing glyph by scalar lookup in one alternate face. Neither analyzes the bidirectional runs of a paragraph or searches for another font that covers the whole grapheme. A single registered replacement face cannot correct run order.

A general fix for native fields belongs in Blood's shared shaping and measurement paths. It must preserve selection, composition and caret positions. Plasma can own a separate prepared static label with a single layout for metrics and rendering, preserving its complete logical text in Blood's accessibility tree. This leaves editable text and all unmodified `View.text` calls on the stock host. The SDK checkout and consumer snapshots stay untouched.

## Prepared labels

The opt-in [plasma.typeset package](../linux/typeset) is a separate Linux dependency used by the gallery. The [layout function](../linux/typeset/layout.c) uses Pango for script and font selection, bidirectional ordering and line breaking. Cairo paints the same fitted layout. Bounds include ink overhang and the logical line box. If necessary, the function shortens the last line at cursor boundaries and shapes the retained prefix with an ellipsis. The limit spans explicit paragraphs. A label narrower than the ellipsis returns an error.

The [Blood API](../linux/typeset/text.blood) keeps one window-owned texture and an optional set of logical metrics per prepared label. The view uses a fixed-size Text node with the original UTF-8 string, skips redundant host measurement and makes the host ink transparent. Blood's Linux text renderer skips zero-alpha runs. The node's image carries the visible glyphs. This preserves one logical label with the actual visual bounds. The integration depends on Blood 0.0.24's `View.decl.images` and `ui.engine.ImageAt` representation.

**Measured.** All 97 gallery tests passed. [Boundary tests](../examples/gallery/typography_tests.blood) compare 48 combinations of width, line count and sample text against Blood's grapheme iterator, covering combining accents, flags, skin tones and joined emoji. They also cover 1×, 1.5× and 2× backing scales, explicit line breaks, invalid sizes and reset. The [native resource check](../scripts/native/typebench.blood) confirmed identical measured and uploaded metrics for the three samples at all three scales, zero unknown glyphs, rejection of cross-window reuse, safe cleanup, and preservation of the prior label after a width failure. These checks exercise the installed fonts on this host. They cannot guarantee glyph coverage on another machine.

## Private gallery checks

Open **Text field → Typography**. Use Left or Right in the size control, Tab to Two lines and Space to switch line limits. Reset restores 100% and two lines independently of the editable source name. The [gallery implementation](../examples/gallery/typography.blood) prepares on the UI thread before the scene step and releases resources on exit. A draw callback during input processing never performs an upload.

**Measured in private Xvfb.** The [reader driver](../scripts/native/theme/metrics.py) found one label per sample at each scale and checked its bounds against the reported dimensions. At 100% the rocket line measured 97 × 28 pt, and the bilingual heading measured 163 × 28 pt. Inspection of the [captures](screenshots/README.md#text-and-font-metrics) confirmed a color rocket, readable Hebrew and the English word in forward order. The fixed test host provided both fonts. At 150% in a 480 × 470 window the rocket line measured 149 × 42 pt and the mixed line 247 × 42 pt. The paragraph shrank from 60 to 30 pt high as the line limit fell from two to one. The client still read the entire paragraph including the decomposed accent and joined emoji. Text size changed while the backing scale stayed 1×.

The measurement used dark Regular and light Compact on a private 1280 × 1024 display at 96 dpi. Both exposed the original Required hint next to Typography, retained keyboard focus across resize, restored the original size on reset and reopened the demonstration after releasing resources. Each three-second idle interval recorded zero presents, zero failures, one poll timeout and zero intercepted heap requests. At the original size the plain field remains available by turning Typography off. An independent reader regression initially stopped at Typography after Reset. The [native input sequence](../scripts/native/drive.c) and [AT-SPI assertion](../scripts/native/atspi/client.py) now check that stop and the following entry, including the original selection, validation and announcement checks.

**Measured.** The [raster ABI test](../scripts/native/text/raster.c) passed in a release build and with AddressSanitizer and UndefinedBehaviorSanitizer. Leak detection was disabled in the instrumented run. Five sample strings at three scales produced identical pixels in aligned and unaligned output buffers. The test also checked short buffers, sentinel bytes, alpha, malformed UTF-8, embedded NUL and invalid dimensions.

## Performance

**Measured with release builds on Blood 0.0.24.** The [probe](../scripts/native/typebench.blood) uses an actual private GPU window for uploads. The timed part invalidates the 480 × 470 gallery and steps it with a fake shell and outline text. It does not present. Five processes per case each warmed 20 updates and then ran 1,000 cached redraws or 100 line-limit changes. The table shows medians and ranges of the [five block means](text-updates.csv) in microseconds per scene update.

| Density | Cached | Toggle line limit |
| --- | ---: | ---: |
| Regular | 53.221 (50.420–124.772) | 332.238 (323.976–515.067) |
| Compact | 53.329 (51.031–95.900) | 310.090 (307.860–523.125) |

The initial probe recorded 100 Blood heap allocations for 20,000 bytes per 100 line changes. Reusing the existing label string alone left that count unchanged. Blood's `std.bytes.of_str` creates a new byte vector. The final code also reuses a UTF-8 scratch buffer and writes through the caller's pixel storage when its alignment permits. Across 10,000 cached redraws and 1,000 line-limit changes the final Blood heap deltas were zero calls and zero bytes. A new string, scratch growth and standalone measurement can still allocate. The timings varied substantially across processes, so the raw data retain all samples.

### Native process costs

The [native harness](../scripts/native/theme/check.py) compared the previous Localization binary with the updated gallery on the ordinary source field. Three alternating pairs typed and removed `x` ten times per process after warm-up. Three further runs switched the line limit 20 times with the prepared text visible. The probe waited for the expected pixels after each key. Startup ends at the first successful present on Appearance. RSS and CPU come from the gallery process during a five-second idle interval after opening the relevant example. Costs per operation include input, layout, rendering and presentation. The [native counter](../scripts/native/idle/count.c) intercepts successful nonempty malloc, calloc and realloc requests across the process. This includes the host libraries. It does not measure GPU memory, input-to-photon latency or physical scanout.

**Measured medians, three runs per column.** The [raw data](text-performance.csv) include the initial implementation, the buffer reuse change and the final pass with the required-field hint restored. Before and after refer to the same source field. The last column is the new example, with a different interaction.

| Measurement | Original field page | Current field page | Typography line switch |
| --- | ---: | ---: | ---: |
| Launch to first present | 1,100.040 ms | 2,196.326 ms | 607.083 ms |
| Resident memory | 232,080 KiB | 234,604 KiB | 244,556 KiB |
| Idle CPU, one core | 0.02475% | 0.02930% | 0.02425% |
| Idle presentations per second | 0 | 0 | 0 |
| Idle heap requests | 0 | 0 | 0 |
| Process CPU per operation | 11,854.11 µs | 12,210.77 µs | 11,081.36 µs |
| Intercepted requests per 20 operations | 2,413 | 2,413 | 6,908 |
| Requested bytes per 20 operations | 503,344 | 503,440 | 1,599,490 |

Every 20-operation block presented 20 frames. No presentation failed. The first implementation requested 3,021,890 bytes and 6,928 allocations per 20 line switches. The revised path saved 1,422,400 requested bytes per block, or 47.1%. It renders into the existing upload buffer when possible. Native shaping, buffers and presentation still incur costs. Use this API for labels that can retain their layout between changes.

**Measured variation.** The last set of three pairs included a 9,246.110 ms launch of the original binary and a 4,442.621 ms launch of the updated binary. Both were slow relative to earlier runs. The updated field page used 356.66 µs more CPU per edit at the median. Per-run values overlapped. It now draws a Typography toggle alongside the original Required hint. These samples cannot separate that extra work from system variation.

**Measured footprint.** The plain gallery grew from 1,669,584 to 1,690,064 bytes. The accessible build grew from 1,681,936 to 1,702,416 bytes. The ordinary field page's median RSS increased by 2,524 KiB. Opening the Typography example used another 9,952 KiB in the median. **Inferred.** The first difference is consistent with the new dynamic dependencies. The second includes font and texture setup. RSS includes shared pages and cannot attribute either change exactly. The core library's source digest is unchanged. These figures apply to the gallery that opted into the extension.

### Launch time

The first three field pairs gave 531.739 and 543.676 ms. After buffer reuse the medians were 542.857 and 849.426 ms. The same reference executable varied from 505.736 to 976.328 ms in that round. To check that spread, the [separate launch probe](../scripts/native/theme/metrics.py) reversed order on alternate pairs, after one untimed warm-up of each executable. It measured launch to first successful present on Appearance with the same one-millisecond polling loop, before the required-field caption was restored.

**Measured.** The [ten additional pairs](text-startup.csv) gave 519.672 ms before (471.178–977.818) and 508.503 ms after (495.065–832.173). Within pairs the median change was +5.995 ms. Five pairs got slower and five got faster. The same [ten-pair check on the final build](text-startup-final.csv) measured 723.155 ms before (529.997–889.418) and 784.753 ms after (534.740–1,004.882). The median paired increase was 37.107 ms. Six launches were slower and four faster.

**Inferred.** The final sample suggests a startup cost. The magnitude remains uncertain given the differences between pairs and between runs. The updated gallery links PangoCairo at launch and creates its first prepared layouts only after Typography opens. Isolate loader and first-present work under stable load before drawing a conclusion about the cause. The resident memory increase was more consistent.

## Repeat locally

Follow the [Linux prerequisites](../README.md#linux-prerequisites) and [bridge setup](semantics.md#repeat-locally). Use a local SDK checkout matching the lockfile. The rocket and mixed-script tests need fonts covering emoji and Hebrew. The gallery uses stock Blood plus a separate [Linux label package](api.md#prepared-linux-text). No SDK sources are modified.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" scripts/native/text/probe
flock --close "$lock" ./run.sh --test
for name in plain accessible text-fixture typebench; do
    flock --close "$lock" scripts/native/build "$name"
done
flock --close "$lock" scripts/native/theme/check --text-fixture
flock --close "$lock" scripts/native/theme/check --text
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" scripts/native/text/bench
```

Save the previous plain and accessible binaries before rebuilding. Under the same lock, pass the previous accessible binary after `--text` to capture the baseline page. Run `scripts/native/theme/check --text-cost` and `scripts/native/theme/check --text-startup` with the previous plain binary as the final argument. Run the bench five times for a matching update series.

## Verification

**Measured on Blood 0.0.24.** The workspace check and all six lints passed with zero findings. The gallery passed all 97 tests. Both native releases, the private reader, keyboard and color checks, and the label resource probe passed. The core package remains unchanged from the Localization pass. Neither consumer was edited or repinned.

The local working-tree consumer passed all 67 tests and its private offline demo. A separate `scripts/test-package HEAD --native` run verified the frozen Git dependency, compiled the gallery and checked running, stopped and idle states at the earlier commit `4e9fd11a471a`. That commit predates `plasma.typeset`. The optional package was built from this workspace. It has no verified Git pin yet.

The stock Linux field still needs the [host fix](#host-boundary). Neither IME composition nor mixed-direction editing was repaired by the static-label API. No real display, physical GPU latency or automatic desktop font scaling claim follows from the private window tests.
