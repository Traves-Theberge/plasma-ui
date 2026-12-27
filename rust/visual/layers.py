"""Same native keyboard and pointer sequence in Blood and GPUI windows."""
from pathlib import Path
import sys
from PIL import Image, ImageChops
from capture import capture, read

states = ["base","open","blocked","dismiss","reopen","details","wrap","reverse","nested","single","back","closed","peer","suspended","replacement","resumed","retired"]


def drive(snap, key):
    for mode in ("dark", "light"):
        def shot(name, point=None):
            snap(f"{mode}-{name}", point)
        shot("base", (68, 66) if mode == "light" else None)
        shot("open", (68,30))
        shot("blocked", (68,66))
        shot("dismiss", (377,138))
        shot("reopen", (68,30))
        key(0xff09)
        shot("details")
        key(0xff09)
        key(0xff09)
        shot("wrap")
        key(0xff09, True)
        key(0xff09, True)
        shot("reverse")
        key(0xff0d)
        shot("nested")
        key(0xff09)
        shot("single")
        key(0xff1b)
        shot("back")
        key(0xff1b)
        shot("closed")
        shot("peer",(65,102))
        shot("suspended",(66,29))
        shot("replacement",(321,197))
        key(0xff1b)
        shot("resumed")
        shot("retired",(199,101))


def panel_bounds(im):
    # The center column crosses only the dialog on this fixed-size canvas.
    bg = im.getpixel((0, 0))
    ys = [y for y in range(im.height) if im.getpixel((240, y)) != bg]
    xs = [x for x in range(im.width) if im.getpixel((x, 167)) != bg]
    return (xs[0], ys[0], xs[-1], ys[-1]) if xs and ys else None


def ring(im, box):
    return any(g > r+35 and b > r+40 and b > g
               for _, (r, g, b) in im.crop(box).getcolors(472*334))


def verify(out):
    for mode in ("dark", "light"):
        for folder in ("reference", "port"):
            frames = {state:read(out / folder, f"{mode}-{state}") for state in states}
            bg = frames["base"].getpixel((0,0))
            assert (bg[0] > 200) == (mode == "light")
            for state, im in frames.items():
                label = (mode, folder, state)
                if state in ("base", "closed", "dismiss","peer","resumed","retired"):
                    assert not panel_bounds(im) and im.getpixel((0,0)) == bg, label
                    continue
                bounds = panel_bounds(im)
                expected = (52,125,419,208) if state in ("nested","single","replacement") else (52,108,419,225)
                assert bounds and max(abs(i-j) for i,j in zip(bounds,expected)) <= 2, (label,bounds)
                assert im.getpixel((0,0)) == frames["open"].getpixel((0,0)) != bg, label
                if state in ("details","reverse","back"):
                    assert ring(im,(62,176,410,216)), label
                if state in ("open","reopen","replacement","wrap","single","nested"):
                    assert ring(im,(341,118,411,177)), label
            for state in ("peer","resumed"):
                assert frames[state].getpixel((170,99)) != bg,(folder,mode,state)
            assert frames["retired"].getpixel((170,99)) == bg
            assert frames["suspended"].getpixel((170,99)) == frames["suspended"].getpixel((0,0))
            assert frames["resumed"].getpixel((16,28)) != frames["base"].getpixel((16,28))
            assert frames["closed"].getpixel((16,28)) != frames["base"].getpixel((16,28)), (folder,mode,"opener")
        for state in states:
            a,b = [read(out / name, f"{mode}-{state}") for name in ("reference","port")]
            if panel_bounds(a):
                assert max(abs(x-y) for x,y in zip(a.getpixel((0,0)),b.getpixel((0,0)))) <= 1, (mode,state,"scrim")
                assert a.getpixel((310,169)) == b.getpixel((310,169)), (mode,state,"panel")
    print("Paired layer geometry, barrier, traversal and restoration checks passed")


def compare(out):
    for mode in ("dark", "light"):
        for state in states:
            name = f"{mode}-{state}"
            a, b = [read(out / folder, name) for folder in ("reference", "port")]
            pair = Image.new("RGB", (952, 334), "#777777")
            pair.paste(a)
            pair.paste(b, (480, 0))
            pair.save(out / f"{name}.png")


if __name__ == "__main__":
    blood, rust, out = map(Path, sys.argv[1:])
    capture(blood.resolve(), out / "reference", drive)
    capture(rust.resolve(), out / "port", drive, args=("--root-fixture",))
    compare(out)
    verify(out)
