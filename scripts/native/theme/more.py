"""Private gallery, XTest and AT-SPI checks of the pages behind More."""
import time
from gi.repository import Atspi
from contracts import node, observe, target
from toggle import Speech


class Page:
    def __init__(self, h, root):
        self.h, self.root = h, root

    def at(self, name, kind=Atspi.Role.PUSH_BUTTON):
        return node(self.h, self.root, name, kind)

    def click(self, name, kind=Atspi.Role.PUSH_BUTTON):
        self.h.control(*target(self.h, self.root, name, kind))

    def has(self, name, flag, kind=Atspi.Role.PUSH_BUTTON):
        return self.at(name, kind).get_state_set().contains(flag)

    def absent(self, name):
        self.h.until(lambda: name not in [n.get_name() for n in self.h.tree(self.root)], f'no {name}')

    def focused(self, name, kind=Atspi.Role.PUSH_BUTTON):
        self.h.until(lambda: self.has(name, Atspi.StateType.FOCUSED, kind), f'focus {name}')

    def value(self, name, number):
        item = self.at(name, Atspi.Role.SLIDER)
        self.h.until(lambda: Atspi.Value.get_current_value(item) == number, f'{name} {number}')


def accordion(p, capture):
    opened, enabled = Atspi.StateType.EXPANDED, Atspi.StateType.ENABLED
    box, toggle = Atspi.Role.CHECK_BOX, Atspi.Role.TOGGLE_BUTTON
    assert p.has('Input', opened) and not p.has('Network', opened)
    p.at('Monitor input', box)
    capture('open')
    p.click('Lock output', toggle)
    assert not p.has('Output', enabled)
    p.click('Network')
    p.absent('Monitor input')
    assert p.has('Network', opened) and not p.has('Input', opened)
    p.h.control('Up')
    p.focused('Input')
    capture('locked')
    p.h.control('space')
    p.at('Monitor input', box)
    p.click('Session details')
    assert p.has('Session details', opened)
    capture('details')


def interval(p, capture):
    kind = Atspi.Role.SLIDER
    p.value('Loop start', 25)
    p.value('Loop end', 75)
    capture('ready')
    assert Atspi.Component.grab_focus(p.at('Loop start', kind))
    p.focused('Loop start', kind)
    p.h.control('End')
    p.value('Loop start', 70)
    p.value('Loop end', 75)
    p.h.control('Tab')
    p.focused('Loop end', kind)
    p.h.control('Up')
    p.value('Loop end', 76)
    capture('moved')


def say_accordion(p, say):
    p.focused('Input')
    assert 'expanded' in say('focus')
    assert 'collapsed' in say('close', 'space')
    words = say('next', 'Down')
    assert 'output' in words and 'collapsed' in words


def say_interval(p, say):
    assert Atspi.Component.grab_focus(p.at('Loop start', Atspi.Role.SLIDER))
    words = say('lower')
    assert 'loop start' in words and '25 s' in words
    assert '26 s' in say('step', 'Up')
    words = say('upper', 'Tab')
    assert 'loop end' in words and '75 s' in words


def colors(p, capture):
    kind = Atspi.Role.SLIDER
    p.at('Saturation and value')
    p.value('Alpha', 192)
    capture('ready')
    p.click('Color swatches')
    p.h.control('Home')
    p.h.control('Right')
    assert Atspi.Component.grab_focus(p.at('Alpha', kind))
    p.focused('Alpha', kind)
    p.h.control('End')
    p.value('Alpha', 255)
    p.h.until(lambda: any(n.get_name().startswith('#A99CF4   Contrast') for n in p.h.tree(p.root)), 'contrast')
    capture('changed')


def rating(p, capture):
    kind, toggle = Atspi.Role.SLIDER, Atspi.Role.TOGGLE_BUTTON
    p.value('Sound quality', 3)
    capture('three')
    assert Atspi.Component.grab_focus(p.at('Sound quality', kind))
    p.h.control('End')
    p.value('Sound quality', 5)
    p.h.control('Down')
    p.value('Sound quality', 4)
    capture('focus')
    p.h.control('Delete')
    p.value('Sound quality', 0)
    p.click('Read only', toggle)
    capture('read-only')


def pages(p, capture):
    chosen = Atspi.StateType.SELECTED
    assert p.has('Page 1', chosen) and not p.has('Previous page', Atspi.StateType.ENABLED)
    capture('first')
    p.click('Page 5')
    p.click('Next page')
    p.h.until(lambda: p.has('Page 6', chosen), 'page 6')
    capture('middle')
    p.click('Page 42')
    assert not p.has('Next page', Atspi.StateType.ENABLED)
    capture('last')


def path(p, capture):
    link = Atspi.Role.LINK
    capture('collapsed')
    p.click('Show ancestors')
    p.at('December', link)
    capture('open')
    p.click('Recordings', link)
    p.absent('December')
    p.at('Library', link)
    capture('visited')


def steps(p, capture):
    toggle = Atspi.Role.TOGGLE_BUTTON
    assert p.has('Input', Atspi.StateType.SELECTED) and not p.has('Finish', Atspi.StateType.ENABLED)
    capture('across')
    p.click('Test')
    assert p.has('Test', Atspi.StateType.SELECTED)
    if p.has('Vertical', Atspi.StateType.ENABLED, toggle):
        p.click('Vertical', toggle)
    capture('down')


