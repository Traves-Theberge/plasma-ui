"""Compare public Blood and Rust control renders, including the interaction sequence."""
from PIL import Image, ImageChops


def require(ok, message):
    if not ok:
        raise ValueError(message)


def text_bounds(frame, box):
    label = frame.crop(box)
    fill = Image.new("RGB", label.size, label.getpixel((0, 0)))
    return ImageChops.difference(label, fill).getbbox()


def verify_actions(name, shots):
    for before, after in (("label", "locked"), ("thumb", "offline")):
        require(ImageChops.difference(shots[before], shots[after]).getbbox() is None,
                f"{name}: disabled switch changed the scene at {after}")

    def rail(state, y):
        return tuple(shots[state].getpixel((x, y)) for x in (430, 442))

    for before, after, y in (("pin", "label", 176), ("locked", "thumb", 265),
                             ("offline", "detail", 176), ("contrast", "anchor", 176),
                             ("forward", "space", 265), ("back", "enter", 176)):
        other = 265 if y == 176 else 176
        require(rail(before, y) != rail(after, y) and rail(before, other) == rail(after, other),
                f"{name}: expected only switch at {y} to change at {after}")
    require(rail("detail", 176) == rail("dark", 176), f"{name}: detail did not restore state")
    require(rail("enter", 176) == rail("contrast", 176), f"{name}: Enter did not restore state")
    require(rail("space", 265) == rail("anchor", 176), f"{name}: Space did not enable Sound")

    for state, point in (("forward", (16, 265)), ("space", (16, 265)),
                         ("back", (16, 176)), ("enter", (16, 176)),
                         ("delete-focus", (16, 66)), ("delete-enter", (16, 66)),
                         ("pin-focus", (240, 66)), ("pin-space", (240, 66))):
        require(shots[state].getpixel(point) != shots["contrast"].getpixel(point),
                f"{name}: missing focus at {point} after {state}")
    for before, after in (("delete-focus", "delete-enter"), ("pin-focus", "pin-space")):
        require(shots[before].getpixel((404, 77)) != shots[after].getpixel((404, 77)),
                f"{name}: activation failed at {after}")


def verify_rows(state, a, b, diff):
    for y, h in [(152, 48), (208, 28), (244, 42), (294, 26)]:
        center = y + h//2
        # Measure the title and optional detail separately, keeping the row's
        # padding, surfaces and all straight focus edges in the exact test.
        cuts = [y+1, center, y+h-1] if h >= 42 else [y+1, y+h-1]
        for top, bottom in zip(cuts, cuts[1:]):
            box = (20, top, 219, bottom)
            first, second = text_bounds(a, box), text_bounds(b, box)
            require(first and second and all(abs(m-n) <= 1 for m, n in zip(first, second)),
                    f"{state}: row label bounds at y={top}: {first} vs {second}")
            diff.paste((0, 0, 0), box)
        for left in (16, 453):
            for top in (y, y+h-3):
                diff.paste((0, 0, 0), (left, top, left+3, top+3))
        # Compare rail and knob interiors. Only the pixels intersecting the
        # two curved outlines may differ between rasterizers.
        knob = 430 if a.getpixel((430, center)) != a.getpixel((436, center-8)) else 442
        for x in range(421, 451):
            for v in range(center-9, center+9):
                dy = v + 0.5 - center
                edge = max(430 - x - 0.5, x + 0.5 - 442, 0)
                outer = (edge**2 + dy**2)**0.5
                inner = ((x + 0.5 - knob)**2 + dy**2)**0.5
                if abs(outer - 9) < 1 or abs(inner - 7) < 1:
                    diff.putpixel((x,v), (0,0,0))


def verify(frames):
    for name, shots in frames.items():
        dark = shots["dark"]
        require(all(im.size == (472, 334) for im in shots.values()), f"{name}: wrong size")
        require(ImageChops.difference(dark, shots["disabled"]).getbbox() is None,
                f"{name}: disabled click changed the scene")
        verify_actions(name, shots)
        for y in (66, 132):
            def fills(state):
                return tuple(shots[state].getpixel((x, y)) for x in (248, 360))
            require(fills("dark")[0] != fills("dark")[1] and fills("pin") == fills("dark")[::-1],
                    f"{name}: Pin did not swap the controlled toggles at y={y}")
        require(len({shots[s].getpixel((4, 4)) for s in ("dark", "light", "contrast")}) == 3,
                f"{name}: theme cycling failed")

    for state, a in frames["reference"].items():
        b = frames["port"][state]
        # Check every pixel outside text boxes and rounded corners. Include the
        # selected mark below the text and the straight edges of each control.
        diff = ImageChops.difference(a, b)
        for y, h in [(16, 28), (52, 28), (88, 24), (120, 24)]:
            for x in (16, 128, 240, 352):
                box = (x+12, y+h//2-8, x+92, y+h//2+8)
                first, second = text_bounds(a, box), text_bounds(b, box)
                require(first and second and all(abs(m-n) <= 1 for m, n in zip(first, second)),
                        f"{state}: label bounds at {x},{y}: {first} vs {second}")
                diff.paste((0, 0, 0), box)
                for left in [x, x+100]:
                    for top in [y, y+h-4]:
                        diff.paste((0, 0, 0), (left, top, left+4, top+4))
                if x in (240, 352) and y in (52, 120):
                    # Only antialiasing at the two ends of the 14x2 capsule.
                    for left in (x+45, x+58):
                        diff.paste((0, 0, 0), (left, y+h-4, left+1, y+h-2))
        verify_rows(state, a, b, diff)
        require(diff.getbbox() is None, f"{state}: surface or geometry mismatch {diff.getbbox()}")
