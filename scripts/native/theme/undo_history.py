"""Private gallery, XTest and AT-SPI checks of the undo and redo history."""
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech

codes = {'dark': 1000, 'light': 1101, 'contrast': 1200}


def verify(h, mode):
    Atspi.init()
    try:
        for theme in codes if mode == 'cost' else [mode if mode in codes else 'dark']:
            h.path.parent.mkdir(parents=True, exist_ok=True)
            h.path.write_text(f"{codes[theme]}\n")
            with h.launch(h.reader) as (proc, stats, startup):
                root = h.until(h.app, 'registration')
                page = Page(h, root)
                page.click('Text field')
                page.click('Inputs')
                if mode == 'cost':
                    cost(page, theme, proc, stats)
                elif mode == 'speech':
                    speech(page)
                else:
                    exercise(page, theme)
    finally:
        Atspi.exit()


class Page:
    role, state = Atspi.Role, Atspi.StateType

    def __init__(self, h, root):
        self.h, self.root = h, root

    def click(self, name, kind=Atspi.Role.PUSH_BUTTON):
        self.h.control(*target(self.h, self.root, name, kind))

    def has(self, name, flag, kind=Atspi.Role.PUSH_BUTTON):
        return node(self.h, self.root, name, kind).get_state_set().contains(flag)

    def keys(self, *names):
        for key in names:
            self.h.control(key)

    def gain(self, name):
        item = node(self.h, self.root, f'{name} gain', self.role.SLIDER)
        return round(Atspi.Value.get_current_value(item))

    def muted(self, name):
        return self.has(f'Mute {name}', self.state.PRESSED, self.role.TOGGLE_BUTTON)

    def says(self, text):
        node(self.h, self.root, text, self.role.LABEL)

    def enabled(self):
        return self.has('Undo', self.state.ENABLED), self.has('Redo', self.state.ENABLED)


def cost(p, theme, proc, stats):
    p.click('Mixer')
    p.keys('Right', 'Right')
    p.h.drain(.4)
    idle = observe(p.h, proc, stats, lambda: time.sleep(3))
    active = observe(p.h, proc, stats, lambda: p.keys(*(['Ctrl+z', 'Ctrl+y']*4)))
    print(theme, 'idle', idle, '8 steps', active, flush=True)
    assert not (idle.presents or idle.failures or idle.present_ns), idle
    assert idle.process_ns * 100 < idle.elapsed_ns, idle
    assert 8 <= active.presents <= 24 and not active.failures, active


def speech(p):
    p.click('Mixer')
    p.h.drain(1)
    voice = Speech()

    def hear(*keys):
        p.keys(*keys)
        p.h.drain(1.2)
        spoken = voice.read()
        print(keys, spoken, flush=True)
        return ' '.join(spoken)

    try:
        # Orca reads the focused slider's new value in place of the notice.
        hear('Right')
        for key, value in (('Ctrl+z', '-12 dB'), ('Ctrl+y', '-11 dB')):
            assert value in hear(key)
        # A change elsewhere is announced.
        hear('Tab', 'space')
        hear('Shift+Tab')
        undid = hear('Ctrl+z')
        assert 'Undid Mute Voice. 1 left.' in undid, undid
        redid = hear('Ctrl+y')
        assert 'Redid Mute Voice. None left.' in redid, redid
        p.keys('Ctrl+z')
        # Back past Done to the pair. Each button also names its step.
        hear('Shift+Tab')
        button = hear('Shift+Tab')
        assert 'Redo' in button and 'Mute Voice' in button, button
        button = hear('Shift+Tab')
        assert 'Undo' in button and 'Voice gain' in button, button
        moved = hear('space')
        assert 'Redo' in moved and 'Undid Voice gain' in moved, moved
    finally:
        voice.log.close()


def exercise(p, theme):
    h, state = p.h, p.state
    out = h.out.parent/'history'
    out.mkdir(parents=True, exist_ok=True)
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
        for compact in (False, True):
            if p.has('Compact density', state.PRESSED, p.role.TOGGLE_BUTTON) != compact:
                p.click('Compact density', p.role.TOGGLE_BUTTON)
            tag = '-'.join((theme, 'narrow' if narrow else 'wide', 'compact' if compact else 'regular'))

            def capture(stage):
                h.grab(box).save(out/f'{tag}-{stage}.png')

            p.click('Mixer')
            assert p.has('Voice gain', state.FOCUSED, p.role.SLIDER) and p.enabled() == (False, False)
            capture('empty')
            # One pointer drag is one step.
            item = node(h, p.root, 'Voice gain', p.role.SLIDER)
            r = Atspi.Component.get_extents(item, Atspi.CoordType.WINDOW)
            y = r.y+r.height//2
            h.control(r.x+r.width*3//4, y, r.x+r.width//4, y)
            dragged = p.gain('Voice')
            assert dragged < -30 and p.enabled() == (True, False), dragged
            p.click('Mute Music', p.role.TOGGLE_BUTTON)
            assert not p.muted('Music')
            p.click('Reset mixer')
            assert p.gain('Voice') == -12 and p.muted('Music')
            capture('edited')
            # The shortcuts, including both redo chords.
            p.keys('Ctrl+z')
            p.says('Undid Reset mixer. 2 left.')
            assert p.gain('Voice') == dragged and not p.muted('Music') and p.enabled() == (True, True)
            capture('undone')
            p.keys('Ctrl+Shift+z')
            p.says('Redid Reset mixer. None left.')
            p.keys('Ctrl+z', 'Ctrl+y')
            assert p.gain('Voice') == -12 and p.enabled() == (True, False)
            # Focus follows the button that still works.
            p.click('Undo')
            assert p.has('Undo', state.FOCUSED)
            p.keys('space', 'Return')
            assert p.gain('Voice') == -12 and p.enabled() == (False, True)
            assert p.has('Redo', state.FOCUSED)
            p.says('Undid Voice gain. None left.')
            capture('start')
            p.keys('space')
            assert p.gain('Voice') == dragged and p.has('Redo', state.FOCUSED)
            # A new edit drops the rest.
            p.click('Mute Game', p.role.TOGGLE_BUTTON)
            assert p.enabled() == (True, False)
            # Typing is undone by the field alone.
            entry = node(h, p.root, 'Preset name', p.role.ENTRY)
            r = Atspi.Component.get_extents(entry, Atspi.CoordType.WINDOW)
            assert r.y+r.height <= box[3], (tag, r.y, r.height)
            h.control(r.x+r.width//2, r.y+r.height//2)
            p.keys('End', 'x')
            assert Atspi.Text.get_text(entry, 0, -1) == 'Eveningx'
            capture('typing')
            p.keys('Ctrl+z', 'Ctrl+z')
            assert Atspi.Text.get_text(entry, 0, -1) == 'Evening' and p.muted('Game')
            p.click('Done')
            assert p.has('Mixer', state.FOCUSED)
            print(tag, 'passed', flush=True)
