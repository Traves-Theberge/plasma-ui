"""Compose Japanese and Korean in the real gallery. Run through ./check."""
import os, re, subprocess, sys, time
import cairo, gi
from gi.repository import Gio, GLib

assert os.environ.get('PLASMA_PRIVATE_IME') and os.environ['WAYLAND_DISPLAY'] == 'private-ime'
HOME, ROOT = os.environ['HOME'], os.environ['PLASMA_ROOT']
LAYOUT, OUT = sys.argv[1], sys.argv[2]
# Text field row, Inputs button, Track name, Notes and the Password button.
AT = {('wide', 'regular'): (261, 645, 128, 300, (421, 346)), ('wide', 'compact'): (257, 665, 119, 273, (398, 311)),
      ('narrow', 'regular'): (245, 333, 128, 300, (393, 346)), ('narrow', 'compact'): (241, 333, 119, 273, (375, 311))}
KEYS = dict(zip('qwertyuiop', range(16, 26))) | dict(zip('asdfghjkl', range(30, 39))) | dict(zip('zxcvbnm', range(44, 51)))
KEYS |= dict(zip('1234567890', range(2, 12)))
ENTER, ESC, SPACE, HANGUL = 'k:28', 'k:1', 'k:57', 's:57'
bus = Gio.bus_get_sync(Gio.BusType.SESSION)


def send(*words):
    subprocess.run([HOME + '/keys', *words], check=True, timeout=20)


def typed(text):
    return [f'k:{KEYS[c]}' for c in text]


def capture(path):
    r, w = os.pipe()
    fds = Gio.UnixFDList.new()
    fds.append(w)
    out, _ = bus.call_with_unix_fd_list_sync(
        'org.kde.KWin.ScreenShot2', '/org/kde/KWin/ScreenShot2', 'org.kde.KWin.ScreenShot2', 'CaptureWorkspace',
        GLib.Variant('(a{sv}h)', ({}, 0)), None, 0, 8000, fds, None)
    os.close(w)
    m, data = out.unpack()[0], b''
    while len(data) < m['stride'] * m['height']:
        data += os.read(r, 1 << 20)
    os.close(r)
    full = cairo.ImageSurface.create_for_data(bytearray(data), cairo.FORMAT_ARGB32, m['width'], m['height'], m['stride'])
    size = (820, 486) if LAYOUT == 'wide' else (480, 470)
    crop = cairo.ImageSurface(cairo.FORMAT_RGB24, *size)
    c = cairo.Context(crop)
    c.set_source_surface(full, 0, 0)
    c.paint()
    crop.write_to_png(path)


def engine(name):
    # ibus also runs setxkbmap, which fails without X. Check the result instead.
    subprocess.run(['ibus', 'engine', name], capture_output=True, timeout=5)
    now = subprocess.run(['ibus', 'engine'], capture_output=True, timeout=5, text=True).stdout.strip()
    assert now == name, now


class App:
    count = 0

    def __init__(self, theme, density):
        folder = HOME + '/config/plasma-ui-gallery'
        os.makedirs(folder, exist_ok=True)
        with open(folder + '/appearance', 'w') as f:
            f.write(f"1{['dark', 'light', 'contrast'].index(theme)}0{int(density == 'compact')}\n")
        App.count += 1
        self.log = f'{HOME}/app{App.count}.log'
        self.proc = subprocess.Popen([ROOT + '/build/native/plain'], stdout=subprocess.DEVNULL,
                                     stderr=open(self.log, 'w'), env=os.environ | {'WAYLAND_DEBUG': 'client'})
        self.mark, self.name = 0, f'{theme}-{LAYOUT}-{density}'
        self.row, self.inputs, self.track, self.notes, self.password = AT['narrow' if LAYOUT == 'narrow' else 'wide', density]
        for _ in range(50):
            time.sleep(.1)
            if 'wl_surface#' in open(self.log, errors='replace').read():
                break
        time.sleep(.6)

    def step(self, *words, shot=None, until=None):
        """Send keys, then return the input-method messages they caused.
        On a busy machine the expected one can be late, so until waits for it."""
        send(*words, 'w:200')
        for _ in range(30):
            text = open(self.log, errors='replace').read()
            got = [line for line in text[self.mark:].splitlines() if 'zwp_text_input_v3' in line]
            if not until or until(got):
                break
            time.sleep(.1)
        self.mark = len(text)
        if shot:
            capture(f'{OUT}/{self.name}-{shot}.png')
        return got

    def open(self):
        """Go to the Inputs page. A new window can miss clicks while it opens.
        The page focuses Track name, which turns text input on."""
        for _ in range(5):
            got = self.step('w:250', f'p:80,{self.row}', 'w:200', f'p:{self.inputs},20')
            if on(got):
                return got
        raise AssertionError('Text field page did not open')

    def close(self):
        assert self.proc.poll() is None, 'gallery exited'
        self.proc.kill()
        self.proc.wait()


def carets(lines):
    """Where the app put the caret, for the input method's window."""
    return [tuple(map(int, m)) for line in lines
            for m in re.findall(r'set_cursor_rectangle\((-?\d+), (-?\d+), (-?\d+), (-?\d+)\)', line)]


