"""Native gallery coverage for filtered navigation and pointer cancellation."""
from gallery import root, folder, capture, frame
from PIL import ImageChops

def drive(snap,key):
    snap("panel-start",(74,714))
    snap("panel-live",(240,159))
    snap("drag-return",drag=[(650,154),(672,154),(650,154)])
    snap("outside-up",(650,154))
    previous=""
    for name,word in [("radio","radio"),("list","scroll"),("select","anchored"),("modes","toggle group"),("virtual","virtual")]:
        snap("filter-"+name,(115,56))
        key(0xff57)
        for _ in previous:
            key(0xff08)
        for ch in word:
            key(ord(ch))
        previous=word
        snap(name,(62,84))
        if name=="modes":
            snap("multi",(452,199))
            snap("optional",(325,162))
            snap("clear-choice",(247,199))
            snap("required",(390,162))
            snap("vertical",(470,162))
            snap("group-first",(246,201))
            key(0xff54)
            key(0x20)
            snap("vertical-next")
        if name=="virtual":
            snap("record",(264,158))
            key(0xff56)
            snap("page-down")
            key(0xff57)
            snap("last-record")
            key(0xff50)
            snap("first-record")
        snap(name+"-start",(243,163))
        if name=="radio":
            key(0xff53)
            snap("radio-next")
            key(0xff51)
            snap("radio-prev")
        if name=="list":
            key(0xff57)
            snap("list-end")
            key(0xff50)
            snap("list-home")
            snap("list-empty",(246,279))
            snap("list-back",(246,279))
        if name=="select":
            snap("select-disabled",(253,244))
            snap("select-chosen",(253,272))
            snap("select-reopen",(243,163))
            key(0xff54)
            snap("select-move")
            key(0xff1b)
            snap("select-cancel")
            key(0xff0d)
            key(0xff54)
            key(0xff0d)
            snap("select-commit")
            key(0xff0d)
            for ch in "mic":
                key(ord(ch))
            snap("typed")
            key(0xff0d)
            snap("typed-pick")
        snap(name+"-light",(840,20))
        snap(name+"-dark",(790,20))

def verify():
    assert len({frame(n).crop((180,6,453,38)).tobytes() for n in ("radio","list","select","modes","virtual")})==5
    panel=(218,183,402,241)
    def changes(a,b,box):
        return ImageChops.difference(frame(a),frame(b)).crop(box).getbbox()
    # The thumb follows Home and End. A selected row fades only if more rows follow.
    first,last,page=map(frame,("first-record","last-record","page-down"))
    assert first.getpixel((1003,155))==last.getpixel((1003,311))
    assert first.getpixel((1003,155))!=last.getpixel((1003,155))
    assert page.getpixel((810,315))[0]<page.getpixel((810,309))[0]
    assert last.getpixel((810,315))==last.getpixel((810,309))
    assert not changes("panel-live","drag-return",panel)
    assert not changes("select-start","select-disabled",(219,183,426,322))
    assert not changes("select-chosen","select-cancel",(323,149,460,173))
    for a,b,box in [
        ("drag-return","outside-up",panel),
        ("radio-start","radio-next",(335,147,516,198)),
        ("radio-next","radio-prev",(335,147,516,198)),
        ("list-start","list-end",(220,151,450,253)),
        ("list-end","list-home",(220,151,450,253)),
        ("list-home","list-empty",(220,151,450,253)),
        ("list-empty","list-back",(220,151,450,253)),
        ("select","select-chosen",(323,149,460,173)),
        ("select-reopen","select-cancel",panel),
        ("select-reopen","select-move",(219,260,427,320)),
        ("select-commit","typed-pick",(323,149,460,173)),
        ("modes","multi",(421,177,518,240)),
        ("optional","clear-choice",(240,202,280,208)),
        ("clear-choice","required",(240,202,280,208)),
        ("group-first","vertical-next",(214,241,335,305)),
        ("record","page-down",(216,149,495,350)),
        ("page-down","last-record",(216,149,495,350)),
        ("last-record","first-record",(216,149,495,350)),
        ("select-cancel","select-commit",(323,149,460,173))]:
        assert changes(a,b,box),(a,b)
    for name in ("radio","list","select","modes","virtual"):
        assert frame(name+"-light").getpixel((205,50))[0]>200
    print("Five filtered pages, dark/light, radio, scroll, empty, popup select and outside drag checks passed")
if __name__=="__main__":
    capture(root/"target/debug/plasma-gallery",folder,drive,(1060,800))
    verify()
