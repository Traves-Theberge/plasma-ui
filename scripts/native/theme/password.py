"""Private gallery, XTest and AT-SPI checks of the password field."""
import subprocess
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech

label, show = 'Account password', 'Show password'
dot = '\u2022'


def verify(h, mode):
    Atspi.init()
    try:
        theme = 'dark' if mode == 'speech' else mode
        code = {'dark': 1000, 'light': 1101, 'contrast': 1200}[theme]
        h.path.parent.mkdir(parents=True, exist_ok=True)
        h.path.write_text(f"{code}\n")
        with h.launch(h.reader) as (proc, stats, startup):
            root = h.until(h.app, 'registration')
            exercise(h, root, theme, mode == 'speech', proc, stats)
    finally:
        Atspi.exit()


def exercise(h, root, theme, speech, proc, stats):
    out = h.out.parent/'password'
    out.mkdir(parents=True, exist_ok=True)
    role, state = Atspi.Role, Atspi.StateType
    button, toggle, entry, secret = role.PUSH_BUTTON, role.TOGGLE_BUTTON, role.ENTRY, role.PASSWORD_TEXT

    def click(name, kind=button):
        h.control(*target(h, root, name, kind))

    def has(name, flag, kind=button):
        return node(h, root, name, kind).get_state_set().contains(flag)

    def keys(*names):
        for key in names:
            h.control(key)

    def shows(text, kind=secret):
        item = node(h, root, label, kind)
        actual = Atspi.Text.get_text(item, 0, -1)
        assert actual == text, (actual, text)

    def caret(at, kind):
        actual = Atspi.Text.get_caret_offset(node(h, root, label, kind))
        assert actual == at, (actual, at)

    def message(text):
        node(h, root, text, role.LABEL)

    click('Text field')
    click('Inputs')
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
        for compact in (False, True):
            if has('Compact density', state.PRESSED, toggle) != compact:
                click('Compact density', toggle)
            tag = '-'.join((theme, 'narrow' if narrow else 'wide', 'compact' if compact else 'regular'))

            def capture(stage):
                h.grab(box).save(out/f'{tag}-{stage}.png')

            click('Password')
            shows('')
            if speech:
                h.drain(.8)
                voice = Speech()
                try:
                    keys('q', 'x', '7')
                    h.drain(1)
                    keys('Tab')
                    h.drain(.8)
                    hidden = voice.read()
                    print('hidden', hidden, flush=True)
                    keys('space')
                    h.drain(.8)
                    shown = voice.read()
                    print('shown', shown, flush=True)
                    keys('space')
                    h.drain(.8)
                    again = voice.read()
                    print('hidden again', again, flush=True)
                    keys('Shift+Tab')
                    h.drain(1)
                    back = voice.read()
                    print('back', back, flush=True)
                    keys('Return')
                    h.drain(1.2)
                    wrong = voice.read()
                    print('wrong', wrong, flush=True)
                    assert show in ' '.join(hidden) and 'pressed' in ' '.join(shown), (hidden, shown)
                    assert 'not pressed' in ' '.join(again), again
                    assert 'password' in ' '.join(back), back
                    assert "didn't match" in ' '.join(wrong), wrong
                    for spoken in (hidden, again, back, wrong):
                        words = ' '.join(spoken).replace('.', ' ').lower().split()
                        assert not {'q', 'x', '7', 'qx7'} & set(words), spoken
                finally:
                    voice.log.close()
                return
            assert has(label, state.REQUIRED, secret) and has(label, state.FOCUSED, secret)
            capture('empty')
            keys('r', 'i', 'v', 'r')
            shows(dot*4)
            capture('hidden')
            # Copy and Cut never claim the clipboard while hidden.
            h.control('unowned')
            keys('Ctrl+a', 'Ctrl+c')
            h.control('unowned')
            keys('Ctrl+x')
            h.control('unowned')
            shows(dot*4)
            keys('End', 'Left')
            caret(3, secret)
            click(show, toggle)
            assert has(show, state.PRESSED, toggle) and has(show, state.FOCUSED, toggle)
            shows('rivr', entry)
            keys('Shift+Tab')
            assert has(label, state.FOCUSED, entry)
            caret(3, entry)
            keys('e')
            shows('river', entry)
            capture('shown')
            keys('Tab', 'space')
            assert not has(show, state.PRESSED, toggle)
            shows(dot*5)
            keys('Shift+Tab', 'Ctrl+z')
            shows(dot*4)
            click(show, toggle)
            shows('rivr', entry)
            # Submitting hides the password and selects the attempt.
            click('Sign in')
            message("That password didn't match. Try again.")
            shows(dot*4)
            assert not has(show, state.PRESSED, toggle)
            assert has(label, state.INVALID_ENTRY, secret) and has(label, state.FOCUSED, secret)
            capture('mismatch')
            if not narrow and not compact:
                keys('Tab')
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                active = observe(h, proc, stats, lambda: keys(*(['space']*8)))
                print(theme, 'idle', idle, '8 toggles', active, flush=True)
                assert not (idle.presents or idle.failures or idle.present_ns), idle
                assert idle.process_ns * 100 < idle.elapsed_ns, idle
                assert 8 <= active.presents <= 16 and not active.failures, active
                keys('Shift+Tab', 'Ctrl+a')
            h.control('paste', 'river-42')
            shows(dot*8)
            assert not has(label, state.INVALID_ENTRY, secret)
            keys('Return')
            message('Signed in.')
            shows('')
            assert not has(label, state.ENABLED, secret) and not has(show, state.ENABLED, toggle)
            assert has('Start over', state.FOCUSED)
            capture('accepted')
            keys('space')
            assert has(label, state.FOCUSED, secret)
            keys('Return')
            message('Enter your password.')
            # A shown password can be copied, so the clipboard checks above work.
            if narrow and compact:
                keys('o', 'k')
                click(show, toggle)
                keys('Shift+Tab', 'Ctrl+a', 'Ctrl+c')
                try:
                    h.control('unowned')
                except subprocess.CalledProcessError as e:
                    assert e.returncode == 7
                else:
                    raise AssertionError('shown copy')
            click('Done')
            assert has('Password', state.FOCUSED)
            print(tag, 'passed', flush=True)
