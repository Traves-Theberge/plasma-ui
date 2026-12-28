"""Copy between real gallery windows and other programs. Run through ./check-clipboard."""
import subprocess, sys, time
from check import App, LAYOUT, OUT, engine, send, typed

A, C, V, X = 'c:30', 'c:46', 'c:47', 'c:45'
END = 'k:107'


def put(data, kind='text/plain;charset=utf-8'):
    """Another program copies. wl-copy stays behind to serve it."""
    subprocess.run(['wl-copy', '--type', kind], input=data if isinstance(data, bytes) else data.encode(), check=True,
                   timeout=10, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    # wl-copy can return before the compositor has switched over.
    raw = data if isinstance(data, bytes) else data.encode()
    for _ in range(40):
        if subprocess.run(['wl-paste', '--no-newline', '--type', kind], capture_output=True, timeout=10).stdout == raw:
            return
        time.sleep(.05)
    raise AssertionError('wl-copy did not take the clipboard')


def held():
    got = subprocess.run(['wl-paste', '--no-newline'], capture_output=True, timeout=10)
    return got.stdout.decode() if got.returncode == 0 else None


def expect(want):
    got = held()
    assert got == want, (want and want[:80], got and got[:80], got and len(got))


class Form(App):
    def step(self, *words, **more):
        # Each run brings a new pointer. The app needs a moment to pick it up.
        return super().step('w:250', *words, **more)

    def __init__(self, theme, density):
        super().__init__(theme, density)
        self.open()

    def cpu(self):
        fields = open(f'/proc/{self.proc.pid}/stat').read().rsplit(')', 1)[1].split()
        return (int(fields[11]) + int(fields[12])) * 10


def run(theme, density):
    a = Form(theme, density)
    name = a.name
    title, notes = f'p:300,{a.track}', f'p:300,{a.notes}'

    # From another program. Track name has one line and Session notes keep theirs.
    text = 'Mix 2\r\nÉté 日本 🎚️'
    put(text)
    a.step(title, A, V, A)
    put('other')
    a.step(C)
    expect('Mix 2 Été 日本 🎚️')
    put(text)
    a.step(notes, A, V, shot='pasted')
    a.step(A, X)
    lines = text.replace('\r\n', '\n')
    expect(lines)
    a.step(V, V, A, C)
    expect(lines * 2)

    # To a second window on top, then back out of it.
    b = Form(theme, density)
    b.step(notes, A, V, END, *typed('2'), shot='second-window')
    b.step(A, C)
    expect(lines * 2 + '2')
    b.close()
    time.sleep(.2)

    # The second window took its text along. The first keeps its own.
    a.step(notes, A, V, shot='no-text')
    a.step(C)
    expect(lines * 2)
    put(b'\x89PNG\r\n\x1a\n', 'image/png')
    a.step(V)
    a.step(C)
    expect(lines * 2)

    # A copy above Blood's 4 MiB limit is refused and Cut keeps the text.
    put('a line of ordinary notes text\n' * 75000)
    a.step(A, V, V, 'w:600')
    put('kept')
    a.step(A, X, 'w:300', shot='refused')
    expect('kept')

    a.close()

    # Hidden passwords take text and never give it back.
    a = Form(theme, density)
    a.step('p:%d,%d' % a.password)
    put('river 42')
    a.step(V, shot='password')
    put('kept')
    a.step(A, C, X)
    expect('kept')
    a.close()
    print('ok', name, flush=True)


def cost(theme):
    a = Form(theme, 'regular')
    put('kept')
    a.step(f'p:300,{a.notes}', A, V, 'w:300')
    commits = lambda: open(a.log, errors='replace').read().count('.commit()')
    f, t = commits(), a.cpu()
    time.sleep(3)
    print(f'cost {theme} idle_frames={commits() - f} idle_cpu_ms={a.cpu() - t}', flush=True)
    assert commits() == f
    for size in (6, 60, 1000, 4000):
        put('a line of ordinary notes text\n' * (size * 1000 // 30))
        t = a.cpu()
        send(A, V, 'w:3000' if size > 100 else 'w:400')
        spent = a.cpu() - t
        t = a.cpu()
        send(*typed('1234567890'), 'w:3000' if size > 100 else 'w:300')
        keys = a.cpu() - t
        send(A, C, 'w:1500' if size > 100 else 'w:300')
        print(f'cost {theme} paste_kb={size} cpu_ms={spent} next_ten_keys_cpu_ms={keys} held={len(held() or "")}', flush=True)
    a.close()


def sizes():
    """Show the end of ever longer pastes."""
    for size in (3, 16, 250, 2000):
        a = Form('dark', 'regular')
        put('a line of ordinary notes text\n' * (size * 1000 // 30))
        a.step(f'p:300,{a.notes}', A, V, 'w:900', shot=f'size-{size}')
        a.close()


def malformed():
    a = Form('dark', 'regular')
    put(b'a\xff\xc3(\xe2\x82 b\x1b\x00c')
    a.step(f'p:300,{a.notes}', A, V)
    a.step(A, X)
    print('malformed', ascii(held()), flush=True)
    a.close()


engine('xkb:us::eng')
if LAYOUT == 'sizes':
    sizes()
elif LAYOUT == 'cost':
    cost(sys.argv[3])
    if sys.argv[3] == 'dark':
        malformed()
else:
    for density in ('regular', 'compact'):
        run(sys.argv[3], density)
