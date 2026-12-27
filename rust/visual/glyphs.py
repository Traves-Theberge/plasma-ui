"""Compare the Blood gallery's drawing functions with the Rust SVG masks."""
from pathlib import Path
import sys
from PIL import Image, ImageChops
from capture import capture, read
from verify import text_bounds


def states(snap, key):
    snap("dark")
    snap("light", (68, 30))
    key(0xff09)
    snap("focus-reset")
    key(0xff0d)
    snap("reset")
    snap("again",(68,30))
    snap("pointer-reset",(395,30))
    snap("dark-pin",(294,30))
    snap("light-pin",(68,30))
    key(0xff09)
    key(0xff09)
    key(0x20)
    snap("unpin")


def check(left, right):
    errors = []
    for x in range(16, 464, 28):
        box = (x, 56, x+16, 72)
        a, b = left.crop(box), right.crop(box)
        assert a.getcolors(1) is None and b.getcolors(1) is None, f"Missing icon at {x}"
        # Compare ink masks relative to the background at each edge, allowing
        # for different GPU coverage and rasterization of diagonal strokes.
        def mask(image):
            color = image.getpixel((0, 0))
            return ImageChops.difference(image, Image.new("RGB", image.size, color)).convert("L")
        aa, bb = mask(a), mask(b)
        difference = sum(ImageChops.difference(aa, bb).tobytes())
        total = sum(aa.tobytes()) + sum(bb.tobytes())
        errors.append(difference / total)
        assert errors[-1] <= 0.20, f"Icon shape diverged at {x}: {errors[-1]}"
    diff = ImageChops.difference(left, right)
    assert not diff.crop((240, 116, 445, 308)).getbbox(), "Notice fill or height changed"
    for y in (116, 184, 252):
        assert not diff.crop((25, y+10, 28, y+44)).getbbox(), "Stripe changed"
        for start, end in [(9, 28), (29, 52)]:
            box = (36, y+start, 285, y+end)
            a, b = [text_bounds(frame, box) for frame in (left, right)]
            assert a and b and max(abs(i-j) for i,j in zip(a,b)) <= 1, (box, a, b)
    assert left.getpixel((19, 94)) == right.getpixel((19, 94)) != left.getpixel((0,0))
    print(f"16 masks, max normalized ink difference {max(errors):.3f}. Notice geometry and status dot passed.")


if __name__ == "__main__":
    blood, rust, out = map(Path, sys.argv[1:])
    for binary, name in [(blood, "reference"), (rust, "port")]:
        capture(binary.resolve(), out / name, states)
    for folder in ("reference","port"):
        for state in ("focus-reset","reset","again","pointer-reset"):
            im=read(out/folder,state)
            assert (im.getpixel((0,0))[0]>200)==(state in ("focus-reset","again")), (folder,state)
        base=read(out/folder,"light")
        focus=read(out/folder,"focus-reset")
        assert ImageChops.difference(base,focus).crop((350,14,458,46)).getbbox(), folder
        for mode in ("dark","light"):
            assert ImageChops.difference(read(out/folder,mode),read(out/folder,mode+"-pin")).crop((260,20,270,39)).getbbox()
        assert read(out/folder,"unpin").getpixel((296,41))!=read(out/folder,"light-pin").getpixel((296,41))
    for state in ("dark", "light", "focus-reset","dark-pin","light-pin"):
        a, b = [read(out / folder, state) for folder in ("reference", "port")]
        pair = Image.new("RGB", (952, 334), "#777777")
        pair.paste(a)
        pair.paste(b, (480, 0))
        pair.save(out / f"{state}.png")
        assert (a.getpixel((0,0))[0] > 200) == (state in ("light","focus-reset","light-pin"))
        check(a, b)
        if state.endswith("-pin"):
            # Compare the fill and two-pixel indicator away from text.
            for box in [(260,20,276,38),(291,39,301,43)]:
                assert not ImageChops.difference(a,b).crop(box).getbbox(), (state,box)

def verify_pin_contrast(out):
    def luminance(color):
        linear=[v/12.92 if v<=0.04045 else ((v+0.055)/1.055)**2.4 for v in (c/255 for c in color)]
        return sum(v*w for v,w in zip(linear,[0.2126,0.7152,0.0722]))
    for theme in ("dark","light"):
        image=read(out,theme+"-pin")
        ratios=[]
        for offset in (0,480):
            fg,bg=sorted(luminance(image.getpixel((offset+x,y))) for x,y in [(296,41),(260,25)])
            ratios.append((bg+0.05)/(fg+0.05))
        assert ratios[0]==ratios[1] and ratios[0]>=4.5,ratios
        print(f"{theme} Pin accent to fill contrast {ratios[0]:.2f}:1")

if __name__=="__main__":
    verify_pin_contrast(out)
