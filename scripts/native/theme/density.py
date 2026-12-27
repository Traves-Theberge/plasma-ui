"""Measure rectangles exported to a separate AT-SPI client on private Xvfb."""
from pathlib import Path
import time
from gi.repository import Atspi


def verify(h, baseline=None):
    output = h.out.parent/"density"
    output.mkdir(exist_ok=True)
    binary = Path(baseline).resolve(strict=True) if baseline else h.reader
    prefix = "before" if baseline else "after"
    Atspi.init()
    for name, code, color in [("dark",1000,h.dark), ("light",1101,h.light)]:
        h.path.parent.mkdir(parents=True,exist_ok=True)
        h.path.write_text(f"{code}\n")
        with h.launch(binary) as (_,stats,_):
            h.expect(color)
            root = h.until(h.app,"registration")

            def find(label):
                return h.until(lambda: next((n for n in h.tree(root) if n.get_name()==label
                    and n.get_role() in (Atspi.Role.PUSH_BUTTON,Atspi.Role.TOGGLE_BUTTON,Atspi.Role.CHECK_BOX,Atspi.Role.ENTRY)),None),label)

            def rect(label):
                r = Atspi.Component.get_extents(find(label),Atspi.CoordType.WINDOW)
                return r.x,r.y,r.width,r.height

            def click(label):
                x,y,w,height = rect(label)
                h.control(x+w//2,y+height//2)

            def state(label,flag):
                return find(label).get_state_set().contains(flag)

            def save(page,small=False):
                h.grab((0,0,480,470) if small else (0,0,820,486)).save(output/f"{prefix}-{page}-{name}.png")

            def check(label,expected):
                x,y,w,height = rect(label)
                print(prefix,name,label,x,y,w,height,flush=True)
                assert w>0 and height>0 and x>=0 and y>=0
                if not baseline:
                    assert height==expected and w>=24, (label,x,y,w,height)

            target = 24 if code%10 else 28
            for label in ["Reset","Filter components","Dark","Lilac","Compact"]:
                check(label,24 if label=="Lilac" else target)
            save("appearance")
            click("Button")
            check("Add item",target)
            click("Text field")
            check("Source name",target)
            click("Checkbox")
            check("Select all",target)
            check("Protected files",target)
            assert not state("Protected files",Atspi.StateType.ENABLED)
            save("checks")
            h.control("narrow")
            save("narrow",True)
            if not baseline:
                click("Reset")
                h.control("Shift+Tab")
                assert state("Compact density",Atspi.StateType.FOCUSED)
                h.control("space")
                changed = 28 if target==24 else 24
                assert state("Compact density",Atspi.StateType.FOCUSED)
                assert find("Compact density").get_role() == Atspi.Role.TOGGLE_BUTTON
                assert state("Compact density",Atspi.StateType.PRESSED)==(changed==24)
                check("Select all",changed)
                h.control("Tab")
                h.control("Tab")
                assert state("Select all",Atspi.StateType.FOCUSED)
                h.control("space")
                assert state("Select all",Atspi.StateType.CHECKED)
                x,y,w,height = rect("Select all")
                h.control(x+w-2,y+height-2)
                assert not state("Select all",Atspi.StateType.CHECKED)
                h.drain(.45)
                start = stats()
                time.sleep(3)
                delta = [b-a for a,b in zip(start,stats())]
                print(name,"3s presents, failures, wakes, timeouts, calls, bytes",delta)
                assert delta[0]==delta[1]==0
                assert h.path.read_text()==f"{code^1}\n"
        h.until(lambda: not h.app(),"close")
    Atspi.exit()
