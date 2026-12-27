"""Paired Blood placement board and Rust gallery under the shared heavy lock."""
from pathlib import Path
import os,sys,time,json
from PIL import Image,ImageChops
from capture import capture,read
from scene import scene
root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
states=["base","below","above","shift","narrow","right","closed"]
modes=["dark","light","contrast","compact-contrast","compact-dark","compact-light"]
def drive(snap,key):
    snap("base")
    snap("below",(58,78))
    key(0xff54)
    snap("above")
    key(0xff53)
    snap("shift")
    snap("narrow",(259,27))
    snap("wide",(259,27))
    snap("right",(318,192))
    key(0xff1b)
    snap("closed")
    snap("dark",(393,78))
    for name in modes[1:]:
        snap(name,(153,29) if name=="compact-contrast" else (51,28))

def audit(snap,key):
    drive(snap,key)
    def sample():
        pid=int(Path("pid").read_text())
        vals=Path(f"/proc/{pid}/stat").read_text().split()
        return int(vals[13])+int(vals[14]),Path("frames").read_text().count("anchors ")
    time.sleep(.5)
    a=sample()
    time.sleep(2)
    b=sample()
    print("Idle 2s CPU seconds",(b[0]-a[0])/os.sysconf("SC_CLK_TCK"),"redraws",b[1]-a[1])
    assert a[1]==b[1]

def verify():
    for name in states+modes:
        a,b=[read(out/d,name) for d in ("reference","port")]
        pair=Image.new("RGB",(952,334),"#777")
        pair.paste(a)
        pair.paste(b,(480,0))
        pair.save(out/(name+".png"))
        assert a.getpixel((0,0))==b.getpixel((0,0)),name
        def extent(im):
            board=im.crop((16,54,456,266))
            return ImageChops.difference(board,Image.new("RGB",board.size,im.getpixel((0,0)))).getbbox()
        expected={"base":(12,12,96,40),"below":(12,12,184,128),"above":(12,84,184,200),
                  "shift":(256,84,428,200),"narrow":(56,84,228,200),"closed":(344,12,428,40)}
        target=expected.get(name,(256,12,428,118 if name.startswith("compact") else 128))
        print(name,extent(a),extent(b))
        assert extent(a)==extent(b)==target,name
        if name not in ("base","closed"):
            x=target[0]+23
            y=145 if name in ("above","shift","narrow") else (102 if name.startswith("compact") else 109)
            assert a.getpixel((x,y))==b.getpixel((x,y))!=a.getpixel((0,0)),name
    for d in ("reference","port"):
        def shot(n):return read(out/d,n)
        assert shot("closed").getpixel((360,76))!=shot("right").getpixel((360,76)),d
        assert len({shot(n).getpixel((0,0)) for n in modes[:3]})==3
    nodes=json.loads((out/"nodes.json").read_text())
    assert {"Move","Close","Anchor"}<={n.get("label") for n in nodes}
    assert any(n.get("label")=="Anchor" and n.get("expanded") for n in nodes)
    print("Placement movement, flip, shift, resize, themes and scene passed")

if __name__=="__main__":
    if "--verify" not in sys.argv:
        capture(out/"blood",out/"reference",drive)
        with scene(root/"target/debug/plasma-gallery",out/"port",audit,["--root-fixture","--anchors"]):
            nodes=[n["aria"] for n in json.loads(Path("tree.json").read_text())["nodes"].values()]
            (out/"nodes.json").write_text(json.dumps(nodes))
            frames=[x for x in Path("frames").read_text().splitlines() if x.startswith("anchors ")]
            print("Render count",len(frames),"construction allocations",sorted(set(frames[1:])))
    verify()
