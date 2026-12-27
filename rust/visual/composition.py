"""Additional light gallery states after the full navigation pass."""
from gallery import capture, root, folder, pages, frame
from PIL import ImageChops

def states(snap,key):
    def page(name):
        snap(name+"-light",(76,104+28*pages.index(name)+(22 if pages.index(name)>=2 else 0)))
    snap("switch-light",(840,20))
    page("icons")
    page("slot")
    page("popover")
    snap("hover-tip",hover=(568,163))
    snap("leave-tip",hover=(4,4))
    snap("panel-light",(243,159))
    key(0xff1b)
    page("menu")
    snap("menu-light-open",(249,159))
    key(0xff54)
    key(0xff0d)
    snap("chosen-light")
    page("schedule")
    snap("started-light",(239,159))
    snap("late-light",(456,159))

if __name__=="__main__":
    capture(root/"target/debug/plasma-gallery",folder,states,(1060,800))
    for title in ("icons","slot","menu","popover","schedule"):
        assert frame(title+"-light").getpixel((205,50))[0]>200
    print("Five light gallery pages captured")
    for before,after,box in [
        ("slot","composed",(214,181,280,207)),
        ("composed","locked-slot",(215,148,284,176)),
        ("popover","open-panel",(215,179,411,247)),
        ("panel-closed","reopened",(215,179,411,247)),
        ("hover-tip","leave-tip",(500,178,756,226)),
        ("help","dismissed",(500,178,756,226)),
        ("menu","open-menu",(215,179,411,271)),
        ("open-menu","menu-next",(219,239,407,267)),
        ("menu","chosen",(329,148,410,176)),
        ("chosen","menu-return",(215,179,411,271)),
        ("schedule","running",(290,181,510,211)),
        ("running","late",(215,181,260,211)),
        ("menu-light","chosen-light",(329,148,410,176)),
        ("popover-light","panel-light",(215,179,411,247)),
        ("started-light","late-light",(215,181,260,211)),
    ]:
        assert ImageChops.difference(frame(before),frame(after)).crop(box).getbbox(), (before,after)
    print("Composition, panel return, tooltip dismissal, disabled menu skip and coalesced ticks passed")
