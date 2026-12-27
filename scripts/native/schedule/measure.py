"""Measure the host, including the real unmap and remap, from another process."""
import ctypes
import json
import mmap
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time

from PIL import ImageGrab

assert __debug__ and os.environ['PLASMA_PRIVATE_XVFB'] == '1' and not os.getenv('WAYLAND_DISPLAY')
_, revision, run = sys.argv
assert revision in ('before', 'after')
counts = struct.Struct('=6Q')
home = Path.home()


def measure(p, memory):
    clock = ctypes.c_int()
    assert ctypes.CDLL(None).clock_getcpuclockid(p.pid, ctypes.byref(clock)) == 0

    def read():
        return time.monotonic_ns(), time.clock_gettime_ns(clock.value), *counts.unpack(memory)

    hidden_ticks = None
    for index, name in enumerate(('idle', 'active', 'hidden', 'restored'), 1):
        line = p.stderr.readline()
        while line and not line.startswith('phase '):
            print(line.rstrip(), file=sys.stderr)
            line = p.stderr.readline()
        assert line.startswith(f'phase {index} ticks '), (name, line, p.poll())
        ticks = int(line.split()[-1])
        if name == 'hidden':
            hidden_ticks = ticks
            assert ticks > 0
        if name == 'restored' and revision == 'after':
            assert ticks == hidden_ticks, (hidden_ticks, ticks)
        time.sleep(.55)
        pixel = ImageGrab.grab(bbox=(1, 1, 2, 2), xdisplay=os.environ['DISPLAY']).getpixel((0, 0))[:3]
        assert pixel == ((0, 0, 0) if name == 'hidden' else (11, 11, 11)), (name, pixel)
        before = read()
        time.sleep(4)
        ns, cpu, frames, failed, wakes, timeouts, allocs, size = [b-a for a, b in zip(before, read())]
        rss = int((Path('/proc') / str(p.pid) / 'status').read_text().split('VmRSS:')[1].split()[0])
        print(json.dumps(dict(revision=revision, run=int(run), phase=name, ticks_at_entry=ticks,
            seconds=round(ns/1e9, 5), cpu_pct=round(cpu*100/ns, 5), presents=frames, failed=failed,
            wakes=wakes, timeouts=timeouts, allocs=allocs, alloc_bytes=size, rss_kib=rss)))
        assert p.poll() is None and failed == 0 and wakes > 0
        if name == 'active':
            assert 7 <= frames <= 10
        elif revision == 'after':
            assert frames == allocs == size == 0 and wakes <= 3
    assert p.wait(timeout=6) == 0


with tempfile.TemporaryFile() as f:
    f.truncate(counts.size)
    with mmap.mmap(f.fileno(), counts.size) as memory:
        child = subprocess.Popen([f'build/native/schedule-{revision}'], pass_fds=(f.fileno(),),
            env=dict(os.environ, LD_PRELOAD=str(home/'count.so'), PLASMA_IDLE_FD=str(f.fileno())),
            stderr=subprocess.PIPE, text=True)
        try:
            measure(child, memory)
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()
