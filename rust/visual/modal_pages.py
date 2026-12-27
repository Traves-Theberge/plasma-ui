"""Drive the public gallery separately from the small paired scene."""
from gallery import capture,root,folder,frame
from PIL import ImageChops
import time

def exercise(snap,key):
    def choose(query,old=""):
        snap("filter-"+query,(108,54))
        key(0xff57)
        for _ in old:key(0xff08)
        for c in query:key(ord(c))
        snap(query,(63,84))
    choose("dialog")
    snap("workspace-page",(272,158))
    key(0xff09)
    key(0xff09)
    snap("workspace-end")
    key(0xff0d)
    snap("workspace-out")
    choose("alert","dialog")
    snap("alert-off",(543,158))
    snap("alert-disabled",(414,158))
    key(0xff09)
    snap("alert-tab")
    key(0xff1b)
    snap("alert-on",(543,158))
    snap("alert-start",(270,158))
    key(0xff09)
    key(0xff0d)
    snap("alert-completed")
    snap("alert-danger",(407,158))
    key(0xff09)
    key(0xff0d)
    snap("alert-running")
    key(0xff1b)
    snap("alert-aborted")
    time.sleep(2.1)
    snap("alert-late")
    snap("alert-light",(843,20))
    snap("alert-light-open",(405,158))
    key(0xff1b)

def verify():
    def diff(a,b,box):
        return ImageChops.difference(frame(a),frame(b)).crop(box).getbbox()
    assert diff("workspace-page","workspace-end",(342,332,720,535))
    assert not diff("workspace-page","workspace-end",(346,251,662,306))
    assert diff("workspace-end","workspace-out",(342,332,720,535))
    assert not diff("alert-disabled","alert-tab",(335,315,722,475))
    assert diff("alert-off","alert-on",(510,145,605,172))
    assert diff("alert","alert-completed",(215,179,399,210))
    assert diff("alert-danger","alert-running",(340,330,715,469))
    assert not diff("alert-aborted","alert-late",(202,117,769,479))
    assert frame("alert-light-open").getpixel((532,400))[0]>190
    print("Gallery workspace traversal, alert disable, completion, cancellation, late result and light palette passed")

if __name__=="__main__":
    capture(root/"target/debug/plasma-gallery",folder,exercise,(1060,800))
    verify()
