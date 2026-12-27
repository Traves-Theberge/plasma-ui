"""Add identical timed actions to private copies of the two gallery hosts."""
import sys
from pathlib import Path

p = Path(sys.argv[1])
src = p.read_text()
old = 'let schedule = plasma.WindowSchedule.new()' not in src
assert src.count('        loop {\n') == 1
src = src.replace('provide { plasma.typeset.Host,', 'provide { std.sys.Host, plasma.typeset.Host,')
src = src.replace('        loop {\n', '''        state.update(.Page(OVERLAY))
        let phase = 0u64
        let until = std.perf.now_ns()+1_000_000_000
        loop {
            let timestamp = std.perf.now_ns()
            if timestamp >= until {
                phase += 1
                until = timestamp+5_000_000_000
                if phase == 2 {
                    state.update(.ToggleDemo)
                    DIRTY
                }
                if phase == 3 {
                    window.set_visible(false)
                    HIDE
                }
                if phase == 4 {
                    state.update(.ToggleDemo)
                    DIRTY
                    window.set_visible(true)
                    SHOW
                }
                if phase == 5 { break }
                std.sys.Stdio.eprintln("phase ${phase} ticks ${state.ticks}")
            }
'''.replace('DIRTY', 'scene.invalidate()' if old else 'schedule.invalidate()')
   .replace('HIDE', '' if old else 'schedule.set_visible(false)')
   .replace('SHOW', '' if old else 'schedule.set_visible(true)'))
marker = '            if !window.poll_inputs_with(wait,'
assert src.count(marker) == 1
src = src.replace(marker, '''            let limit = ui.Wakeup.At { deadline_ns: until }
            wait = limit.wait_ms(std.perf.now_ns(),wait)
''' + marker)
p.write_text(src)
