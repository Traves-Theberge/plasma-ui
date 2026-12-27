"""Exercise the same keyboard-driven list mutations in both native clients."""
from pathlib import Path
import sys
from PIL import Image, ImageChops
from capture import capture, read
from verify import require, text_bounds

TAB, ENTER, SPACE = 0xff09, 0xff0d, 0x20


def sequence(snap, key):
    snap("reset", (170, 102))
    key(TAB)
    snap("inbox")
    key(TAB)
    snap("projects")
    key(ENTER)
    snap("disabled")
    key(TAB, shift=True)
    snap("reverse")
    key(TAB)
    snap("forward")
    key(SPACE)
    snap("replaced")
    key(ENTER)
    snap("successor")
    key(SPACE)
    snap("predecessor")
    key(ENTER)
    snap("empty")
    key(SPACE)
    snap("idle")
    key(TAB)
    snap("outside")
    key(ENTER)
    snap("restored")
    key(TAB)
    snap("again")


# Slots include Reset at zero. Reviewed against the Blood sequence. The
# Projects row remains visible and disabled when no live group members remain.
STATES = {
    "reset": (5, None),
    "inbox": (5, 1),
    "projects": (5, 2),
    "disabled": (5, 3),
    "reverse": (5, 1),
    "forward": (5, 3),
    "replaced": (5, 3),
    "successor": (4, 3),
    "predecessor": (3, 1),
    "empty": (2, None),
    "idle": (2, None),
    "outside": (2, 0),
    "restored": (5, 0),
    "again": (5, 1),
}
CENTERS = (102, 151, 189, 227, 265)


def verify_sequence(name, shots, ring):
    for state, (count, expected) in STATES.items():
        frame = shots[state]
        require(frame.size == (472, 334), f"{name}: unexpected window size")
        focused = [i for i, y in enumerate(CENTERS) if frame.getpixel((24, y)) == ring]
        require(focused == ([] if expected is None else [expected]),
                f"{name}/{state}: expected focus {expected}, got {focused}")
        for i, y in enumerate(CENTERS):
            present = frame.getpixel((42, y)) != frame.getpixel((4, y))
            require(present == (i < count), f"{name}/{state}: wrong membership at {i}")
    for first, second in (("disabled", "forward"), ("empty", "idle"), ("inbox", "again")):
        require(ImageChops.difference(shots[first], shots[second]).getbbox() is None,
                f"{name}: {second} should match {first}")
    # The same position must now show Review and then Later. Each action
    # changes the model again, proving keyboard dispatch followed the new ID.
    faces = [shots[s].crop((150, 218, 320, 237)).tobytes()
             for s in ("forward", "replaced", "successor")]
    require(len(set(faces)) == 3, f"{name}: stale control in the replacement slot")


def compare(state, reference, port, out):
    pair = Image.new("RGB", (952, 334), "#777777")
    pair.paste(reference)
    pair.paste(port, (480, 0))
    pair.save(out / f"{state}.png")
    diff = ImageChops.difference(reference, port)
    different = sum(n for n, color in diff.getcolors(472*334) if color != (0, 0, 0))
    print(f"{state}: {different} different pixels")
    labels = [(20, 21, 451, 51), (20, 55, 452, 80)]
    for y in CENTERS[:STATES[state][0]]:
        labels.append((146, y-10, 326, y+10))
        for x in (24, 444):
            for top in (y-14, y+10):
                diff.paste(0, (x, top, x+4, top+4))
    for box in labels:
        a, b = text_bounds(reference, box), text_bounds(port, box)
        require(a and b and all(abs(x-y) <= 1 for x, y in zip(a, b)),
                f"{state}: label bounds {a} vs {b} in {box}")
        diff.paste(0, box)
    require(diff.getbbox() is None, f"{state}: surface or focus mismatch {diff.getbbox()}")


def verify(out):
    shots = {folder: {s: read(out / folder, s) for s in STATES}
             for folder in ("reference", "port")}
    ring = shots["reference"]["inbox"].getpixel((24, CENTERS[1]))
    for name, frames in shots.items():
        verify_sequence(name, frames, ring)
    for state in STATES:
        compare(state, shots["reference"][state], shots["port"][state], out)
    print(f"Focus recovery passed in {len(STATES)} paired states.")


if __name__ == "__main__":
    blood, rust, out = map(Path, sys.argv[1:])
    capture(blood.resolve(), out / "reference", sequence)
    capture(rust.resolve(), out / "port", sequence)
    verify(out)
