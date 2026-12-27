"""Native controlled dialogs, including an action outside the initial hit list."""
from gi.repository import Atspi
from contracts import node, target


def described(h, root, name, description):
    dialogs = [x for x in h.tree(root) if x.get_role() == Atspi.Role.DIALOG]
    assert [x.get_name() for x in dialogs] == [name]
    related = [r.get_target(i).get_name() for r in dialogs[0].get_relation_set()
               if r.get_relation_type() == Atspi.RelationType.DESCRIBED_BY
               for i in range(r.get_n_targets())]
    assert related == [description], related
    assert not h.setting(root, "Open shortcuts")


def interactions(h, root, folder, name, baseline, click, focus, sample):
    rev = "before" if baseline else "after"
    for narrow in (False, True):
        size = "narrow" if narrow else "wide"
        if narrow:
            h.control("narrow")
            h.drain(.5)

        def capture(tag):
            box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
            h.grab(box).save(folder/f"{rev}-{tag}-{size}-{name}.png")

        click("Open shortcuts")
        focus("Close")
        if not baseline:
            described(h, root, "Keyboard shortcuts", "Choose a group. Click outside or press Esc to return.")
        click("Navigation")
        focus("Close")
        if not baseline:
            described(h, root, "Navigation", "Move between controls without a mouse.")
        capture("short")
        h.control(10, 85)
        focus("Navigation")
        click("Workspace")
        focus("Close")
        capture("workspace")
        if not baseline:
            described(h, root, "Workspace", "Scroll for more shortcuts. Use Close or Esc to return.")
            h.control(10, 85)
            focus("Close")
            h.control("Tab")
            focus("Pin group")
            h.control("Return")
            focus("Cancel")
            h.control("Escape")
            focus("Pin group")
            h.control("Tab")
            focus("Back to groups")
            if not narrow:
                h.control("narrow")
                h.drain(.45)
                focus("Back to groups")
                x, y = target(h, root, "Back to groups", Atspi.Role.PUSH_BUTTON)
                assert x < 480 and y < 470
                h.control("resize", 820, 486)
                h.drain(.45)
                focus("Back to groups")
            described(h, root, "Workspace", "Scroll for more shortcuts. Use Close or Esc to return.")
            capture("end")
            h.control("Tab")
            focus("Close")
            h.control("Shift+Tab")
            focus("Back to groups")
            h.control("Shift+Tab")
            focus("Pin group")
            h.control("Shift+Tab")
            focus("Close")
            h.control("Page_Down")
            focus("Close")
            node(h, root, "Back to groups", Atspi.Role.PUSH_BUTTON)
            h.control("Page_Up")
            focus("Close")
        if not narrow:
            sample("workspace", ["Tab", "Tab", "Shift+Tab", "Shift+Tab"])
            focus("Close")
        if baseline:
            h.control("Escape")
        else:
            x, y = (245, 290) if narrow else (415, 295)
            for _ in range(6):
                h.control(x, y, 5)
            focus("Close")
            click("Back to groups")
        focus("Workspace")
        h.control("Escape")
        focus("Open shortcuts")


def speech(h):
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"atspi"))
    from speech import Speech
    Atspi.init()
    try:
        with h.launch(h.reader):
            root = h.until(h.app, "registration")
            h.control(*target(h, root, "Focus trap", Atspi.Role.PUSH_BUTTON))
            h.drain(.7)
            stream = Speech()
            try:
                for key, name, title, description in [
                    (None, "Close", "Keyboard shortcuts", "Choose a group."),
                    ("Tab", "Navigation", "", ""),
                    ("Return", "Close", "Navigation", "Move between controls without a mouse."),
                    ("Escape", "Navigation", "", ""),
                    ("Tab", "Workspace", "", ""),
                    ("Return", "Close", "Workspace", "Scroll for more shortcuts."),
                    ("Shift+Tab", "Back to groups", "", ""),
                    ("Return", "Workspace", "", ""),
                    ("Escape", "Open shortcuts", "", "")
                ]:
                    if key:
                        h.control(key)
                    else:
                        h.control(*target(h, root, "Open shortcuts", Atspi.Role.PUSH_BUTTON))
                    h.drain(.68)
                    spoken = stream.read()
                    print(key, name, spoken)
                    focused = [x.get_name() for x in h.tree(root)
                               if x.get_state_set().contains(Atspi.StateType.FOCUSED)]
                    assert focused == [name], focused
                    assert spoken.count(name) == 1, (name, spoken)
                    if title:
                        phrase = " ".join(spoken)
                        assert phrase.count(title) == 1 and "dialog " + description in phrase, spoken
            finally:
                stream.log.close()
    finally:
        Atspi.exit()