def texts(lines, event):
    return [m for line in lines for m in re.findall(event + r'\("([^"]*)"', line)]


def on(lines):
    """Whether the app's last request left the input method on."""
    last = [line for line in lines if '.enable()' in line or '.disable()' in line]
    return '.enable()' in last[-1] if last else None


def draft(text):
    """Waits for the input method to show this unfinished text."""
    return lambda got: texts(got, 'preedit_string')[-1:] == [text]


def commit(got):
    return bool(texts(got, 'commit_string'))


def compose(app, y, shot):
    """Type にほん, pick the second candidate and commit it."""
    got = app.step(*typed('nihon'), until=draft('にほn'))
    assert texts(got, 'preedit_string')[-1] == 'にほn', got
    x = [c[0] for c in carets(got)]
    assert x == sorted(x) and x[-1] > x[0] + 15, x
    assert all(c[1] <= y <= c[1] + c[3] for c in carets(got)), (y, carets(got))
    # The candidate window needs a moment to open.
    got = app.step(SPACE, SPACE, 'w:250', shot=shot)
    shown = texts(got, 'preedit_string')[-1]
    assert 'にほ' not in shown, shown
    got = app.step(ENTER, until=commit)
    assert texts(got, 'commit_string') == [shown], (shown, got)
    return shown


def warm():
    """Open the candidate window once, so its slow first start hits no check."""
    engine('anthy')
    app = App('dark', 'regular')
    app.step('p:80,54', *typed('nihon'), SPACE, SPACE, 'w:1200', ESC, ESC, ESC)
    app.close()
    engine('anthy')


def run(theme, density):
    app = App(theme, density)
    got = app.open()
    assert abs(carets(got)[-1][1] + 11 - app.track) < 6, got
    compose(app, app.track, 'field')

    got = app.step('w:250', f'p:300,{app.notes}', until=on)
    left = carets(got)[-1]
    assert on(got) and left[1] <= app.notes <= left[1] + left[3] + 6, got
    compose(app, left[1] + 5, 'notes')

    # Leaving Notes drops the unfinished text and resets the input method.
    got = app.step(*typed('go'), until=draft('ご'))
    assert texts(got, 'preedit_string')[-1] == 'ご', got
    got = app.step('w:250', f'p:300,{app.track}', shot='away', until=on)
    assert not texts(got, 'commit_string'), got
    assert any('.disable()' in line for line in got) and on(got), got
    assert carets(got)[-1][1] < app.track < carets(got)[-1][1] + carets(got)[-1][3], got

    # Escape twice, first out of the reading and then out of the field's text.
    got = app.step(*typed('go'), ESC, ESC)
    assert not texts(got, 'commit_string'), got

    # A hidden password keeps the input method off.
    got = app.step('w:250', 'p:%d,%d' % app.password, until=lambda got: on(got) is False)
    assert on(got) is False, got
    got = app.step(*typed('nihon'), shot='password')
    assert not got, got
    app.close()
    engine('anthy')
    print('ok', app.name, flush=True)


def korean():
    """Hangul moves a finished letter to the next syllable as you type."""
    engine('hangul')
    app = App('dark', 'regular')
    app.open()
    app.step(f'p:300,{app.notes}', HANGUL)
    got = app.step(*typed('gks'), until=draft('한'))
    assert texts(got, 'preedit_string')[-1] == '한', got
    got = app.step(*typed('n'), until=commit)
    assert texts(got, 'commit_string') == ['하'] and texts(got, 'preedit_string')[-1] == '누', got
    app.step(shot='hangul')
    got = app.step(ENTER, until=commit)
    assert texts(got, 'commit_string') == ['누'], got
    app.close()
    print('ok', app.name, 'hangul', flush=True)


def cost(theme):
    """Count frames and process time while composing and while waiting."""
    app = App(theme, 'regular')
    app.open()
    app.step(f'p:300,{app.notes}', *typed('ni'), 'w:300')

    def spent():
        fields = open(f'/proc/{app.proc.pid}/stat').read().rsplit(')', 1)[1].split()
        return (int(fields[11]) + int(fields[12])) * 1000 / os.sysconf('SC_CLK_TCK')

    def frames():
        return len(re.findall(r'-> wl_surface#\d+\.commit\(', open(app.log, errors='replace').read()))

    f, t = frames(), spent()
    time.sleep(3)
    idle = frames() - f, spent() - t
    f, t = frames(), spent()
    send(*typed('hongo' * 8), 'w:300')
    print(f'cost {theme} idle_frames={idle[0]} idle_cpu_ms={idle[1]:.0f} keys=40 frames={frames() - f} cpu_ms={spent() - t:.0f}', flush=True)
    assert idle[0] == 0, idle
    app.close()
    engine('anthy')


if __name__ == '__main__':
    warm()
    if LAYOUT == 'cost':
        for theme in ('dark', 'light', 'contrast'):
            cost(theme)
        sys.exit()
    for theme in ('dark', 'light', 'contrast'):
        for density in ('regular', 'compact'):
            run(theme, density)
    if LAYOUT == 'wide':
        korean()
