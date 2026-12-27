# Slot

## Targeting

In Blood 0.0.24, `View.last_id()` reads the final declaration. A populated row ends with a descendant. By contrast, `on_key`, `on_click` and `describe` use the last closed node. In the matching SDK, see `pkg/ui/view.blood` at `put_id_styled`, `View.try_end`, `last_scoped_node` and `View.last_id`.

Take the declaration count before drawing and check the first new node's exclusive subtree end against the new count. This recognizes a single leaf or a single closed container in constant time, even with descendants. An empty callback has no target. Several siblings have no single owner. Neither case should edit a neighboring control. The callback owns the declarations it emits. They remain in the scene. A reference is the original Blood ID, so the parent can use the same focus and geometry APIs as the child.

The SDK replaces a click message in place but keeps the first matching focus key. Accessibility unions flag bits and uses the last nonempty plain value. See `pkg/ui/a11y.blood` and the message and key routing comments in `pkg/ui/view.blood`. Slot must fill a missing value without erasing child data, preserve child actions, support explicit composition and respect disabled state from either side.

## Scene tests

**Measured on Blood 0.0.24.** All 125 gallery tests passed. The [six Slot tests](../examples/gallery/slot_tests.blood) cover a button, a populated row, a text editor, a disabled switch, nested slots, wrong child counts and late binding after a sibling. An innermost Delete handler wins. Shift+Delete supplies a separate action. A composed press is delivered once for Enter, Space and accessibility activation. The row accepts pointer and keyboard input and adds one focus stop. Tab and Shift+Tab skip the disabled targets.

The [implementation](../plasma/slot.blood) checks key bindings and semantic marks added during the child draw. It does not scan unrelated earlier rows. The editor test began with an empty value, committed Café and deleted the leading C. The first assertion used Blood's ASCII diagnostic formatter, which printed Caf??. The matching SDK's `say_text` replaces each non-ASCII byte with a question mark. Reading the committed accessibility bytes directly verified the full UTF-8 value. This exercise uses a committed string, with no Wayland preedit claim.

