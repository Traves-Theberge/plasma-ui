"""Monitor the isolated test processes from outside their event loops."""
import argparse
import contextlib
import ctypes
import json
import math
import mmap
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import time

from PIL import ImageGrab

if os.environ.get("PLASMA_PRIVATE_XVFB") != "1" or os.getenv("WAYLAND_DISPLAY"):
    raise SystemExit("Use scripts/native/idle/run on its private display.")
tools = Path.home()
counts = struct.Struct("=4Q")


def pixel(x, y):
    return ImageGrab.grab(bbox=(x, y, x+1, y+1), xdisplay=os.environ["DISPLAY"]).getpixel((0, 0))[:3]


def expect(x, y, color):
    until = time.monotonic() + 5
    while pixel(x, y) != color:
        if time.monotonic() > until:
            raise RuntimeError(f"Unexpected UI at {x},{y}: {pixel(x,y)}, wanted {color}")
        time.sleep(.05)


@contextlib.contextmanager
def launch(binary, title):
    with tempfile.TemporaryFile() as f:
        f.truncate(counts.size)
        with mmap.mmap(f.fileno(), counts.size) as counters:
            p = subprocess.Popen([binary], pass_fds=(f.fileno(),), env=dict(
                os.environ, LD_PRELOAD=str(tools/"count.so"), PLASMA_IDLE_FD=str(f.fileno())))
            try:
                until = time.monotonic() + 12
                while not counts.unpack(counters)[0]:
                    if p.poll() is not None or time.monotonic() > until:
                        raise RuntimeError(f"Missing first successful present in {binary}, exit={p.poll()}")
                    time.sleep(.03)
                yield p, counters
                subprocess.run([tools/"control", title], check=True)
                if p.wait(timeout=6):
                    raise RuntimeError(f"{binary} did not close cleanly")
            finally:
                if p.poll() is None:
                    p.kill()
                    p.wait()


