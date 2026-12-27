"""Exercise native field ownership, gesture cancellation and a controlled veto."""
from gallery import root, folder, capture, frame
from PIL import ImageChops

def drive(snap,key):
    snap("slot-before",(76,686))
    snap("edit-slot",(260,224))
    key(0xff57)
    key(ord("x"))
    snap("slot-typed")
    key(0xffbf)
    snap("shortcut")
    key(0xff09)
    key(0xff0d)
    snap("replaced")
    snap("edit-new",(260,224))
    key(0xffbf)
    snap("stale")
    snap("rebind",(565,224))
    snap("new-focus",(260,224))
    key(0xffbf)
    snap("rebound")
    snap("panel-before",(74,714))
    snap("depart-start",(246,158))
    key(0xff09)
    snap("depart-end")
    snap("enable-veto",(650,159))
    snap("veto-open",(246,158))
    snap("veto-out",(770,312))
    key(0xff1b)
    snap("veto-escape")
    snap("veto-closed",(288,227))

def verify():
    def diff(a,b,box):
        return ImageChops.difference(frame(a),frame(b)).crop(box).getbbox()
    field=(216,209,394,243)
    status=(216,239,500,276)
    assert diff("edit-slot","slot-typed",field)
    assert diff("slot-typed","shortcut",status)
    assert diff("shortcut","replaced",field)
    assert diff("replaced","stale",status)
    assert diff("stale","rebound",status)
    assert not diff("shortcut","rebound",status)
    # Focus can return to Close on Escape. Check the panel message separately.
    panel=(220,180,405,207)
    assert diff("depart-start","depart-end",panel)
    assert not diff("panel-before","depart-end",panel)
    assert not diff("veto-open","veto-out",panel)
    assert not diff("veto-out","veto-escape",panel)
    assert diff("veto-out","veto-escape",(226,215,394,216)), "Missing Close focus ring"
    assert diff("veto-escape","veto-closed",panel)
    print("Native field editing, replacement, F2 rejection/rebind and controlled dismissal passed")

if __name__=="__main__":
    capture(root/"target/debug/plasma-gallery",folder,drive,(1060,800))
    verify()
