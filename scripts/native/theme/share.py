"""Private gallery, XTest and AT-SPI checks of the copy button."""
import subprocess
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech

link, log = 'Copy room link', 'Copy session log'
url = 'https://example.com/room/river-42'
copied, refused = 'Room link copied.', 'Could not copy the session log.'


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
    out = h.out.parent/'copy-button'
    out.mkdir(parents=True, exist_ok=True)
    role, state = Atspi.Role, Atspi.StateType
    button, toggle, label = role.PUSH_BUTTON, role.TOGGLE_BUTTON, role.LABEL

    def click(name, kind=button):
        h.control(*target(h, root, name, kind))

    def has(name, flag, kind=button):
        return node(h, root, name, kind).get_state_set().contains(flag)

    def message(text):
        node(h, root, text, label)

    def silent():
        names = [n.get_name() for n in h.tree(root) if n.get_role() == label]
        return copied not in names and refused not in names

    def extents(name):
        r = Atspi.Component.get_extents(node(h, root, name, button), Atspi.CoordType.WINDOW)
        return r.x, r.y, r.width, r.height

    click('Text field')
    click('Inputs')
    if speech:
        click('Sharing')
        h.drain(1)
        voice = Speech()
        try:
            def say(what, *keys):
                for key in keys:
                    h.control(key)
                h.drain(1.4)
                words = ' '.join(voice.read())
                print(what, words, flush=True)
                return words
            assert 'link copied' in say('first', 'space').lower()
            # Pressed again while the mark still shows.
            assert 'link copied' in say('again', 'space').lower()
            h.drain(1)
            assert 'copied' not in say('ended').lower()
            assert log.lower() in say('focus', 'Tab').lower()
            assert 'could not copy' in say('refused', 'space').lower()
            assert 'could not copy' in say('refused again', 'space').lower()
        finally:
            voice.log.close()
        return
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

            click('Sharing')
            assert has(link, state.FOCUSED) and silent()
            capture('ready')
            places = extents(link), extents(log)
            h.control('space')
            message(copied)
            h.control('held', url)
            assert has(link, state.FOCUSED)
            capture('copied')
            h.until(silent, 'mark ended')
            # Blood refuses more than 4 MiB. The link stays on the clipboard.
            click(log)
            message(refused)
            capture('refused')
            h.control('held', url)
            assert (extents(link), extents(log)) == places
            h.drain(2.3)
            message(refused)
            if not narrow and not compact:
                idle = observe(h, proc, stats, lambda: time.sleep(3))
                assert not (idle.presents or idle.failures or idle.present_ns), idle
                assert idle.process_ns * 100 < idle.elapsed_ns, idle
                h.control(*target(h, root, link, button))
                h.drain(.3)
                # The one deadline costs one frame.
                end = observe(h, proc, stats, lambda: time.sleep(2.5))
                print(theme, 'refusal idle', idle, 'mark ending', end, flush=True)
                assert 1 <= end.presents <= 2 and not end.failures, end
            click(link)
            message(copied)
            click('Close room', toggle)
            assert silent() and not has(link, state.ENABLED)
            capture('closed')
            click('Close room', toggle)
            click('Done')
            assert has('Sharing', state.FOCUSED)
            print(tag, 'passed', flush=True)