def check(app, binary, observe, seconds):
    gallery = app == "gallery"
    title = "Plasma UI" if gallery else "Input Overlay"
    start = (169, 156, 244)
    stop = (196, 64, 83)
    with launch(binary, title) as (p, counters):
        proc = Path("/proc") / str(p.pid)
        cpu = ctypes.c_int()
        if ctypes.CDLL(None).clock_getcpuclockid(p.pid, ctypes.byref(cpu)):
            raise RuntimeError("Could not read child CPU clock")

        def read():
            main = int((proc/"schedstat").read_text().split()[0])
            return (time.monotonic_ns(), time.clock_gettime_ns(cpu.value), main, *counts.unpack(counters))

        def sample(name, duration, active=False):
            before = read()
            time.sleep(duration)
            elapsed, ticks, main, frames, failed, waits, expired = (
                b-a for b, a in zip(read(), before))
            dt = elapsed/1e9
            rss = int((proc/"status").read_text().split("VmRSS:")[1].split()[0])
            print(json.dumps(dict(rss_kib=rss, binary=str(binary), app=app, phase=name,
                                  seconds=round(dt, 5), presents=frames, failed=failed,
                                  fps=round(frames/dt, 4), wakes=waits, timeouts=expired,
                                  wakes_s=round(waits/dt, 4), cpu_pct=round(100*ticks/elapsed, 5),
                                  main_pct=round(100*main/elapsed, 5))))
            if failed or not waits or (active and not frames):
                raise RuntimeError(f"{app} {name} missing a valid poll or presentation")
            if observe:
                return
            # One boundary wake is allowed. Devices still samples once a second.
            interval = 1 if name == "devices_running" else 2
            if not active and (frames or waits > math.ceil(duration / interval) + 1):
                raise RuntimeError(f"{app} {name} failed the idle budget")
            if active and waits > 3 * frames + 6:
                raise RuntimeError(f"{app} {name} polled continuously between samples")

        def click(x, y):
            subprocess.run([tools/"control", title, str(x), str(y)], check=True)
            time.sleep(.28)

        time.sleep(1.2)
        sample("idle", seconds)
        if args.home_only:
            return
        captures = args.focus or args.management or args.keyboard or args.semantics or args.readme
        if captures:
            def key(name):
                subprocess.run([tools/"control", title, name], check=True)
                time.sleep(.20)

            def capture(name):
                frame = ImageGrab.grab(bbox=(0, 0, 820, 486), xdisplay=os.environ["DISPLAY"])
                if args.readme:
                    suffix = "-light" if theme == "light" else ""
                    frame.save(captures / f"{name}{suffix}.png")
                else:
                    frame.save(captures / f"{theme}-{name}.png")

            captures.mkdir(parents=True, exist_ok=True)
            for theme in ("dark", "light"):
                ring = (0, 229, 255) if theme == "dark" else (0, 108, 121)
                if theme == "light":
                    click(68, 101)
                    click(681, 101)
                if args.readme:
                    expect(679, 149, start if theme == "dark" else (98, 76, 202))
                    capture("gallery")
                    click(68, 126)
                    expect(250, 358, start if theme == "dark" else (98, 76, 202))
                    click(250, 358)
                    expect(250, 358, stop)
                    capture("overlay")
                    click(250, 358)
                    continue
                if args.semantics:
                    dark = theme == "dark"
                    accent = start if dark else (98, 76, 202)
                    empty = (11, 11, 11) if dark else (244, 245, 247)
                    click(68, 198)
                    click(775, 20)
                    key("Tab")
                    if not observe:  # The baseline had only the Hidden files row.
                        expect(193, 114, ring)
                        expect(205, 111, accent)
                        expect(205, 114, (22, 18, 31) if dark else (255, 255, 255))
                        expect(205, 147, accent)
                        expect(205, 177, empty)
                    capture("checkbox")
                    sample(f"{theme}_checkbox", seconds)
                    if not observe:
                        key("space")
                        expect(205, 177, accent)
                        key("Return")
                        expect(205, 147, empty)
                        expect(205, 177, empty)
                        key("Tab")
                        expect(193, 147, ring)
                        key("space")
                        expect(205, 111, accent)
                        expect(205, 177, empty)
                        key("Tab")
                        expect(193, 177, ring)
                        click(205, 207)  # Disabled Protected files.
                        expect(205, 207, empty)
                        expect(205, 147, accent)
                    click(68, 273)
                    click(775, 20)
                    key("Tab")
                    key("Ctrl+a")
                    key("BackSpace")
                    expect(193, 140, ring)
                    # Check the note's foreground across the text run. A single
                    # glyph edge can be blended differently by the rasterizer.
                    def note_color(color):
                        note = ImageGrab.grab(bbox=(193, 160, 410, 183), xdisplay=os.environ["DISPLAY"])
                        if not any(rgb == color for _, rgb in note.convert("RGB").getcolors(10000)):
                            raise RuntimeError(f"Missing {theme} note foreground {color}")
                    note_color((255, 147, 167) if dark else (161, 38, 67))
                    capture("field")
                    key("x")
                    note_color((165, 165, 165) if dark else (91, 96, 106))
                    key("Tab")
                    sample(f"{theme}_field_blurred", seconds)
                    click(68, 298)
                    click(775, 20)
                    key("Tab")
                    key("Return")
                    expect(803, 128, ring)
                    expect(195, 128, (235, 184, 115) if dark else (137, 80, 0))
                    capture("status")
                    sample(f"{theme}_status", seconds)
                    continue
                if args.keyboard:
                    click(68, 448)
                    click(775, 20)  # Reset retained settings for the second theme.
                    key("Ctrl+k")
                    expect(225, 92, ring)
                    key("Right")
                    expect(400, 92, ring)  # Move has focus while Select is still active.
                    expect(225, 92, start if theme == "dark" else (98, 76, 202))
                    capture("manual")
                    sample(f"{theme}_manual", seconds)
                    key("Right")
                    expect(710, 92, ring)  # Skip Erase.
                    key("Return")
                    key("Tab")
                    expect(700, 169, ring)
                    expect(710, 92, start if theme == "dark" else (98, 76, 202))
                    key("Shift+Tab")
                    expect(710, 92, ring)
                    key("Alt+m")
                    expect(400, 92, ring)
                    key("Alt+e")
                    expect(400, 92, ring)
                    click(784, 181)  # RTL
                    click(696, 219)  # Automatic
                    click(769, 219)  # Clamp
                    key("Ctrl+k")
                    expect(551, 92, ring)
                    key("Left")
                    expect(225, 92, ring)  # Draw is now at the left edge.
                    key("Left")
                    expect(225, 92, ring)
                    key("Home")
                    expect(710, 92, ring)
                    key("Left")
                    expect(551, 92, ring)
                    click(717, 181)  # Vertical
                    key("Ctrl+k")
                    expect(803, 137, ring)
                    key("Down")
                    expect(803, 201, ring)
                    capture("automatic")
                    sample(f"{theme}_automatic", seconds)
                    key("Up")
                    expect(803, 137, ring)
                    key("End")
                    expect(803, 201, ring)
                    key("Shift+Tab")
                    expect(803, 60, ring)  # Integer-aligned right edge of Focus tools.
                    key("Tab")
                    expect(803, 201, ring)
                    click(530, 137)  # Move sets the remembered stop.
                    click(530, 170)  # Disabled Erase must leave it alone.
                    key("Ctrl+k")
                    expect(803, 137, ring)
                    continue
                if args.management:
                    click(68, 423)
                    click(769, 171)  # Manage Projects
                    key("Tab")
                    expect(242, 266, ring)
                    capture("manage")
                    key("Tab")
                    key("Return")
                    expect(445, 260, ring)  # Cancel first in the nested confirmation.
                    sample(f"{theme}_nested", seconds)
                    key("Escape")
                    expect(242, 295, ring)  # Back on Remove view.
                    key("Shift+Tab")
                    key("Return")
                    expect(803, 222, ring)  # Projects disabled, now on Archive.
                    capture("return")
                    sample(f"{theme}_return", seconds)
                    key("Delete")
                    expect(803, 116, ring)  # No successor, move back to Inbox.
                    key("Delete")
                    expect(803, 60, ring)   # Restore all is the last live action.
                    key("Return")
                    expect(803, 116, ring)
                    key("Return")
                    key("Shift+Tab")
                    key("Return")
                    expect(445, 260, ring)
                    key("Tab")
                    key("Return")
                    expect(803, 116, ring)  # Removed Inbox. Projects took its slot.
                    key("Shift+Tab")
                    expect(803, 60, ring)
                    key("Return")
                    expect(803, 116, ring)
                    continue
                click(68, 398)
                click(254, 152)
                key("Tab")
                expect(315, 229, ring)  # Navigation
                capture("modal")
                sample(f"{theme}_modal", seconds)
                key("Tab")
                expect(315, 295, ring)  # Workspace skips Editing.
                key("Shift+Tab")
                expect(315, 229, ring)
                key("Return")
                expect(577, 199, ring)  # Sole Close target in detail.
                key("Shift+Tab")
                expect(577, 199, ring)
                key("Escape")
                expect(315, 229, ring)
                key("Escape")
                click(223, 288)
                key("Shift+Tab")
                expect(338, 280, ring)  # Done
                capture("inline")
                sample(f"{theme}_inline", seconds)
                key("Tab")
                expect(215, 280, ring)  # Previous
                key("Escape")
                expect(215, 280, ring)  # Browse restored
                key("Return")
                key("Shift+Tab")
                expect(338, 280, ring)
                key("Return")
            return
        if gallery:
            click(68, 126)
        xy = (250, 358) if gallery else (27, 376)
        expect(*xy, start)
        click(*xy)
        expect(*xy, stop)
        sample("running", 2.5, True)
        if not gallery:
            click(359, 34)  # Diagnostics opens the static Devices tab.
            expect(27, 406, stop)
            expect(451, 405, start)
            sample("devices_running", seconds)
            click(211, 101)  # Activity needs live counts again.
            sample("activity_running", 2.5, True)
            click(424, 406)  # Back
            expect(*xy, stop)
        click(*xy)
        expect(*xy, start)
        time.sleep(.85)
        sample("stopped", seconds)


