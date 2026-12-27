"""Use a real gallery on the private display. Observe the demo via AT-SPI."""
from gi.repository import Atspi


def verify(h):
    folder = h.out.parent / "scheduling"
    folder.mkdir(exist_ok=True)
    Atspi.init()
    for name, code in [("dark", 1000), ("light", 1101)]:
        h.path.parent.mkdir(parents=True, exist_ok=True)
        h.path.write_text(f"{code}\n")
        with h.launch(h.reader) as (_, stats, _):
            root = h.until(h.app, "reader")
            box = (0, 0, 820, 486)

            def button(label):
                return h.until(lambda: h.setting(root, label), label)

            def click(label):
                r = Atspi.Component.get_extents(button(label), Atspi.CoordType.WINDOW)
                h.control(r.x + r.width // 2, r.y + r.height // 2)

            def rate():
                return next((node.get_name() for node in h.tree(root)
                             if node.get_name().endswith(' evt/s') and node.get_name()[0].isdigit()), None)

            def settled():
                h.drain(.55)
                sample = stats()
                h.drain(3)
                delta = [b-a for a, b in zip(sample, stats())]
                assert delta[:2] == [0, 0], delta
                print(name, 'settled', delta)

            click("Input Overlay")
            button('Start demo')
            settled()
            h.grab(box).save(folder / f"idle-{name}.png")
            click('Start demo')
            button('Stop demo')
            start = stats()
            old = h.until(rate, 'first chart value')
            h.until(lambda: (value := rate()) and value != old, 'chart update')
            assert 1 <= stats()[0] - start[0] <= 3
            assert button('Stop demo').get_state_set().contains(Atspi.StateType.FOCUSED)
            h.grab(box).save(folder / f"running-{name}.png")
            h.control("space")
            assert button('Start demo').get_state_set().contains(Atspi.StateType.FOCUSED)
            settled()
            h.control("Return")
            button('Stop demo')
            click("Button")
            button("Add item")
            settled()
        h.until(lambda: not h.app(), "close")
    Atspi.exit()
