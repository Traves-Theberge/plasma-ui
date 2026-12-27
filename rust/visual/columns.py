"""Paired focused popovers on private displays. See check-columns."""
from pathlib import Path
import sys,json,os,time
from PIL import Image,ImageChops
from capture import capture,read
from scene import scene
root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
def drive(snap,key):
    snap("base")
    snap("dark",(388,20))
    key(0xff09)
    snap("sizes")
    key(0x20)
    snap("checked")
    key(0xff1b)
    snap("closed")
    snap("again",(388,20))
    key(0xff09)
    key(0xff09)
    snap("depart")
    snap("trigger",(388,20))
    snap("toggle-off",(388,20))
    snap("theme",(45,20))
    snap("compact",(138,20))
    snap("light",(388,20))
    key(0xff1b)
    snap("contrast-theme",(45,20))
    snap("contrast",(388,20))
    snap("outside",(48,20))
    snap("dark-theme",(45,20))
    snap("light-theme",(45,20))
    snap("mode",(227,20))
    snap("modal",(388,20))
    key(0xff09,True)
    snap("close-focus")
    key(0xff09,True)
    snap("back-wrap")
    key(0xff09)
    snap("forward-wrap")
    key(0xff1b)
    snap("returned")
    key(0xff0d)
    snap("reopened")
    snap("wider",resize=(520,360))
    snap("narrow",resize=(472,334))
    snap("barrier",(48,20))
    snap("final",(388,20))
    key(0xff09)
    snap("last")
def audit(snap,key):
    drive(snap,key)
    def sample():
        pid=int(Path("pid").read_text())
        vals=Path(f"/proc/{pid}/stat").read_text().split()
        return int(vals[13])+int(vals[14]),Path("frames").read_text().count("columns ")
    time.sleep(.5)
    a=sample()
    time.sleep(2)
    b=sample()
    print("Idle 2s CPU seconds",(b[0]-a[0])/os.sysconf("SC_CLK_TCK"),"redraws",b[1]-a[1])
    assert a[1]==b[1]
if __name__=="__main__":
    if "--ref" in sys.argv:
        capture(out/"blood",out/"reference",drive)
    if "--port" in sys.argv:
        with scene(root/"target/debug/plasma-gallery",out/"port",audit,["--root-fixture","--columns"]):
            nodes=[n["aria"] for n in json.loads(Path("tree.json").read_text())["nodes"].values()]
            (out/"nodes.json").write_text(json.dumps(nodes))
            frames=[x for x in Path("frames").read_text().splitlines() if x.startswith("columns ")]
            print("Render count",len(frames),"construction allocations",sorted(set(frames[1:])))

def verify():
    closed="base closed depart toggle-off theme compact contrast-theme outside dark-theme light-theme mode returned barrier".split()
    regular="dark sizes checked again trigger".split()
    compact="light contrast modal close-focus back-wrap forward-wrap reopened wider narrow final last".split()
    def extent(image):
        content=image.crop((0,36,image.width,image.height))
        bg=Image.new("RGB",content.size,image.getpixel((0,200)))
        return ImageChops.difference(content,bg).getbbox()
    for name in closed+regular+compact:
        a,b=[read(out/d,name) for d in ("reference","port")]
        assert a.size==b.size==((520,360) if name=="wider" else (472,334)),name
        target=None
        if name in regular:
            target=(198,6,456,122)
        elif name in compact:
            target=(a.width-274,2,a.width-16,106)
        assert extent(a)==extent(b)==target,(name,extent(a),extent(b))
        assert a.getpixel((0,200))==b.getpixel((0,200)),name
        pair=Image.new("RGB",(2*a.width+8,a.height),"#777")
        pair.paste(a)
        pair.paste(b,(a.width+8,0))
        pair.save(out/(name+".png"))
    for d in ("reference","port"):
        def pixel(name,point): return read(out/d,name).getpixel(point)
        cyan=pixel("dark",(210,125))
        assert cyan==pixel("sizes",(331,125))==pixel("depart",(16,16))==pixel("contrast",(210,115))==(0,229,255)
        assert pixel("sizes",(337,133))!=pixel("checked",(337,133))
        assert pixel("modal",(210,115))==pixel("close-focus",(410,50))==pixel("back-wrap",(330,115))==pixel("forward-wrap",(410,50))==pixel("reopened",(210,115))==(0,108,121)
        assert pixel("barrier",(0,200))==pixel("light",(0,200))!=pixel("modal",(0,200))
    nodes=json.loads((out/"nodes.json").read_text())
    labels={n.get("label"):n for n in nodes}
    dialog=labels["Visible columns"]
    assert dialog["role"]=="Dialog" and dialog["description"]=="Choose details for recent files."
    assert labels["View options"]["expanded"]
    for name in ("Dates","Sizes","Close"):
        assert "Click" in labels[name]["on_action"]
        if name!="Close":assert labels[name]["toggled"]=="True"
    print(len(closed+regular+compact),"paired popover states passed, including panel bounds, Tab departure, wrapping, outside rejection and scene labels")

if __name__=="__main__" and "--verify" in sys.argv:
    verify()
