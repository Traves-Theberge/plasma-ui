"""Run under blood-heavy.lock after building plasma-gallery."""
from pathlib import Path

from PIL import Image, ImageChops
from capture import capture

root = Path(__file__).resolve().parents[1]
folder = root / "screenshots/gallery"
pages = ["appearance", "icons", "buttons", "checkbox", "segments", "switch", "input", "status", "picker",
         "confirmation", "activity", "focus", "slider", "toggle", "labels", "layout", "keyboard", "typography", "layers", "search", "slot", "popover", "menu", "schedule"]


def gallery(snap, key):
    for i, name in enumerate(pages):
        snap(name, (76, 104 + 28*i + (22 if i >= 2 else 0)))
        if name == "slot":
            snap("composed",(242,159))
            snap("locked-slot",(343,159))
        if name == "popover":
            snap("open-panel",(252,159))
            key(0xff1b)
            snap("panel-closed")
            key(0xff0d)
            snap("reopened")
            key(0xff1b)
            for _ in range(5):
                key(0xff09)
            snap("help")
            key(0xff1b)
            snap("dismissed")
        if name == "menu":
            snap("open-menu",(249,159))
            key(0xff54)
            snap("menu-next")
            key(0xff0d)
            snap("chosen")
            key(0xff0d)
            snap("menu-return")
            key(0xff1b)
        if name == "schedule":
            snap("running",(238,159))
            snap("late",(464,159))
        if name == "layout":
            snap("narrow", resize=(680, 800))
            snap("wide", resize=(1060, 800))
        if name == "keyboard":
            snap("key-start", (246, 160))
            key(0xff53)
            snap("key-next")
            key(0x20)
            snap("key-pick")
        if name == "typography":
            snap("one-line", (246, 160))
        if name == "layers":
            snap("modal", (258, 163))
            key(0xff09)
            key(0xff0d)
            snap("detail")
            key(0xff1b)
            key(0xff1b)
            snap("restored")
        if name == "search":
            snap("choices", (294, 160))
            for letter in "mouse":
                key(ord(letter))
            snap("filtered")
            key(0xff54)
            key(0xff54)
            key(0xff0d)
            snap("picked")
        if name == "buttons":
            snap("added", (243, 159))
        if name == "checkbox":
            snap("checked", (254, 163))
            key(0x20)
            snap("unchecked")
        if name == "segments":
            snap("first", (236, 184))
            key(0xff51)
            snap("wrapped")
        if name == "activity":
            snap("advanced", (253, 274))
        if name == "input":
            snap("editing", (321, 188))
            key(0xff57)
            for _ in range(8):
                key(0xff08)
            snap("required")
        if name == "status":
            snap("disconnected", (543, 158))
        if name == "confirmation":
            snap("dialog", (243, 158))
            key(0xff1b)
            snap("cancelled")
            snap("review", (243, 158))
            key(0xff09)
            key(0xff0d)
            snap("accepted")
        if name == "picker":
            snap("next", (995, 158))
    snap("light", (840, 20))


def frame(name):
    with Image.open(folder / f"{name}.png") as shot:
        return shot.convert("RGB")


if __name__ == "__main__":
    capture(root / "target/debug/plasma-gallery", folder, gallery, (1060, 800))
    titles = {frame(page).crop((185, 4, 450, 40)).tobytes() for page in pages}
    assert len(titles) == len(pages), "Navigation missed a page"
    for before, after, box in [
        ("buttons", "added", (210, 180, 320, 203)),
        ("status", "disconnected", (210, 184, 450, 250)),
        ("picker", "next", (210, 165, 450, 185)),
        ("confirmation", "cancelled", (304, 148, 460, 175)),
        ("cancelled", "accepted", (304, 148, 460, 175)),
        ("input", "required", (212, 212, 484, 236)),
        ("checkbox", "checked", (216, 217, 243, 248)),
        ("checked", "unchecked", (216, 182, 243, 218)),
        ("segments", "first", (270, 175, 321, 202)),
        ("first", "wrapped", (330, 175, 390, 202)),
        ("key-start", "key-next", (365,145,470,180)),
        ("key-next", "key-pick", (213,180,410,208)),
        ("typography", "one-line", (214,262,616,295)),
        ("search", "picked", (214, 150, 420, 175)),
        ("activity", "advanced", (220, 175, 995, 222)),
    ]:
        diff = ImageChops.difference(frame(before), frame(after))
        assert diff.crop(box).getbbox(), f"{after} did not change {before}"
    assert frame("narrow").width == 680 and frame("wide").size == frame("layout").size
    assert frame("modal").getpixel((0,0)) != frame("layers").getpixel((0,0))
    assert frame("restored").getpixel((0,0)) == frame("layers").getpixel((0,0))
    assert frame("light").getpixel((205, 50))[0] > 200, "Light mode did not activate"
    print(f"Gallery navigation across {len(pages)} pages, interaction checks and light mode passed")
