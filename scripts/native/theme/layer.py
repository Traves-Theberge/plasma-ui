"""Exercise outside gestures without putting an invisible button in Tab order."""
from gi.repository import Atspi
from contracts import node, target


def interactions(h, root, folder, name, baseline):
    rev = "before" if baseline else "after"

    def click(label):
        h.control(*target(h, root, label, Atspi.Role.PUSH_BUTTON))

    def focus(label):
        items = [n.get_name() for n in h.tree(root) if n.get_state_set().contains(Atspi.StateType.FOCUSED)]
        assert items == [label], items

    def outside():
        # A real workspace control beneath the barrier.
        h.control(69, 99)
        assert not h.setting(root, "System")

    if not baseline:
        click("Open shortcuts")
        focus("Close")
        h.control("Shift+Tab")
        focus("Workspace")
        h.control("Tab")
        focus("Close")
        h.control("Tab")
        focus("Navigation")
        locked = target(h, root, "Editing · unavailable", Atspi.Role.PUSH_BUTTON, enabled=False)
        h.control(*locked)
        assert not h.setting(root, "Open shortcuts")
        h.control(*target(h, root, "Navigation", Atspi.Role.PUSH_BUTTON), 69, 99)
        node(h, root, "Navigation", Atspi.Role.PUSH_BUTTON)
        h.control(69, 99, 220, 100)
        node(h, root, "Navigation", Atspi.Role.PUSH_BUTTON)
        h.control(69, 99, 3)
        click("Navigation")
        focus("Close")
        h.control("hold", 69, 99)
        focus("Close")
        h.control("blur")
        h.control("release")
        # Blur cancels the press. The child must survive, with Close still
        # first and Pin group next in its keyboard order.
        node(h, root, "Pin group", Atspi.Role.PUSH_BUTTON)
        h.control("Tab")
        focus("Pin group")
        h.control("Shift+Tab")
        focus("Close")
        outside()
        focus("Navigation")
        assert not h.setting(root, "Open shortcuts")
        h.grab((0, 0, 820, 486)).save(folder/f"{rev}-return-{name}.png")
        outside()
        focus("Open shortcuts")
        node(h, root, "Browse", Atspi.Role.PUSH_BUTTON)
        click("Show tip")
        focus("Dismiss tip")
        click("Open shortcuts")
        focus("Close")
        assert not h.setting(root, "Dismiss tip")
        click("Close")
        focus("Open shortcuts")

    h.control("narrow")
    h.drain(.5)
    click("Open shortcuts")
    focus("Close")
    h.control("Tab")
    focus("Navigation")
    h.grab((0, 0, 480, 470)).save(folder/f"{rev}-narrow-{name}.png")
    if baseline:
        h.control("Escape")
    else:
        h.control(12, 102)
    focus("Open shortcuts")
