"""Check root-level input, focus and reading order on a private X11 display."""
import json
from pathlib import Path
import time

from gi.repository import Atspi
from contracts import node, observe, target


def verify(h, theme, baseline=None, *, layer=False, stack=False, placement=False, popup=False, popover=False, dialog=False, alert=False):
    folder = h.out.parent/("alert" if alert else "dialog" if dialog else "popover" if popover else "popup" if popup else "placement" if placement else "stack" if stack else "layer" if layer else "portal")
    folder.mkdir(exist_ok=True)
    rev = "before" if baseline else "after"
    binary = Path(baseline).resolve(strict=True) if baseline else h.reader
    Atspi.init()
    try:
        assert theme in ("dark", "light")
        name = theme
        code, color = (1000, h.dark) if theme == "dark" else (1101, h.light)
        h.path.parent.mkdir(parents=True, exist_ok=True)
        h.path.write_text(f"{code}\n")
        with h.launch(binary) as (proc, stats, startup):
            h.expect(color)
            root = h.until(h.app, "registration")

            def click(label):
                h.control(*target(h, root, label, Atspi.Role.PUSH_BUTTON))

            def focus(label):
                focused = [n.get_name() for n in h.tree(root)
                           if n.get_state_set().contains(Atspi.StateType.FOCUSED)]
                assert focused == [label], focused

            def capture(tag):
                h.grab((0, 0, 820, 486)).save(folder/f"{rev}-{tag}-{name}.png")

            def sample(path, sequence):
                h.drain(.45)
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                assert not (idle.presents or idle.failures), idle
                # The longer popup pass includes a third idle window. Record
                # process-wide bus allocations separately from redraws.
                if not popup:
                    assert not (idle.allocs or idle.alloc_bytes), idle
                assert 0 < idle.wakes <= 3
                def repeat():
                    for _ in range(3):
                        for key in sequence:
                            h.control(key)
                active = observe(h, proc, stats, repeat)
                n = 3*len(sequence)
                assert not active.failures and n <= active.presents <= n*2, active
                assert 0 < active.present_ns <= active.process_ns
                rss = int((Path('/proc')/str(proc.pid)/'status').read_text().split('VmRSS:')[1].split()[0])
                print(json.dumps(dict(revision=rev, theme=name, path=path, startup_ms=round(startup, 3),
                    rss_kib=rss, idle_ms=round(idle.elapsed_ns/1e6, 3),
                    idle_cpu_pct=round(100*idle.process_ns/idle.elapsed_ns, 5),
                    idle_presents=idle.presents, idle_wakes=idle.wakes, idle_allocs=idle.allocs,
                    keys=n, presents=active.presents, failed=active.failures,
                    cpu_us_per_key=round(active.process_ns/1000/n,2),
                    present_us_per_key=round(active.present_ns/1000/n,2),
                    allocs=active.allocs, alloc_bytes=active.alloc_bytes,
                    **({"idle_alloc_bytes": idle.alloc_bytes} if popup else {}))))

            if alert:
                from alert import interactions
                interactions(h, root, folder, name, baseline, click, focus, sample)
                return
            click("Focus trap")
            click("Open shortcuts")
            focus("Close")
            assert not h.setting(root, "Browse")
            h.control("Tab")
            focus("Navigation")
            capture("modal")
            h.control("Tab")
            focus("Workspace")
            h.control("Return")
            focus("Close")
            assert not h.setting(root, "Navigation")
            h.control("Escape")
            focus("Workspace")
            h.control("Escape")
            focus("Open shortcuts")
            capture("page")
            if layer or stack or placement or popover or dialog:
                h.control("Return")
                focus("Close")
                sample("open-modal", ["Tab", "Return", "Escape", "Escape", "Return"])
                focus("Close")
                h.control("Escape")
            else:
                sample("modal", ["Return", "Tab", "Return", "Escape", "Escape"])
            focus("Open shortcuts")
            if not baseline and not layer and not stack and not placement and not popover and not dialog:
                click("Show tip")
                focus("Dismiss tip")
                labels = [x.get_name() for x in h.tree(root)]
                assert labels.count("Dismiss tip") == 1
                assert labels.index("Hide tip") < labels.index("Keyboard tip") < labels.index("Dismiss tip")
                node(h, root, "Browse", Atspi.Role.PUSH_BUTTON)
                capture("tip")
                sample("tip", ["Escape", "Return"])
                focus("Dismiss tip")
                click("Dismiss tip")
                focus("Show tip")
                assert not h.setting(root, "Dismiss tip")
                h.control("Return")
                focus("Dismiss tip")
                click("Open shortcuts")
                focus("Close")
                assert not h.setting(root, "Dismiss tip")
                h.control("Escape")
                focus("Open shortcuts")
                assert not h.setting(root, "Dismiss tip")
            if not baseline and not layer and not stack and not placement and not popover and not dialog:
                h.control("narrow")
                h.drain(.5)
                click("Show tip")
                focus("Dismiss tip")
                opener = node(h, root, "Open shortcuts", Atspi.Role.PUSH_BUTTON)
                button = Atspi.Component.get_extents(opener, Atspi.CoordType.WINDOW)
                close = node(h, root, "Dismiss tip", Atspi.Role.PUSH_BUTTON)
                panel = Atspi.Component.get_extents(close.get_parent(), Atspi.CoordType.WINDOW)
                assert button.x + button.width < panel.x and panel.x + panel.width <= 480, (button, panel)
                h.grab((0, 0, 480, 470)).save(folder/f"{rev}-narrow-{name}.png")
                click("Open shortcuts")
                focus("Close")
                h.control("Escape")
                focus("Open shortcuts")
            if dialog:
                from dialog import interactions
                interactions(h, root, folder, name, baseline, click, focus, sample)
            if popover:
                from popover import interactions
                interactions(h, root, folder, name, baseline, click, focus, sample)
            if placement:
                from placement import interactions
                interactions(h, root, folder, name, baseline, click, focus, sample, popup=popup)
            if stack:
                from stack import interactions
                interactions(h, root, folder, name, baseline, click, focus, sample)
            if layer:
                from layer import interactions
                interactions(h, root, folder, name, baseline)
        h.until(lambda: not h.app(), "close")
    finally:
        Atspi.exit()