parser = argparse.ArgumentParser()
parser.add_argument("--gallery", type=Path)
parser.add_argument("--overlay", type=Path)
parser.add_argument("--observe", action="store_true", help="record baseline without idle budgets")
parser.add_argument("--seconds", type=float, default=6)
modes = parser.add_mutually_exclusive_group()
modes.add_argument("--readme", type=Path, help="capture the overview and simulated session in both themes")
modes.add_argument("--semantics", type=Path, help="check checkbox, field and status in both themes")
modes.add_argument("--keyboard", type=Path, help="exercise roving focus and shortcuts in both themes")
modes.add_argument("--management", type=Path, help="exercise managed focus return and save captures here")
modes.add_argument("--focus", type=Path, help="exercise the focus gallery and save captures here")
parser.add_argument("--home-only", action="store_true")
args = parser.parse_args()
if (args.focus or args.management or args.keyboard or args.semantics or args.readme) and (not args.gallery or args.overlay or args.home_only):
    parser.error("Use a capture directory with --gallery only")
if not (args.gallery or args.overlay) or args.seconds < 3:
    parser.error("Pass a release --gallery or --overlay and at least 3 seconds")
for key in ("gallery", "overlay"):
    if path := getattr(args, key):
        check(key, path.resolve(strict=True), args.observe, args.seconds)
