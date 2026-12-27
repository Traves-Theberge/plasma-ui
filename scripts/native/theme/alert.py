"""Alert semantics, real keyboard and pointer input, and isolated Orca."""
from gi.repository import Atspi
from contracts import node, target

ordinary = "Start a test session?"
explanation = "Use simulated input only. No devices are opened."
danger = "Clear sample history?"
consequence = "This clears all demo entries. You can’t undo it."


def interactions(h, root, folder, name, baseline, click, focus, sample):
    rev = "before" if baseline else "after"

    def inspect(title, detail, action, busy=False):
        alerts = [n for n in h.tree(root) if n.get_role() in (Atspi.Role.ALERT, Atspi.Role.DIALOG)]
        assert [(n.get_name(), n.get_role()) for n in alerts] == [(title, Atspi.Role.ALERT)], [
            (n.get_name(), n.get_role_name()) for n in alerts]
        obj = alerts[0]
        assert obj.get_state_set().contains(Atspi.StateType.MODAL)
        assert obj.get_state_set().contains(Atspi.StateType.BUSY) == busy
        targets = [r.get_target(i).get_name() for r in obj.get_relation_set()
                   if r.get_relation_type() == Atspi.RelationType.DESCRIBED_BY
                   for i in range(r.get_n_targets())]
        assert targets == [detail], targets
        assert [n.get_name() for n in h.tree(root) if n.get_role() == Atspi.Role.PUSH_BUTTON] == ["Cancel", action]
        target(h, root, action, Atspi.Role.PUSH_BUTTON, enabled=not busy)

    click("Confirmation")
    for narrow in (False, True):
        if narrow:
            h.control("narrow")
            h.drain(.5)
        size = "narrow" if narrow else "wide"

        def capture(tag):
            area = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
            h.grab(area).save(folder/f"{rev}-{tag}-{size}-{name}.png")

        capture("page")
        click("Review test…")
        focus("Cancel")
        capture("normal")
        if not baseline:
            inspect(ordinary, explanation, "Start test")
        if not narrow:
            sample("reopen", ["Escape", "Return"])
            focus("Cancel")
            sample("traverse", ["Tab", "Shift+Tab"])
        if not baseline:
            h.control(8, 95)
            focus("Cancel")
        h.control("Shift+Tab")
        focus("Start test")
        h.control("Tab")
        focus("Cancel")
        h.control("Return")
        focus("Review test…")
        h.control("Return")
        click("Start test")
        focus("Review test…")
        if not baseline:
            click("Clear history…")
            focus("Cancel")
            inspect(danger, consequence, "Clear history")
            capture("danger")
            h.control("Tab")
            focus("Clear history")
            h.control("Return")
            focus("Cancel")
            inspect(danger, consequence, "Clear history", True)
            capture("pending")
            h.control("Tab")
            focus("Cancel")
            h.control("Escape")
            focus("Clear history…")
            h.control("Return")
            click("Clear history")
            # The example has a two-second simulated service deadline. Avoid
            # walking a tree as its old button objects are being retired.
            h.drain(2.1)
            node(h, root, "Retry", Atspi.Role.PUSH_BUTTON)
            focus("Cancel")
            inspect(danger, consequence, "Retry")
            capture("failed")
            if not narrow:
                sample("retry", ["Tab", "Shift+Tab"])
            h.control("Shift+Tab")
            focus("Retry")
            h.control("space")
            focus("Cancel")
            inspect(danger, consequence, "Clear history", True)
            h.drain(2.1)
            node(h, root, "Clear history…", Atspi.Role.PUSH_BUTTON)
            focus("Clear history…")
            assert any(n.get_name() == "Sample history cleared" for n in h.tree(root))
            capture("success")
        if not narrow:
            click("Reset")


def speech(h):
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"atspi"))
    from speech import Speech
    Atspi.init()
    try:
        with h.launch(h.reader):
            root = h.until(h.app, "registration")
            h.control(*target(h, root, "Confirmation", Atspi.Role.PUSH_BUTTON))
            h.drain(.8)
            stream = Speech()
            try:
                for key, expected in [
                    ("Review test…", (ordinary, explanation, "Cancel")), ("Escape", ("Review test",)),
                    ("Clear history…", (danger, consequence, "Cancel")), ("Tab", ("Clear history",)),
                    ("Return", ("Clearing sample history",)), (None, ("History is busy",)),
                    ("Tab", ("Retry",)), ("Escape", ("Clear history",))
                ]:
                    if key is None:
                        h.drain(2.1)
                    elif key.endswith("…"):
                        h.control(*target(h, root, key, Atspi.Role.PUSH_BUTTON))
                    else:
                        h.control(key)
                    h.drain(.7)
                    phrase = " ".join(stream.read())
                    print(key, phrase, flush=True)
                    assert all(text in phrase for text in expected), (phrase, expected)
            finally:
                stream.log.close()
    finally:
        Atspi.exit()
