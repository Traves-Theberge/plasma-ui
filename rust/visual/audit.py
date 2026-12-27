"""Run with the heavy lock. Use an isolated accessibility bus and settings."""
from pathlib import Path
import tempfile, os, time, json
from capture import capture
from PIL import Image, ImageChops
root=Path(__file__).resolve().parents[1]
folder=root/'screenshots/audit'

def exercise(snap,key):
    snap("dark")
    def counts():
        pid = int(Path("pid").read_text())
        ticks = Path(f"/proc/{pid}/stat").read_text().split()
        return (int(ticks[13])+int(ticks[14]), Path("frames").read_text().count("frame "))
    time.sleep(0.5)
    before = counts()
    time.sleep(2)
    after = counts()
    print("2s idle CPU seconds", (after[0]-before[0])/os.sysconf("SC_CLK_TCK"), "redraws", after[1]-before[1])
    assert before[1]==after[1]
    for state in ("light","contrast","normal"):
        snap(state,(60,28))
    key(0xff09)
    snap("forward")
    key(0x20)
    snap("compact")
    key(0xff09,True)
    key(0x20)
    snap("compact-light")
    key(0x20)
    snap("compact-contrast")
    key(0x20)
    snap("compact-dark")
    snap("locked",(152,175))
    snap("pin",(58,175))
    key(0xff09)
    snap("radio-focus")
    Path("pressed.json").write_bytes(Path("tree.json").read_bytes())
    key(0xff53)
    snap("radio-end")
    key(0xff09)
    snap("portal-focus")
    key(0xff0d)
    snap("reset")
    snap("radio-click",(192,208))
    key(0xff51)
    snap("radio-back")
    snap("toggle-click",(52,175))
    key(0x20)
    snap("toggle-space")
    key(0xff09)
    snap("unpinned")
    Path("unpressed.json").write_bytes(Path("tree.json").read_bytes())
    key(0xff09,True)
    key(0xff0d)
    snap("toggle-enter")
    key(0xff09)
    snap("final")

from scene import scene
with scene(root/'target/debug/examples/audit',folder,exercise):
    samples = [list(map(int,line.split()[1:])) for line in Path("frames").read_text().splitlines() if line.startswith("frame ")]
    print("Render samples",len(samples),"allocation counts after warmup",sorted({tuple(row[1:]) for row in samples[1:]}))
    controls=[list(map(int,line.split()[1:])) for line in Path("frames").read_text().splitlines() if line.startswith("controls ")]
    print("Toggle pair / radio group / portal allocations",len(controls), sorted({tuple(row) for row in controls[1:]}))
    assert len(samples)>3
    assert Path("tree.json").exists(), "No active GPUI accessibility tree"
    tree=json.loads(Path("tree.json").read_text())
    def walk(node):
        yield node["aria"]
        for child in node.get("children",[]):
            yield from walk(tree["nodes"][child])
    root_node=next(n for n in tree["nodes"].values() if n["aria"]["role"]=="Window")
    nodes=list(walk(root_node))
    print("Scene nodes",nodes)
    rules=[node for node in nodes if node["role"]=="Splitter"]
    assert sorted(node["orientation"] for node in rules)==["Horizontal","Vertical"]
    images=[node for node in nodes if node["role"]=="Image"]
    assert [node.get("label") for node in images]==["Connected"]
    assert all(not node.get("on_action") for node in rules+images)
    buttons=[node for node in nodes if node["role"]=="Button"]
    assert [n["label"] for n in buttons]==["Theme","Density","Pin device","Locked","Reset"]
    assert buttons[2]["toggled"]=="True"
    for state,expected in [("pressed","True"),("unpressed","False")]:
        snapshot=json.loads(Path(state+".json").read_text())
        toggles=[x["aria"] for x in snapshot["nodes"].values() if x["aria"].get("label")=="Pin device"]
        assert len(toggles)==1 and toggles[0]["toggled"]==expected, (state,toggles)
    print("Stable Pin device name with both toggle states passed")
    assert "Click" not in buttons[3].get("on_action",[])
    assert [n["label"] for n in nodes if n["role"]=="RadioGroup"]==["Source"]
    radios=[n for n in nodes if n["role"]=="RadioButton"]
    assert [r["toggled"] for r in radios]==["True","False","False"]
    assert "Click" not in radios[1].get("on_action",[])
    assert nodes[-1].get("label")=="Reset"
    print("Detached control is last in window reading order")

def image(name):
    with Image.open(folder/f'{name}.png') as shot:
        return shot.convert('RGB')

# The buttons are separated by four scaled SVGs and decorative and semantic
# rules. Tab/Space must change density and Shift+Tab/Space must change theme.
for theme in ('dark','light','contrast'):
    regular=image(theme)
    compact=image('compact-'+theme)
    assert regular.getpixel((0,0))==compact.getpixel((0,0)),theme
    assert ImageChops.difference(regular,compact).crop((12,45,210,160)).getbbox()
    for scene in (regular,compact):
        bg=scene.getpixel((0,0))
        bands=[y for y in range(80,130) if scene.getpixel((240,y))!=bg]
        assert len(bands)==2 and bands[1]-bands[0]>1, (theme,bands)
        # Classify separate horizontal ink spans in the icon strip.
        active=[x for x in range(12,240) if any(scene.getpixel((x,y))!=bg for y in range(56,88))]
        runs=[]
        for x in active:
            if not runs or x!=runs[-1][-1]+1:
                runs.append([])
            runs[-1].append(x)
        widths=[len(run) for run in runs]
        assert widths.count(1)==4 and len(widths)==9,(theme,widths)
        assert widths[0]<widths[2]<widths[4]<widths[6], widths
assert len({image(t).getpixel((0,0)) for t in ('dark','light','contrast')})==3
assert ImageChops.difference(image("normal"),image("forward")).crop((16,115,120,170)).getbbox()
print("Native sizes, separator strokes, forward/reverse traversal and six theme-density combinations passed")

for a,b,box in [
    ("locked","pin",(20,166,92,184)),
    ("radio-focus","radio-end",(151,198,244,222)),
    ("radio-end","portal-focus",(360,15,460,48)),
    ("portal-focus","reset",(20,166,92,184)),
    ("reset","radio-click",(151,198,244,222)),
    ("radio-click","radio-back",(151,198,244,222)),
    ("toggle-click","toggle-space",(20,166,92,184)),
    ("toggle-space","toggle-enter",(20,166,92,184))]:
    assert ImageChops.difference(image(a),image(b)).crop(box).getbbox(),(a,b)
print("Toggle, radio group traversal, disabled skip and detached Reset passed")
