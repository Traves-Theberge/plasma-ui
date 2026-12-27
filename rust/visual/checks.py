"""Native Blood and Rust checkbox/selection comparison with scene inspection."""
from pathlib import Path
import json, sys, os, time
from PIL import Image,ImageChops
from capture import capture,read
from scene import scene
root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
states=["dark","checked","light","contrast","compact-contrast","compact-dark","compact-light"]
def common(snap,key):
    snap("dark")
    snap("disabled",(46,143))
    snap("checked",(42,68))
    snap("both",(266,181))
    snap("light",(55,28))
    snap("contrast",(55,28))
    snap("compact-contrast",(152,28))
    snap("compact-dark",(55,28))
    snap("compact-light",(55,28))
def audit(snap,key):
    common(snap,key)
    def sample():
        pid=int(Path("pid").read_text())
        ticks=Path(f"/proc/{pid}/stat").read_text().split()
        return int(ticks[13])+int(ticks[14]),Path("frames").read_text().count("frame ")
    time.sleep(.5)
    start=sample()
    time.sleep(2)
    end=sample()
    print("2s idle CPU seconds",(end[0]-start[0])/os.sysconf("SC_CLK_TCK"),"redraws",end[1]-start[1])
    assert end[1]==start[1]
    snap("reset",(152,28))
    snap("first",(42,68))
    key(0x20)
    snap("space")
    key(0xff09)
    snap("mixed")
    key(0xff09)
    snap("group")
    key(0xff51)
    snap("left")
    key(0x20)
    snap("single")
    key(0xff09)
    snap("wrap")
    snap("second-line",(63,239))
    key(0xff09,True)
    snap("reverse")
def pairs():
    for name in states+["both"]:
        a,b=[read(out/f,name) for f in ("reference","port")]
        pair=Image.new("RGB",(952,334),"#777")
        pair.paste(a)
        pair.paste(b,(480,0))
        pair.save(out/(name+".png"))
        assert a.getpixel((0,0))==b.getpixel((0,0)),name
        compact=name.startswith("compact")
        def wrapped_bounds(im):
            region=im.crop((44,190 if compact else 202,220,255))
            return ImageChops.difference(region,Image.new("RGB",region.size,region.getpixel((0,0)))).getbbox()
        bounds=wrapped_bounds(a)
        assert bounds and bounds[3]-bounds[1]>24 and bounds==wrapped_bounds(b),name
        for x in (25,130,234):
            pos=(x,158 if compact else 172)
            assert a.getpixel(pos)==b.getpixel(pos),(name,pos)
        for y in ([66,100,134] if compact else [68,106,144]):
            # Diagonal strokes have slightly different antialiasing.
            assert max(abs(i-j) for i,j in zip(a.getpixel((29,y)),b.getpixel((29,y))))<=16,(name,y)
            assert a.getpixel((32,y-5))==b.getpixel((32,y-5)),(name,y)
if __name__=="__main__":
    capture(out/"blood",out/"reference",common)
    with scene(root/"target/debug/examples/checks",out/"port",audit):
        frames=[line.split()[2:] for line in Path("frames").read_text().splitlines() if line.startswith("frame ")]
        print("Renders",len(frames),"checkbox and toggle group allocations",sorted(set(map(tuple,frames[1:]))))
        tree=json.loads(Path("tree.json").read_text())
        nodes=[x["aria"] for x in tree["nodes"].values()]
        print("Scene",nodes)
        (out/"nodes.json").write_text(json.dumps(nodes))
    pairs()

def verify():
    nodes=json.loads((out/"nodes.json").read_text())
    checks=[x for x in nodes if x["role"]=="CheckBox"]
    assert [x["toggled"] for x in checks]==["False","Mixed","True","False"], checks
    assert checks[-1]["label"]=="Include files from the shared project directory"
    assert "Click" not in checks[2].get("on_action",[])
    group=next(x for x in nodes if x["role"]=="Group")
    assert group["label"]=="Devices" and group["orientation"]=="Horizontal"
    toggles=[x for x in nodes if x["role"]=="Button"][2:]
    assert [x["toggled"] for x in toggles]==["False","False","True"]
    assert "Click" not in toggles[1].get("on_action",[])
    for folder in ("reference","port"):
        def changed(a,b,box):
            return ImageChops.difference(read(out/folder,a),read(out/folder,b)).crop(box).getbbox()
        assert not changed("dark","disabled",(16,54,420,247))
        assert changed("dark","checked",(21,60,37,76))
        assert changed("checked","both",(228,173,240,190))
    for a,b,box in [
        ("first","space",(21,60,37,76)), ("space","mixed",(16,92,20,117)),
        ("mixed","group",(222,168,320,196)), ("group","left",(16,168,112,196)),
        ("left","single",(21,175,30,191)), ("single","wrap",(16,206,222,248)),
        ("wrap","second-line",(21,60,37,76)), ("second-line","reverse",(16,168,112,196))]:
        assert changed(a,b,box),(a,b)
    print("Checkbox states, full wrapped label, keyboard traversal and toggle group passed")

if __name__=="__main__":
    verify()
