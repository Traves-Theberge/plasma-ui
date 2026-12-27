"""Private X11 gallery tests for context entry, the menu bar and replacement."""
from gallery import capture,root,folder,frame
from PIL import ImageChops

def exercise(snap,key):
    prev=""
    for page in ("context","menubar","placement","visible columns"):
        snap("filter-"+page,(108,54))
        key(0xff57)
        for _ in prev:
            key(0xff08)
        for letter in page:
            key(0x20 if letter==" " else ord(letter))
        prev=page
        snap(page,(63,84))
        if page=="context":
            snap("pointer-origin",(244,160),button=3)
            key(0xff54)
            key(0xff0d)
            snap("pinned")
            key(0xffc7,True)
            snap("keyboard-origin")
            key(ord("r"))
            key(0xff53)
            snap("recent")
            key(0xff57)
            snap("recent-end")
            key(0xff50)
            snap("recent-home")
            key(ord("p"))
            snap("recent-b")
            key(0xff0d)
            snap("project-b")
        elif page=="menubar":
            snap("file",(241,159))
            snap("hover-view",hover=(285,158))
            snap("hover-file",hover=(230,158))
            key(0xff53)
            snap("view",hover=(4,4))
            key(0xff57)
            key(0xff53)
            snap("layout-sub")
            key(0xff1b)
            snap("layout-back")
            key(0xff1b)
            snap("bar-back")
        elif page=="visible columns":
            snap("columns-open",(980,20))
            snap("columns-blur",interrupt=(310,358))
            snap("columns-click",(980,122))
            snap("columns-close",(1008,65))
            snap("columns-locked",(250,389))
            snap("columns-disabled",(990,20))
            snap("columns-unlocked",(250,389))
            snap("columns-modal-mode",(987,163))
            snap("columns-modal",(990,20))
            snap("columns-dismissed",(260,389))
        else:
            snap("positioned",(248,248))
            snap("anchor-drag",drag=[(563,315),(595,317),(563,315)])
            snap("anchor-out",(562,315))
            snap("anchor-return",(248,248))
            snap("replaced-origin",(264,454))
            snap("positioned-again",(248,248))
            snap("removed-origin",(384,454))
            snap("restored-origin",(384,454))
        snap(page+"-light",(840,20))
        if page=="menubar":
            snap("file-light",(240,159))
            key(0xff1b)
        elif page=="context":
            snap("pointer-light",(242,161),button=3)
            key(0xff1b)
        snap(page+"-dark",(790,20))

def verify():
    def diff(a,b,box):
        return ImageChops.difference(frame(a),frame(b)).crop(box).getbbox()
    assert not diff("view","hover-view",(217,185,432,270))
    assert not diff("file","hover-file",(217,185,432,270))
    assert diff("recent","recent-end",(419,242,592,347))
    assert not diff("recent","recent-home",(419,242,592,347))
    assert diff("recent","recent-b",(419,242,592,300))
    assert diff("visible columns","columns-open",(800,55,1030,145))
    assert not diff("columns-open","columns-blur",(800,55,1030,103))
    assert diff("columns-blur","columns-click",(930,112,1033,143))
    assert diff("columns-click","columns-close",(800,55,1030,103))
    assert not diff("columns-locked","columns-disabled",(800,55,1030,103))
    assert diff("columns-modal-mode","columns-modal",(800,55,1030,103))
    assert not diff("columns-modal-mode","columns-dismissed",(800,55,1030,103))
    assert not diff("columns-modal-mode","columns-dismissed",(215,373,310,399))
    panel=(230,280,389,344)
    assert not diff("positioned","anchor-drag",panel)
    assert diff("anchor-drag","anchor-out",panel)
    assert diff("anchor-out","anchor-return",panel)
    for name in ("context","menubar","placement"):
        assert frame(name+"-light").getpixel((205,50))[0]>200
    for a,b,box in [
      ("context","pointer-origin",(249,177,425,270)),
      ("context","pinned",(301,149,420,175)),
      ("pinned","keyboard-origin",(220,182,402,288)),
      ("keyboard-origin","recent",(419,242,592,293)),
      ("pinned","project-b",(301,149,420,175)),
      ("file","view",(217,185,432,270)),
      ("view","layout-sub",(475,248,610,297)),
      ("layout-sub","layout-back",(475,248,610,297)),
      ("layout-back","bar-back",(278,184,459,281)),
      ("positioned","replaced-origin",(229,280,389,344)),
      ("positioned-again","removed-origin",(229,233,366,338)),
      ("removed-origin","restored-origin",(230,232,299,262))]:
        assert diff(a,b,box),(a,b)
    print("Context pointer, Shift+F10, typeahead, scroll, submenu commit, hover and keyboard switching, two-level Escape, opener changes, focus interruption and locked/modal columns passed")
if __name__=="__main__":
    capture(root/"target/debug/plasma-gallery",folder,exercise,(1060,800))
    verify()