def scroll(p, capture):
    names = [n for n in p.h.tree(p.root) if n.get_name() == 'Audio routes' and n.get_role() == Atspi.Role.SLIDER]
    assert len(names) == 2, len(names)
    down, across = names
    value = Atspi.Value.get_current_value
    capture('start')
    p.click('Audio routes')
    for key, bar, want in (('End', down, 1), ('Right', across, 1), ('Home', down, 0)):
        before = value(bar)
        p.h.control(key)
        p.h.until(lambda: (value(bar) > before) if want else value(bar) == 0, key)
        if key == 'Right':
            capture('moved')


def say_colors(p, say):
    p.at('Color swatches')
    assert Atspi.Component.grab_focus(p.at('Color swatches'))
    words = say('swatches')
    assert 'color swatches' in words and '1 of 8' in words
    assert '2 of 8' in say('next', 'Right')
    assert Atspi.Component.grab_focus(p.at('Saturation and value'))
    assert 'saturation' in say('plane')


def say_rating(p, say):
    assert Atspi.Component.grab_focus(p.at('Sound quality', Atspi.Role.SLIDER))
    words = say('rating')
    assert 'sound quality' in words and '3 of 5' in words
    assert '4 of 5' in say('up', 'Up')
    assert 'unrated' in say('clear', 'Delete')


def say_pages(p, say):
    assert Atspi.Component.grab_focus(p.at('Page 1'))
    words = say('page')
    assert 'page 1' in words and 'current page' in words
    assert 'page 2' in say('tab', 'Tab')


def say_path(p, say):
    assert Atspi.Component.grab_focus(p.at('Library', Atspi.Role.LINK))
    words = say('ancestor')
    assert 'library' in words and 'link' in words
    assert 'show ancestors' in say('more', 'Tab')


def say_scroll(p, say):
    assert Atspi.Component.grab_focus(p.at('Audio routes'))
    assert 'audio routes' in say('area')


def say_steps(p, say):
    assert Atspi.Component.grab_focus(p.at('Room'))
    words = say('step')
    assert 'room' in words and 'complete' in words
    words = say('current', 'Tab')
    assert 'input' in words and 'current' in words


PAGES = {'Accordion': (accordion, say_accordion), 'Range Slider': (interval, say_interval),
         'Color Picker': (colors, say_colors), 'Rating': (rating, say_rating),
         'Pagination': (pages, say_pages), 'Breadcrumb': (path, say_path), 'Stepper': (steps, say_steps),
         'Scroll Area': (scroll, say_scroll)}


def verify(h, mode):
    Atspi.init()
    try:
        theme = 'dark' if mode == 'speech' else mode
        h.path.parent.mkdir(parents=True, exist_ok=True)
        code = {'dark': 1000, 'light': 1101, 'contrast': 1200}[theme]
        h.path.write_text(f"{code}\n")
        with h.launch(h.reader) as (proc, stats, _):
            p = Page(h, h.until(h.app, 'registration'))
            p.click('Slider & Toggle')
            p.click('More')
            if mode == 'speech':
                speak(h, p)
            else:
                windows(h, p, theme, proc, stats)
    finally:
        Atspi.exit()


def speak(h, p):
    voice = Speech()
    try:
        def say(what, *keys):
            for key in keys:
                h.control(key)
            h.drain(1.2)
            words = ' '.join(voice.read()).lower()
            print(what, words, flush=True)
            return words
        for name, (_, check) in PAGES.items():
            p.click(name)
            if name == 'Accordion':
                assert Atspi.Component.grab_focus(p.at('Input'))
            check(p, say)
            p.click('Back')
            h.drain(.8)
            voice.read()
    finally:
        voice.log.close()


def windows(h, p, theme, proc, stats):
    toggle = Atspi.Role.TOGGLE_BUTTON
    for narrow in (False, True):
        if narrow:
            h.control('narrow')
            h.drain(.35)
        box = (0, 0, 480, 470) if narrow else (0, 0, 820, 486)
        for compact in (False, True):
            if p.has('Compact density', Atspi.StateType.PRESSED, toggle) != compact:
                p.click('Compact density', toggle)
            tag = '-'.join((theme, 'narrow' if narrow else 'wide', 'compact' if compact else 'regular'))
            for name, (check, _) in PAGES.items():
                slug = name.lower().replace(' ', '-')
                out = h.out.parent/slug
                out.mkdir(parents=True, exist_ok=True)
                p.click(name)
                p.absent('More')
                check(p, lambda stage: h.grab(box).save(out/f'{tag}-{stage}.png'))
                if not narrow and not compact:
                    idle = observe(h, proc, stats, lambda: time.sleep(3))
                    print(theme, slug, 'idle', idle, flush=True)
                    assert not (idle.presents or idle.failures or idle.present_ns), idle
                p.click('Back')
                p.focused(name)
            # Leave and return so each combination starts from fresh examples.
            p.click('Back')
            p.focused('More')
            p.click('More')
            print(tag, 'passed', flush=True)
