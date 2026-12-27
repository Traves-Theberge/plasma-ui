"""Drive only test-owned Xvfb servers. Run via visual/check under the heavy lock."""
import ctypes as c
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile
import time

from PIL import Image, ImageChops
from verify import verify


def capture(binary, folder, scenario=None, size=(472, 334), args=(), shutdown=None):
    width, height = size
    folder.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as home:
        env = {**os.environ, "HOME": home, "XDG_RUNTIME_DIR": home,
               "DBUS_SESSION_BUS_ADDRESS": "unix:path=/dev/null", "XDG_SESSION_TYPE": "x11"}
        for key in ("WAYLAND_DISPLAY", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XAUTHORITY"):
            env.pop(key, None)
        env["PLASMA_TEST_FACE"] = sp.check_output(
            ["fc-match", "-f", "%{family[0]}", "sans-serif:weight=medium"], env=env, text=True
        )
        lvp = Path("/usr/share/vulkan/icd.d/lvp_icd.x86_64.json")
        if lvp.exists():
            env["VK_DRIVER_FILES"] = str(lvp)
        with sp.Popen(["Xvfb", "-displayfd", "1", "-screen", "0", f"{max(640, width)}x{max(480, height)}x24", "-nolisten", "tcp"],
                      stdout=sp.PIPE, env=env) as server:
            try:
                number = server.stdout.readline().strip()
                if not number.isdigit():
                    raise RuntimeError("Private Xvfb failed to start")
                env["DISPLAY"] = ":" + number.decode()
                with sp.Popen([binary,*args], env=env) as app:
                    try:
                        drive(env, app, folder, scenario, size)
                    finally:
                        try:
                            if shutdown and app.poll() is None:
                                shutdown()
                                app.wait(timeout=5)
                        finally:
                            if app.poll() is None:
                                app.terminate()
            finally:
                server.terminate()


def drive(env, app, folder, scenario, size):
    x = c.CDLL("libX11.so.6")
    xt = c.CDLL("libXtst.so.6")
    x.XOpenDisplay.restype = c.c_void_p
    display = c.c_void_p(x.XOpenDisplay(env["DISPLAY"].encode()))
    if not display:
        raise RuntimeError("Cannot open private display")

    def client():
        x.XDefaultRootWindow.restype = c.c_ulong
        root = c.c_ulong(x.XDefaultRootWindow(display))
        for _ in range(80):
            ids = c.POINTER(c.c_ulong)()
            count = c.c_uint()
            parent, tree = c.c_ulong(), c.c_ulong()
            x.XQueryTree(display, root, c.byref(tree), c.byref(parent), c.byref(ids), c.byref(count))
            try:
                for win in ids[:count.value] if count.value else []:
                    args = [c.c_int() for _ in range(6)]
                    if not x.XGetGeometry(display, win, c.byref(tree), *map(c.byref, args)):
                        continue
                    a, b, w, h, border, _ = [v.value for v in args]
                    if (w, h) == size:
                        return win, a + border, b + border
            finally:
                if ids:
                    x.XFree(ids)
            time.sleep(0.1)
        raise RuntimeError(f"Expected a {size} client window")

    def move(a, b):
        xt.XTestFakeMotionEvent(display, 0, a, b, 0)
        x.XSync(display, 0)

    def key(symbol, shift=False):
        shift_key = x.XKeysymToKeycode(display, 0xffe1)
        code = x.XKeysymToKeycode(display, symbol)
        if shift:
            xt.XTestFakeKeyEvent(display, shift_key, 1, 0)
        xt.XTestFakeKeyEvent(display, code, 1, 20)
        xt.XTestFakeKeyEvent(display, code, 0, 50)
        if shift:
            xt.XTestFakeKeyEvent(display, shift_key, 0, 0)
        x.XSync(display, 0)
        time.sleep(0.1)

    def snap(name, point=None, resize=None, hover=None, drag=None, button=1, interrupt=None):
        if interrupt:
            # Drop and restore focus while the primary press is outstanding.
            # XSetInputFocus targets this private Xvfb connection exclusively.
            move(left+interrupt[0],top+interrupt[1])
            xt.XTestFakeButtonEvent(display,1,1,30)
            x.XSync(display,0)
            time.sleep(.15)
            x.XSetInputFocus(display,0,1,0)
            x.XSync(display,0)
            time.sleep(.2)
            x.XSetInputFocus(display,win,1,0)
            x.XSync(display,0)
            time.sleep(.15)
            xt.XTestFakeButtonEvent(display,1,0,30)
            x.XSync(display,0)
            move(left+4,top+4)
        if drag:
            start,*moves=drag
            move(left+start[0],top+start[1])
            xt.XTestFakeButtonEvent(display,1,1,40)
            for a,b in moves:
                xt.XTestFakeMotionEvent(display,0,left+a,top+b,60)
            xt.XTestFakeButtonEvent(display,1,0,60)
            x.XSync(display,0)
            move(left+4,top+4)
        if hover:
            move(left+hover[0],top+hover[1])
        if resize:
            x.XResizeWindow(display, c.c_ulong(win), *resize)
            x.XSync(display, 0)
            time.sleep(0.35)
        if point:
            move(left + point[0], top + point[1])
            xt.XTestFakeButtonEvent(display, button, 1, 60)
            xt.XTestFakeButtonEvent(display, button, 0, 60)
            x.XSync(display, 0)
        if point or name == "dark":
            move(left + 4, top + 4)
        time.sleep(0.35)
        if app.poll() is not None:
            raise RuntimeError(f"Window exited before {name}")
        sp.run(["import", "-window", str(win), folder / f"{name}.png"], env=env, check=True)

    try:
        win, left, top = client()
        # A mapped window can still contain an empty swapchain. Wait for
        # actual client content before sending any input, including Reset.
        probe = folder / "startup.png"
        deadline = time.monotonic() + 12
        while time.monotonic() < deadline:
            if app.poll() is not None:
                raise RuntimeError("Client exited before the first frame")
            if sp.run(["import", "-window", str(win), probe], env=env).returncode == 0:
                with Image.open(probe) as frame:
                    if frame.convert("RGB").getcolors(1) is None:
                        probe.unlink()
                        break
            time.sleep(0.15)
        else:
            raise RuntimeError("Client did not paint within 12 seconds")
        x.XSetInputFocus(display, win, 1, 0)
        x.XSync(display, 0)
        if scenario is not None:
            scenario(snap, key)
            return
        snap("dark")
        snap("disabled", (395, 30))
        snap("pin", (288, 66))
        snap("label", (52, 168))
        snap("locked", (428, 222))
        snap("thumb", (442, 265))
        snap("offline", (50, 306))
        snap("detail", (60, 184))
        snap("light", (68, 30))
        snap("contrast", (68, 30))
        snap("anchor", (434, 176))
        key(0xff09)
        snap("forward")
        key(0x20)
        snap("space")
        key(0xff09, shift=True)
        snap("back")
        key(0xff0d)
        snap("enter")
        snap("quiet", (284, 30))
        key(0xff09)
        snap("delete-focus")
        key(0xff0d)
        snap("delete-enter")
        key(0xff09)
        key(0xff09)
        snap("pin-focus")
        key(0x20)
        snap("pin-space")
    finally:
        x.XCloseDisplay(display)


def read(folder, state):
    return Image.open(folder / f"{state}.png").convert("RGB")


if __name__ == "__main__":
    blood, rust, out = map(Path, sys.argv[1:])
    for binary, name in [(blood, "reference"), (rust, "port")]:
        capture(binary.resolve(), out / name)
    states = ("dark", "disabled", "pin", "label", "locked", "thumb", "offline", "detail",
              "light", "contrast", "anchor", "forward", "space", "back", "enter",
              "quiet", "delete-focus", "delete-enter", "pin-focus", "pin-space")
    for state in states:
        a, b = [read(out / folder, state) for folder in ("reference", "port")]
        pair = Image.new("RGB", (952, 334), "#777777")
        pair.paste(a)
        pair.paste(b, (480, 0))
        pair.save(out / f"{state}.png")
        print(state, "different pixels", sum(n for n, p in ImageChops.difference(a,b).getcolors(472*334) if p != (0,0,0)))
    verify({folder: {s: read(out / folder, s) for s in states}
            for folder in ("reference","port")})
    print("Button, toggle and switch geometry, pointer and keyboard checks passed.")
