"""Compare the shared shortcuts and popup paths, then exercise both popover modes."""
from gi.repository import Atspi
from contracts import node, target


def interactions(h, root, folder, name, baseline, click, focus, sample):
    rev = "before" if baseline else "after"

    def capture(tag, narrow=False):
        area = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
        h.grab(area).save(folder/f"{rev}-{tag}-{'narrow' if narrow else 'wide'}-{name}.png")

    def panel(modal):
        dialog = node(h, root, "Visible columns", Atspi.Role.DIALOG)
        related = [rel.get_target(i).get_name() for rel in dialog.get_relation_set()
                   if rel.get_relation_type() == Atspi.RelationType.DESCRIBED_BY
                   for i in range(rel.get_n_targets())]
        assert related == ["Choose details for recent files."], related
        assert not dialog.get_description()
        labels = [x.get_name() for x in h.tree(root)]
        assert ("View options" not in labels) == modal, labels
        assert ("Back" not in labels) == modal, labels
        if not modal:
            opener = node(h, root, "View options", Atspi.Role.PUSH_BUTTON)
            assert opener.get_state_set().contains(Atspi.StateType.EXPANDED)
        return Atspi.Component.get_extents(dialog, Atspi.CoordType.WINDOW)

    click("Placement")
    h.control("Return")
    focus("Move")
    sample("popup", ["Escape", "Return"])
    h.control("Escape")
    h.control("Escape")
    focus("Placement")
    if baseline:
        h.control("narrow")
        h.drain(.5)
        capture("page", True)
        return
    click("Popover")
    focus("View options")
    outside = target(h, root, "Appearance", Atspi.Role.PUSH_BUTTON)
    capture("closed")
    h.control("Return")
    focus("Dates")
    wide = panel(False)
    sample("nonmodal", ["Escape", "Return"])
    focus("Dates")
    capture("nonmodal")
    h.control("Tab")
    focus("Sizes")
    h.control("space")
    size = node(h, root, "Sizes", Atspi.Role.TOGGLE_BUTTON)
    assert size.get_state_set().contains(Atspi.StateType.PRESSED)
    h.control("Tab")
    focus("Filter components")
    assert not h.setting(root, "Sizes")
    click("View options")
    focus("Dates")
    h.control("Shift+Tab")
    focus("Close")
    h.control("Shift+Tab")
    focus("Back")
    assert not h.setting(root, "Dates")
    click("View options")
    click("View options")
    focus("View options")
    assert not h.setting(root, "Dates")
    click("View options")
    h.control(*outside)
    focus("View options")
    assert not h.setting(root, "Dates")
    click("Modal")
    click("View options")
    focus("Dates")
    panel(True)
    sample("modal-popover", ["Escape", "Return"])
    focus("Dates")
    h.control("Shift+Tab")
    focus("Close")
    h.control("Shift+Tab")
    focus("Sizes")
    capture("modal")
    h.control("Tab")
    focus("Close")
    h.control("narrow")
    h.drain(.5)
    small = panel(True)
    assert small.x < wide.x and small.x+small.width <= 480
    focus("Close")
    capture("modal", True)
    h.control(*outside)
    focus("View options")
    assert not h.setting(root, "Dates")
    click("View options")
    click("Close")
    focus("View options")
    click("Nonmodal")
    click("View options")
    focus("Dates")
    panel(False)
    h.control("space")
    capture("nonmodal", True)
    h.control("Escape")
    focus("View options")
    h.control(*target(h, root, "Lock options", Atspi.Role.TOGGLE_BUTTON))
    h.control(*target(h, root, "View options", Atspi.Role.PUSH_BUTTON, enabled=False))
    assert not h.setting(root, "Dates")
    capture("disabled", True)
    click("Back")
    focus("Popover")
    capture("page", True)


def speech(h):
    """Check AT-SPI focus and what Orca actually sent to Speech Dispatcher."""
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"atspi"))
    from speech import Speech
    Atspi.init()
    try:
        with h.launch(h.reader):
            root = h.until(h.app, "registration")
            for label in ("Focus trap", "Popover"):
                h.control(*target(h, root, label, Atspi.Role.PUSH_BUTTON))
                h.drain(.7)
            stream = Speech()
            try:
                for key, name in [
                    ("Return", "Dates"), ("Tab", "Sizes"), ("Escape", "View options"),
                    ("Tab", "Nonmodal"), ("Right", "Modal"), ("Shift+Tab", "Nonmodal"),
                    ("Shift+Tab", "View options"), ("space", "Dates"), ("Shift+Tab", "Close"),
                    ("Shift+Tab", "Sizes"), ("Tab", "Close"), ("Return", "View options")
                ]:
                    h.control(key)
                    h.drain(.68)
                    spoken = stream.read()
                    print(key, name, spoken)
                    focused = [x.get_name() for x in h.tree(root)
                               if x.get_state_set().contains(Atspi.StateType.FOCUSED)]
                    assert focused == [name], focused
                    assert spoken.count(name) == 1, (name, spoken)
                    if name == "Dates":
                        phrase = " ".join(spoken)
                        assert phrase.count("Visible columns") == 1, spoken
                        assert "dialog Choose details for recent files." in phrase, spoken
                        assert phrase.index("Visible columns") < phrase.index("Dates"), spoken
            finally:
                stream.log.close()
    finally:
        Atspi.exit()
