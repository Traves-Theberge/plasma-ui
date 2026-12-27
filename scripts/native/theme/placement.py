"""Move a live anchor, observe geometry on AT-SPI and preserve keyboard focus."""
from gi.repository import Atspi
from contracts import node, target


def interactions(h, root, folder, theme, baseline, click, focus, sample, *, popup=False):
    rev = "before" if baseline else "after"
    def box(name):
        n = node(h, root, name, Atspi.Role.PUSH_BUTTON)
        r = Atspi.Component.get_extents(n, Atspi.CoordType.WINDOW)
        return r.x, r.y, r.x + r.width, r.y + r.height

    def expanded(expected):
        anchor = node(h, root, "Anchor", Atspi.Role.PUSH_BUTTON)
        assert anchor.get_state_set().contains(Atspi.StateType.EXPANDED) == expected

    def capture(tag, narrow=False):
        area = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
        h.grab(area).save(folder/f"{rev}-{tag}-{'narrow' if narrow else 'wide'}-{theme}.png")

    if baseline and not popup:
        h.control("narrow")
        h.drain(.5)
        h.grab((0, 0, 480, 470)).save(folder/f"before-page-narrow-{theme}.png")
        return
    click("Placement")
    focus("Anchor")
    h.control("Return")
    focus("Move")
    origin = box("Anchor")
    first = box("Move")
    assert origin[3] < first[1]
    capture("below")
    sample("placement", ["Right", "Down", "Left", "Up"])
    focus("Move")
    assert box("Anchor") == origin and box("Move") == first
    if popup:
        sample("popup", ["Escape", "Return"])
        focus("Move")
    if popup and not baseline:
        expanded(True)
        # Native outside press on a navigation button closes exactly once.
        h.control(*target(h, root, "Appearance", Atspi.Role.PUSH_BUTTON))
        focus("Anchor")
        assert not h.setting(root, "Move")
        expanded(False)
        capture("outside")
        h.control("Return")
        focus("Move")
        click("Anchor")
        focus("Anchor")
        assert not h.setting(root, "Move")
        h.control("Return")
        focus("Move")
    h.control("Down")
    h.control("Right")
    focus("Move")
    second = box("Anchor")
    assert second[0] > origin[0] and second[1] > origin[1] and box("Move")[3] < second[1]
    capture("flip")
    h.control("narrow")
    h.drain(.5)
    focus("Move")
    small = box("Anchor")
    assert small[2] < 480 and small[0] < second[0] and box("Move")[3] < small[1]
    capture("flip", True)
    h.control("Tab")
    focus("Close")
    h.control("Escape")
    focus("Anchor")
    assert not h.setting(root, "Move")
    h.control("Return")
    click("Move")
    assert box("Anchor")[1] < small[1]
    click("Right")
    assert box("Close")[2] < box("Anchor")[0]
    h.control("Left")
    focus("Left")
    click("Center")
    h.control(*target(h, root, "Right to left", Atspi.Role.TOGGLE_BUTTON))
    assert box("Close")[2] < box("Anchor")[0]
    capture("rtl", True)
    click("Close")
    focus("Anchor")
    h.control("Escape")
    focus("Placement")
    capture("page", True)
    click("Placement")
    click("Anchor")
    focus("Move")
    click("Back")
    focus("Placement")
    assert not h.setting(root, "Move")

def speech(h):
    """Read actual Orca speech commands on open, Tab, close and return."""
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"atspi"))
    from speech import Speech
    Atspi.init()
    try:
        with h.launch(h.reader):
            root = h.until(h.app, "registration")
            for label in ("Focus trap", "Placement"):
                h.control(*target(h, root, label, Atspi.Role.PUSH_BUTTON))
                h.drain(.7)
            stream = Speech()
            try:
                for key, name in [
                    ("Return", "Move"), ("Tab", "Close"), ("Escape", "Anchor"),
                    ("space", "Move"), ("Tab", "Close"), ("Return", "Anchor"),
                    ("Escape", "Placement"),
                ]:
                    h.control(key)
                    h.drain(.68)
                    spoken = stream.read()
                    print(key, name, spoken)
                    focused = [x.get_name() for x in h.tree(root)
                               if x.get_state_set().contains(Atspi.StateType.FOCUSED)]
                    assert focused == [name], focused
                    assert spoken.count(name) == 1, (name, spoken)
            finally:
                stream.log.close()
    finally:
        Atspi.exit()
