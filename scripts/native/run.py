"""Collect separate uninstrumented, pacing, allocation and timestamp runs."""
import os
from pathlib import Path
import subprocess as sp
import sys

out = Path('build/native')
assert os.environ['PLASMA_PRIVATE_XVFB'] == '1' and 'WAYLAND_DISPLAY' not in os.environ


def drive(mode, log, action=None):
    env = os.environ.copy()
    if mode == 'gpu':
        env['PLASMA_GPU_TIMING'] = '1'
    proc = sp.Popen([out / ('trace' if mode == 'gpu' else mode)], stderr=log, env=env)
    try:
        events = sp.run([out/'drive', action or mode], stdout=sp.PIPE, check=True, timeout=35)
        if proc.wait(timeout=6):
            raise RuntimeError(f'{mode} exit {proc.returncode}')
        if action:
            return events.stdout
        log.write(events.stdout)
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()


def capture(theme):
    proc = sp.Popen([out/'plain'])
    try:
        with sp.Popen([out/'drive', theme], stdin=sp.PIPE, stdout=sp.PIPE, text=True) as driver:
            for action in ('focus', 'return', 'switch', 'sidebar', 'checkbox', 'accent'):
                window = int(driver.stdout.readline())
                path = out / f'{theme}-{action}.png'
                sp.run(['import', '-window', str(window), path], check=True, timeout=6)
                print(path)
                driver.stdin.write('\n')
                driver.stdin.flush()
            assert driver.wait(timeout=6) == 0
        assert proc.wait(timeout=6) == 0
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()


for mode in sys.argv[1:]:
    if mode == 'capture':
        for theme in ['dark', 'light']:
            capture(theme)
    elif mode == 'compare':
        with (out/'compare-frames.log').open('wb') as log:
            stock = drive('reference', log, 'compare')
            candidate = drive('trace', log, 'compare')
        stride = 820*486*4
        assert len(stock) == len(candidate) == stride*13
        assert len({stock[i*stride:(i+1)*stride] for i in range(9)}) == 9
        changed = [i+1 for i in range(13)
                   if stock[i*stride:(i+1)*stride] != candidate[i*stride:(i+1)*stride]]
        print('Wheel steps with changed pixels', changed, flush=True)
        if changed:
            raise RuntimeError('Wheel rendering differs')
    elif mode in ['trace', 'gpu', 'alloc', 'plain']:
        with (out/f'{mode}.log').open('wb') as log:
            drive(mode, log)
        print(mode, 'ok', flush=True)
    else:
        raise ValueError(mode)
