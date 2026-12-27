"""Run against a scene-audit build in private Xvfb and AT-SPI sessions."""
import json
import os
from pathlib import Path
import sys
import time
from scene import scene
from capture import read

root=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
out.mkdir(exist_ok=True)
binary=root/"target/debug/plasma-gallery"

def counts():
    pid=int(Path("pid").read_text())
    stat=Path(f"/proc/{pid}/stat").read_text().split()
    return int(stat[13])+int(stat[14]),Path("frames").read_text().count("stack ")

def inspect_scene():
    nodes=json.loads(Path("tree.json").read_text())["nodes"]
    return [node["aria"] for node in nodes.values()]

def audit(mode,compact):
    label=("compact-" if compact else "")+mode
    args=["--root-fixture"]
    if mode=="contrast":
        args.append("--contrast")
    if compact:
        args.append("--compact")
    def exercise(snap,key):
        if mode=="light":
            snap(label+"-theme",(60,60))
        snap(label+"-peer",(60,92 if compact else 102))
        snap(label+"-parent",(60,28))
        key(0xff09)
        snap(label+"-focus")
        key(0xff0d)
        snap(label+"-child")
        key(0xff09)
        snap(label+"-trap")
        time.sleep(.25)
        if label=="dark":
            start=counts()
            time.sleep(2)
            stop=counts()
            print("2s idle CPU seconds",(stop[0]-start[0])/os.sysconf("SC_CLK_TCK"),"redraws",stop[1]-start[1])
            assert start[1]==stop[1]
        nodes=inspect_scene()
        print(label,[(n["role"],n.get("label")) for n in nodes])
        assert [n.get("label") for n in nodes if n["role"]=="Dialog"]==["Details"]
        assert not any(n.get("label") in ("Replace","Close panel") for n in nodes)
        assert any(n.get("label")=="Close" and "Click" in n.get("on_action",[]) for n in nodes)
        key(0xff1b)
        snap(label+"-back")
        key(0xff1b)
        snap(label+"-restored")
    with scene(binary,out,exercise,args):
        frames=[tuple(map(int,line.split()[1:])) for line in Path("frames").read_text().splitlines() if line.startswith("stack ")]
        print(label,"frames",len(frames),"depth/visible peers/construction allocations",sorted(set(frames[1:])))
        assert {(0,1),(1,0),(2,0)} <= {f[:2] for f in frames}
    restored=read(out,label+"-restored")
    assert restored.getpixel((170,92 if compact else 102))!=restored.getpixel((0,0))
    return restored.getpixel((0,0))

for compact in (False,True):
    assert len({audit(m,compact) for m in ("dark","light","contrast")})==3
print("Six stack theme and density runs passed")