The [workspace test](../examples/gallery/management_tests.blood) checks narrow layout, stable trigger IDs, disabled skipping, nested cancellation and restoration at 480 × 470 in dark, light and high contrast at both densities. [Slot](api.md#slot) has no theme, motion or timer of its own.

## Gallery verification

Search for **Slot** and select Focus management. Choose Manage beside Projects, use Shift+Tab and Return to review removal, then Escape twice. Projects retains the focus ring. Open it again and choose Disable view. Tab and Shift+Tab now skip Projects. Delete on Archive removes just Archive. Shift+Tab reaches Restore all. Space brings back the views and focuses Inbox.

The [private X11 harness](../scripts/native/theme/root.py) sends real pointer and keyboard input. An external AT-SPI client counts the original Manage buttons, checks their button role, row descriptions and disabled state, and requires a single focused node. No reader queries run inside the timing interval. See the [paired captures](screenshots/README.md#slot) for both themes.

**Measured.** On the previous and current releases the external client verified the operations above at 820 × 486, 96 dpi and 1×. The two dark Regular pairs had zero differing pixels in the first 259 rows. The two light Compact pairs had zero differing pixels in the first 217 rows. These regions include all three workspace actions and their focus rings. Changes were confined to the teaching text and example beneath them.

## Performance

### Native gallery

**Measured.** The [four observations](slot-native.csv) used a saved local Root View release and the local Slot release on Blood 0.0.24. Each process ran in a private 1280 × 1024 Xvfb display with the 820 × 486 accessibility-enabled gallery and an external AT-SPI client. One process per revision and theme. Startup ends at the first observed successful presentation. RSS was read after the keys. CPU percentages use one core as 100%.

| Revision and theme | Startup ms | RSS KiB | Idle CPU | Process µs/key | Present µs/key | Other µs/key | Native requests per batch |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Before, dark Regular | 721.188 | 238,280 | 0.01917% | 14,204.59 | 8,577.49 | 5,627.10 | 103,108 |
| After, dark Regular | 494.880 | 238,572 | 0.01885% | 12,037.59 | 8,012.51 | 4,025.08 | 103,108 |
| Before, light Compact | 770.370 | 238,644 | 0.01751% | 13,042.43 | 8,414.14 | 4,628.29 | 103,373 |
| After, light Compact | 514.617 | 238,500 | 0.01672% | 12,176.60 | 7,987.40 | 4,189.20 | 103,204 |

Each settled three-second idle sample had one poll return, zero presentations and zero intercepted allocation requests. Each active batch used Return, Shift+Tab, Return, Escape and Escape three times. All 15 keys produced one successful presentation each. The [interceptor](../scripts/native/idle/count.c) measures thread CPU inside `wgpuSurfacePresent`. Other CPU is process CPU less that time. Requests include the native renderer and reader bridge during removal and restoration of full subtrees. They count intercepted glibc malloc, calloc and realloc calls with nonzero requested sizes. They do not identify the individual callers.

The plain release remained 1,706,448 bytes. The optional reader release grew by 4,096 bytes from 1,726,992 to 1,731,088 bytes. The comparison includes the example text changes.

**Inferred.** These isolated samples show no additional idle frames or repeated background work. Single launches under varying host load cannot establish faster startup or lower active cost. No GPU duration, physical input latency, compositor timing or speech intelligibility was measured.

### Declaration cost

**Measured.** The [release probe](../scripts/native/slot.blood) built one button, one description and one Delete binding both directly and via Slot. It checked the target, node count, mark count, key owner and messages in each iteration. After 100 warmups per batch, [eight alternating pairs](slot-declarations.csv) of 100,000 declarations each used zero Blood heap allocations. Median elapsed time per declaration was 144.97 ns directly and 152.33 ns with Slot. The 7.35 ns difference uses unrounded medians. Direct batches ranged from 141.71 to 154.76 ns per declaration and Slot batches from 148.36 to 161.61 ns. This includes resetting a preallocated view and the verification logic. It excludes layout, rendering, host work and input dispatch.

**Inferred.** Slot does additional work to validate the target, inspect marks and protect existing bindings. The two ranges overlap. The observed difference is a cost for this workload, without a guarantee for other controls.

### Interaction cost

**Measured.** The [paired comparison](../scripts/native/compare-root) alternated release order across five pairs of each probe at 820 × 486 with a fake shell. Each case warmed up for 20 cycles, then timed 1,000. The [60 measured batches](slot-headless.csv) used zero Blood heap allocations across 60,000 cycles on both builds combined. Median elapsed microseconds per complete cycle follow.

| Operation | Before | With Slot |
| --- | ---: | ---: |
| Cancel nested removal | 244.520 | 229.388 |
| Disable and restore | 192.635 | 189.503 |
| Delete and restore | 111.732 | 110.754 |
| Remove and restore | 269.703 | 255.094 |
| Modal shortcuts, unchanged control | 257.756 | 253.222 |
| Inline shortcuts, unchanged control | 200.976 | 203.863 |

**Inferred.** All four workspace median times fell in this run. The two unchanged shortcut cases moved in different directions. The display text also changed. These timings do not isolate a speed improvement attributable to Slot.

## Compatibility

**Measured.** Blood check, both lints and the release gallery builds passed. The [isolated Input Overlay check](../scripts/test-overlay) passed 67 tests and the private offline demo with the local library. The [package test](../scripts/test-package) checked a fresh local Git dependency and native smoke run at 4e9fd11a. That revision predates Slot. No consumer pin was changed.

## Reproduce

Install the [native prerequisites](native.md#repeat-locally) and the [optional reader dependencies](semantics.md#linux-package-verification). Start in the Plasma repository. The before/after comparisons need saved binaries from the local Root View checkpoint. A checkout of the current Git HEAD lacks that work.

```bash
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" blood check
flock --close "$lock" blood lint plasma
flock --close "$lock" blood lint examples/gallery
flock --close "$lock" ./run.sh --test
for probe in accessible plain management focus slot
do
    flock --close "$lock" scripts/native/build "$probe"
done
flock --close "$lock" scripts/native/theme/check --slot
flock --close "$lock" build/native/slot
flock --close "$lock" scripts/test-overlay
flock --close "$lock" scripts/test-package HEAD --native
# Optional if the former binaries are available
flock --close "$lock" scripts/native/theme/check --slot "$BEFORE_DIR/accessible"
flock --close "$lock" scripts/native/compare-root "$BEFORE_DIR"
```
