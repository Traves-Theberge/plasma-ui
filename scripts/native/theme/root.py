"""Exercise a real nested surface and its return address on private X11."""
import json
from pathlib import Path
import time

from gi.repository import Atspi
from contracts import node, observe, target


def verify(h, baseline=None, *, slot=False):
    folder = h.out.parent/("slot" if slot else "root")
    folder.mkdir(exist_ok=True)
    rev = "before" if baseline else "after"
    binary = Path(baseline).resolve(strict=True) if baseline else h.reader
    Atspi.init()
    try:
        for name, code, color in [("dark", 1000, h.dark), ("light", 1101, h.light)]:
            h.path.parent.mkdir(parents=True, exist_ok=True)
            h.path.write_text(f"{code}\n")
            with h.launch(binary) as (proc, stats, startup):
                h.expect(color)
                root = h.until(h.app, "registration")

                def click(label):
                    h.control(*target(h, root, label, Atspi.Role.PUSH_BUTTON))

                def manage(label):
                    return h.until(lambda: next((n for n in h.tree(root)
                        if n.get_name() == "Manage" and n.get_description() == label), None), label)

                def focus(label):
                    item = manage(label) if label in ("Inbox", "Projects", "Archive") else node(h, root, label, Atspi.Role.PUSH_BUTTON)
                    assert item.get_state_set().contains(Atspi.StateType.FOCUSED), label
                    assert sum(n.get_state_set().contains(Atspi.StateType.FOCUSED) for n in h.tree(root)) == 1

                def capture(tag):
                    h.grab((0, 0, 820, 486)).save(folder/f"{rev}-{tag}-{name}.png")

                click("Focus management")
                rect = Atspi.Component.get_extents(manage("Projects"), Atspi.CoordType.WINDOW)
                h.control(rect.x + rect.width//2, rect.y + rect.height//2)
                focus("Close")
                assert not h.setting(root, "Manage")
                h.control("Shift+Tab")
                focus("Remove view…")
                h.control("Return")
                focus("Cancel")
                assert not h.setting(root, "Disable view")
                if not slot:
                    capture("confirm")
                h.control("Escape")
                focus("Remove view…")
                h.control("Escape")
                focus("Projects")
                capture("return")
                h.drain(.5)
                assert stats()[4] > 0 and stats()[5] > 0
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                assert not (idle.presents or idle.failures or idle.allocs or idle.alloc_bytes), idle
                assert 0 < idle.wakes <= 3, idle

                def repeat():
                    for _ in range(3):
                        for key in ("Return", "Shift+Tab", "Return", "Escape", "Escape"):
                            h.control(key)

                active = observe(h, proc, stats, repeat)
                focus("Projects")
                assert active.failures == 0 and 15 <= active.presents <= 30, active
                assert 0 < active.present_ns <= active.process_ns, active
                rss = int((Path('/proc')/str(proc.pid)/'status').read_text().split('VmRSS:')[1].split()[0])
                print(json.dumps(dict(revision=rev, theme=name, startup_ms=round(startup, 3),
                      rss_kib=rss, idle_ms=round(idle.elapsed_ns/1e6, 3),
                      idle_cpu_pct=round(100*idle.process_ns/idle.elapsed_ns, 5),
                      idle_presents=idle.presents, idle_wakes=idle.wakes, idle_allocs=idle.allocs,
                      keys=15, presents=active.presents, failed=active.failures,
                      cpu_us_per_key=round(active.process_ns/15000, 2),
                      present_us_per_key=round(active.present_ns/15000, 2),
                      allocs=active.allocs, alloc_bytes=active.alloc_bytes)))
                h.control("Return")
                h.control("Tab")
                focus("Disable view")
                h.control("Return")
                focus("Archive")
                assert not manage("Projects").get_state_set().contains(Atspi.StateType.ENABLED)
                if slot:
                    def triggers():
                        return [n for n in h.tree(root) if n.get_name() == "Manage"]
                    assert len(triggers()) == 3
                    assert all(n.get_role() == Atspi.Role.PUSH_BUTTON for n in triggers())
                    capture("disabled")
                    h.control("Shift+Tab")
                    focus("Inbox")
                    h.control("Tab")
                    focus("Archive")
                    h.control("Delete")
                    focus("Inbox")
                    assert sorted(n.get_description() for n in triggers()) == ["Inbox", "Projects"]
                    h.control("Shift+Tab")
                    focus("Restore all")
                    h.control("space")
                    focus("Inbox")
                    assert len(triggers()) == 3
                    assert manage("Projects").get_state_set().contains(Atspi.StateType.ENABLED)
                    h.control("Tab")
                    focus("Projects")
            h.until(lambda: not h.app(), "close")
    finally:
        Atspi.exit()
