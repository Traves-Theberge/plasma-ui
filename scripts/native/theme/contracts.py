"""Run a named interaction on the reader and replay it against the plain window."""
import ctypes
from dataclasses import dataclass
import json
from pathlib import Path
import time

from gi.repository import Atspi, GLib
from budgets import Sample, budget


@dataclass(frozen=True)
class Control:
    page: str
    label: str
    key: str = "space"
    role: Atspi.Role = Atspi.Role.CHECK_BOX
    initially_checked: bool = True
    disabled_peer: str = ""


cases = (Control("Checkbox", "Hidden files", disabled_peer="Protected files"),
         Control("Switch", "Keyboard"))
box = (0, 0, 820, 486)
edits = 8


def observe(h, proc, stats, action):
    clock = ctypes.c_int()
    assert ctypes.CDLL(None).clock_getcpuclockid(proc.pid, ctypes.byref(clock)) == 0

    def read():
        return time.monotonic_ns(), time.clock_gettime_ns(clock.value), *stats()

    start = read()
    action()
    return Sample(*(b-a for a, b in zip(start, read())))


def node(h, root, name, role):
    def matches():
        try:
            return [n for n in h.tree(root) if n.get_role() == role and n.get_name() == name]
        except GLib.GError as gone:
            # A redraw can remove a node during the walk, so walk again.
            if 'does not exist' not in str(gone):
                raise
            return []

    hits = h.until(matches, name)
    assert len(hits) == 1, (name, role, len(hits))
    return hits[0]


def target(h, root, label, role, enabled=True):
    item = node(h, root, label, role)
    assert item.get_state_set().contains(Atspi.StateType.ENABLED) == enabled, label
    r = Atspi.Component.get_extents(item, Atspi.CoordType.WINDOW)
    assert 0 <= r.x < r.x+r.width <= box[2] and 0 <= r.y < r.y+r.height <= box[3], label
    return r.x+r.width//2, r.y+r.height//2


def check_state(h, root, case, value):
    item = node(h, root, case.label, case.role)
    states = item.get_state_set()
    assert states.contains(Atspi.StateType.CHECKED) == value, (case, value)
    assert states.contains(Atspi.StateType.FOCUSED), case
    assert sum(n.get_state_set().contains(Atspi.StateType.FOCUSED) for n in h.tree(root)) == 1, case


def exercise(h, root, case, points):
    # Resolve by role and name once. Replay identical pointer input on the
    # unbridged host. Never query the reader inside the performance sample.
    def click(name, role, enabled=True):
        if root is not None:
            points[name] = target(h, root, name, role, enabled)
        h.control(*points[name])

    click(case.page, Atspi.Role.PUSH_BUTTON)
    if case.disabled_peer:
        click(case.disabled_peer, case.role, False)
    click(case.label, case.role)
    if root is not None:
        check_state(h, root, case, not case.initially_checked)
    clicked = h.grab(box)
    h.control(case.key)
    if root is not None:
        check_state(h, root, case, case.initially_checked)
    restored = h.grab(box)
    # Keyboard focus decoration can differ from the pointer state. Warm
    # both keyed frames independently and compare like inputs across hosts.
    h.control(case.key)
    if root is not None:
        check_state(h, root, case, not case.initially_checked)
    pressed = h.grab(box)
    h.control(case.key)
    assert h.grab(box).tobytes() == restored.tobytes(), case
    assert pressed.tobytes() != restored.tobytes(), case
    return pressed, restored, clicked


def trial(h, case, theme, code, color, run, screenshots):
    points = {}
    reference = None
    for exe in (h.reader, h.plain):
        h.path.parent.mkdir(parents=True, exist_ok=True)
        h.path.write_text(f"{code}\n")
        with h.launch(exe) as (proc, stats, startup):
            h.expect(color)
            assert stats()[4] and stats()[5], "allocation probe inactive at startup"
            root = h.until(h.app, "reader") if exe == h.reader else None
            pressed, restored, clicked = exercise(h, root, case, points)
            pictures = (pressed.tobytes(), restored.tobytes(), clicked.tobytes())
            if root is not None:
                reference = pictures
            else:
                assert pictures == reference, (case, theme, "host mismatch")
            h.drain(.5)
            idle = observe(h, proc, stats, lambda: time.sleep(3))

            def toggle():
                for i in range(edits):
                    h.control(case.key)
                    assert h.grab(box).tobytes() == pictures[i % 2], (case, i, "stale frame")

            active = observe(h, proc, stats, toggle)
            budget(idle, active, edits)
            if root is not None:
                check_state(h, root, case, case.initially_checked)
            elif screenshots:
                restored.save(screenshots/f"{case.page.lower()}-{theme}.png")
            rss = int((Path("/proc")/str(proc.pid)/"status").read_text().split("VmRSS:")[1].split()[0])
            print(json.dumps(dict(run=run, control=case.page, theme=theme, host=exe.name,
                startup_ms=round(startup, 3), rss_kib=rss, idle_ms=round(idle.elapsed_ns/1e6, 3),
                idle_cpu_pct=round(100*idle.process_ns/idle.elapsed_ns, 5), idle_presents=idle.presents,
                idle_wakes=idle.wakes, idle_allocs=idle.allocs, edits=edits, presents=active.presents,
                cpu_us=round(active.process_ns/edits/1e3, 2), present_us=round(active.present_ns/edits/1e3, 2),
                allocs=active.allocs, alloc_bytes=active.alloc_bytes)))
        if root is not None:
            h.until(lambda: not h.app(), "reader close")


def verify(h, run):
    screenshots = h.out.parent/"contracts" if run == 1 else None
    if screenshots:
        screenshots.mkdir(exist_ok=True)
    Atspi.init()
    try:
        for case in cases:
            for name, code, color in [("dark", 1000, h.dark), ("light", 1101, h.light)]:
                trial(h, case, name, code, color, run, screenshots)
    finally:
        Atspi.exit()
