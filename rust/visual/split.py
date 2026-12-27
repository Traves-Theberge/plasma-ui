"""Verify manual menu commit and independent primary activation in the gallery."""
from gallery import root, folder, capture, frame
from PIL import ImageChops

def exercise(snap,key):
    snap("split-filter",(113,55))
    for ch in "split":
        key(ord(ch))
    snap("split",(60,84))
    snap("split-open",(354,162))
    key(ord("g"))
    snap("split-match")
    key(0xff0d)
    snap("split-commit")
    key(0xff09,True)
    key(0x20)
    snap("split-apply")
    snap("split-light",(840,20))
    snap("split-pointer",(357,162))
    snap("split-choice",(372,198))
    snap("split-applied",(249,160))

def verify():
    def changed(a,b,rect):
        return ImageChops.difference(frame(a),frame(b)).crop(rect).getbbox()
    primary=(218,150,307,173)
    result=(415,152,485,170)
    assert changed("split-open","split-match",(336,238,516,271))
    assert changed("split","split-commit",primary)
    assert changed("split-commit","split-apply",result)
    assert changed("split-light","split-choice",primary)
    assert changed("split-choice","split-applied",result)
    print("Split button pointer, prefix navigation, keyboard commit and primary action passed")

if __name__=="__main__":
    capture(root/"target/debug/plasma-gallery",folder,exercise,(1060,800))
    verify()
