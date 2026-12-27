"""Stage original gallery builders in the private Blood fixture."""
import sys
from pathlib import Path
focus=Path("examples/gallery/focus.blood").read_text()
alert=Path("examples/gallery/alert.blood").read_text()
def part(s,start,end):
    a=s.index(start)
    return s[a:s.index(end,a)]
with Path(sys.argv[1]).open("a") as dest:
    print(part(alert,"const CLEARING","fn alert_opener"),alert[alert.index("fn alert_event"):],file=dest)
    print(part(focus,"priv fn detail_dialog","fn focus_dialog"),file=dest)
    print(part(focus,"pub fn dialog_key","/// Intercept only"),file=dest)
    print("""fn workspace(s: State, owner: plasma.FocusScope, mut v: ui.View<Msg>, p: plasma.Palette) {
        let root = s.root
        let demo = s.focus
        let pinned = s.pinned
        let .Some(layer) = root.top_layer() else { return }
        let portal = plasma.Portal { host: ui.key("shell"),origin: origin(),owner }
    """,part(focus,"let _ = detail_dialog(demo.workspace).render",'    } else {\n        let dialog = plasma.Dialog'),"}",file=dest)
