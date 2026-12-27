"""Audit real gallery components through the feature-gated GPUI scene harness."""
from pathlib import Path
import os
import sys
import json
import time
from scene import scene
from capture import read
from PIL import ImageChops

out=Path(sys.argv[1]).resolve()
out.mkdir(exist_ok=True)
binary=Path(__file__).resolve().parents[1]/"target/debug/plasma-gallery"

def snapshot():
    fields=Path(f'/proc/{Path("pid").read_text().strip()}/stat').read_text().split()
    return int(fields[13])+int(fields[14]),Path("frames").read_text().count("component ")

def exercise(kind,mode,compact):
    tag=kind+"-"+("compact-" if compact else "")+mode
    args=["--root-fixture","--"+kind,"--"+mode]
    if compact:
        args.append("--compact")
    def drive(snap,key):
        snap(tag)
        if kind=="records":
            snap(tag+"-row",(53,26))
            key(0xff57)
            snap(tag+"-end")
            key(0xff52)
            snap(tag+"-up")
        else:
            snap(tag+"-press",(45,28))
            key(0x20)
            snap(tag+"-space")
        if not compact and mode=="dark":
            # Measure the Kit scrollbar's delayed idle notification separately.
            early=snapshot()
            time.sleep(2)
            a=snapshot()
            print(tag,"settling redraws over 2s",a[1]-early[1],flush=True)
            time.sleep(2)
            b=snapshot()
            print(tag,"idle 2s CPU seconds",(b[0]-a[0])/os.sysconf("SC_CLK_TCK"),"redraws",b[1]-a[1],flush=True)
            assert a[1]==b[1]
        if kind=="records":
            # GPUI's debug tree is the last committed frame. A second End
            # re-renders the same selection before sampling it.
            key(0xff57)
            key(0xff57)
            snap(tag+"-last")
        nodes=[n["aria"] for n in json.loads(Path("tree.json").read_text())["nodes"].values()]
        print(tag,[(n["role"],n.get("label")) for n in nodes],flush=True)
        (out/(tag+".json")).write_text(json.dumps(nodes))
        if kind=="records":
            snap(tag+"-short",(48,201 if compact else 231))
            snap(tag+"-long",(48,201 if compact else 231))
        else:
            snap(tag+"-disabled",(141,26))
            snap(tag+"-blocked",(45,26))
    with scene(binary,out,drive,args):
        if kind=="slots":
            assert "ancestor teardown and same-key reopen passed" in Path("frames").read_text()
        frames=[line.split() for line in Path("frames").read_text().splitlines() if line.startswith("component ")]
        print(tag,"frames",len(frames),"construction allocations",sorted(set(int(f[2]) for f in frames[1:])),"max row labels since preceding render",max(int(f[3]) for f in frames),flush=True)

def verify():
    for kind in ("records","slots"):
        for compact in (False,True):
            colors=set()
            for mode in ("dark","light","contrast"):
                tag=kind+"-"+("compact-" if compact else "")+mode
                colors.add(read(out,tag).getpixel((0,0)))
                nodes=json.loads((out/(tag+".json")).read_text())
                def diff(a,b,box):
                    return ImageChops.difference(read(out,tag+a),read(out,tag+b)).crop(box).getbbox()
                if kind=="records":
                    rows=[n for n in nodes if n["role"]=="ListBoxOption"]
                    assert 0<len(rows)<25 and any(n["label"]=="Record 10000" for n in rows),tag
                    assert [r.get("position_in_set") for r in rows if r.get("selected")]==[10000],tag
                    assert all(r.get("size_of_set")==10000 for r in rows)
                    assert diff("-last","-short",(22,100,180,146)),tag
                    assert diff("-short","-long",(22,100,180,146)),tag
                else:
                    assert any(n.get("label")=="Add two" and "Click" in n.get("on_action",[]) for n in nodes)
                    assert any(n["role"]=="TextInput" and n.get("value")=="Keyboard" for n in nodes)
                    assert diff("-press","-space",(15,46,112,84)),tag
                    assert not diff("-disabled","-blocked",(15,46,112,84)),tag
            assert len(colors)==3
    print("Slot and virtual list scene, input and theme checks passed")

if __name__=="__main__":
    if "--verify" not in sys.argv:
        for kind in ("records","slots"):
            for compact in (False,True):
                for mode in ("dark","light","contrast"):
                    exercise(kind,mode,compact)
    verify()
