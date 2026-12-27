"""External AT-SPI reader. No inspection of in-process Blood state."""
import os
from pathlib import Path
import subprocess as sp
import time
import gi

gi.require_version('Atspi', '2.0')
from gi.repository import Atspi, GLib, Gio

if not __debug__:
    raise RuntimeError('The AT-SPI test requires Python assertions')
assert os.environ['PLASMA_PRIVATE_ATSPI'] == '1' and os.environ['PLASMA_PRIVATE_XVFB'] == '1'
assert not os.getenv('WAYLAND_DISPLAY')
session = Gio.bus_get_sync(Gio.BusType.SESSION)
address, = session.call_sync('org.a11y.Bus', '/org/a11y/bus', 'org.a11y.Bus', 'GetAddress',
                             None, GLib.VariantType.new('(s)'), Gio.DBusCallFlags.NONE, 5000, None).unpack()
assert address and address != os.environ['DBUS_SESSION_BUS_ADDRESS']
# Check wire data independently of libatspi's event decoding. The stock
# adapter only sends three arguments on the session bus.
bus = Gio.DBusConnection.new_for_address_sync(
    address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION,
    None, None)
payloads = set()


def signal(_connection, _sender, _path, _interface, member, args):
    if member in ('StateChanged', 'ChildrenChanged', 'Announcement'):
        payloads.add((member, args.get_type_string()))


bus.signal_subscribe(None, 'org.a11y.atspi.Event.Object', None, None, None, Gio.DBusSignalFlags.NONE, signal)
Atspi.init()
context = GLib.MainContext.default()
desktop = Atspi.get_desktop(0)
events = []
announcements = []


def observe(event, *_):
    events.append((event.type, event.detail1))
    if event.type == 'object:announcement':
        announcements.append((event.any_data, event.detail1))
        print('announcement', announcements[-1], flush=True)


listener = Atspi.EventListener.new(observe)
for kind in ['object:state-changed:focused', 'object:state-changed:checked', 'object:children-changed',
             'object:announcement']:
    assert listener.register(kind)


def drain(seconds):
    end = time.monotonic()+seconds
    while time.monotonic() < end:
        while context.iteration(False):
            pass
        time.sleep(.01)


def tree(obj, depth=0):
    assert depth < 30
    yield obj
    for i in range(obj.get_child_count()):
        child = obj.get_child_at_index(i)
        if child:
            yield from tree(child, depth+1)


def state(obj, flag):
    return obj.get_state_set().contains(flag)


def action_checks():
    # The XTest driver has not started. Only accessibility actions can change
    # pages, increment the counter or open and dismiss the modal.
    until = time.monotonic() + 12
    while True:
        drain(.25)
        apps = (desktop.get_child_at_index(i) for i in range(desktop.get_child_count()))
        root = next((x for x in apps if x and x.get_name() == 'Plasma UI'), None)
        if root and root.get_child_count():
            break
        assert time.monotonic() < until, 'Private gallery did not register'

    def buttons():
        drain(.3)
        return {node.get_name(): node for node in tree(root) if node.get_role() == Atspi.Role.PUSH_BUTTON}

    def press(node):
        assert node.get_n_actions() == 1 and node.get_localized_name(0) == 'click'
        assert node.do_action(0), node.get_name()

    def assert_items(count):
        drain(.4)
        labels = [node.get_name() for node in tree(root) if node.get_role() == Atspi.Role.LABEL]
        assert [s for s in labels if s.startswith('Items: ')] == [f'Items: {count}'], labels

    def reject_old(node):
        try:
            assert not node.do_action(0)
        except GLib.Error as error:
            # The bridge may already have unregistered the defunct object.
            assert state(node, Atspi.StateType.DEFUNCT), error

    press(buttons()['Button'])
    page = buttons()
    add = page['Add item']
    locked = page['Unavailable']
    assert not state(locked, Atspi.StateType.ENABLED)
    assert locked.get_n_actions() == 0
    # This ATK bridge can acknowledge even an invalid request. Both buttons
    # would increment the same counter if either press reached the application.
    print('Disabled and invalid request acknowledgements', locked.do_action(0), add.do_action(1))
    assert_items(0)
    press(add)
    assert_items(1)
    press(page['Confirmation'])
    review = buttons()
    assert 'Add item' not in review
    reject_old(add)
    press(review['Review test…'])
    modal = buttons()
    assert set(modal) == {'Cancel', 'Start test'}, sorted(modal)
    reject_old(review['Button'])
    assert set(buttons()) == {'Cancel', 'Start test'}
    press(modal['Cancel'])
    press(buttons()['Button'])
    assert_items(1)
    press(buttons()['Appearance'])
    print('AT-SPI only: exactly one item, disabled, invalid, stale and modal checks passed', flush=True)


def check(step):
    drain(.35)
    applications = [desktop.get_child_at_index(i) for i in range(desktop.get_child_count())]
    app = next((x for x in applications if x and x.get_name() == 'Plasma UI'), None)
    assert app, f'No Plasma UI application in {[x.get_name() for x in applications if x]}'
    assert app.get_role() == Atspi.Role.APPLICATION
    nodes = list(tree(app))
    assert any(x.get_role() == Atspi.Role.FRAME for x in nodes)
    print(step, 'count', len(nodes), 'events', len(events), flush=True)
    for node in nodes:
        if node.get_role() in (Atspi.Role.CHECK_BOX, Atspi.Role.ENTRY) or state(node, Atspi.StateType.FOCUSED):
            print(node.get_role_name(), node.get_name(), 'focused', state(node, Atspi.StateType.FOCUSED),
                  'checked', state(node, Atspi.StateType.CHECKED), 'enabled', state(node, Atspi.StateType.ENABLED), flush=True)
    if step in ('switches','focused','locked'):
        switches = {x.get_name(): x for x in nodes if x.get_role() == Atspi.Role.CHECK_BOX}
        assert 'Keyboard' in switches and 'Session active' in switches
        assert state(switches['Keyboard'], Atspi.StateType.CHECKED) == (step == 'switches')
        assert state(switches['Keyboard'], Atspi.StateType.ENABLED) == (step != 'locked')
        assert state(switches['Session active'], Atspi.StateType.CHECKED) == (step == 'locked')
        if step != 'switches':
            assert state(switches['Session active'], Atspi.StateType.FOCUSED)
    elif step in ('filtered','picked'):
        assert not any(x.get_name() == 'Session active' for x in nodes)
        focused = [x for x in nodes if state(x, Atspi.StateType.FOCUSED)]
        assert len(focused) == 1 and focused[0].get_role() == Atspi.Role.PUSH_BUTTON
        assert focused[0].get_name() == 'Clavier mécanique sans fil · Édition internationale avec pavé numérique  /  event147'
        assert any(x.get_role() == Atspi.Role.ENTRY and x.get_name() == 'Filter devices'
                   for x in nodes) == (step == 'filtered')
    elif step in ('mixed','all'):
        switches = {x.get_name(): x for x in nodes if x.get_role() == Atspi.Role.CHECK_BOX}
        parent = switches['Select all']
        assert state(parent, Atspi.StateType.FOCUSED)
        assert state(parent, Atspi.StateType.INDETERMINATE) == (step == 'mixed')
        assert state(parent, Atspi.StateType.CHECKED) == (step == 'all')
        assert not state(switches['Protected files'], Atspi.StateType.ENABLED)
    elif step in ('hint','error','repeat','corrected'):
        focused = [x for x in nodes if state(x, Atspi.StateType.FOCUSED)]
        assert len(focused) == 1 and focused[0].get_role() == Atspi.Role.ENTRY
        note = 'Error: Enter a source name.' if step in ('error','repeat') else 'Use the same name in OBS.'
        assert focused[0].get_name() == 'Source name, ' + note
        assert len(announcements) == (0 if step == 'hint' else 1), announcements
    elif step in ('status','changed'):
        assert not any(x.get_name().startswith('Source name, ') for x in nodes)
        assert len(announcements) == (2 if step == 'status' else 3), announcements


out = Path('build/native')
app = sp.Popen([out/'atspi'])
drive = None
try:
    action_checks()
    drive = sp.Popen([out/'drive','atspi'], stdin=sp.PIPE, stdout=sp.PIPE, text=True)
    for step in ('switches','focused','locked','filtered','picked','mixed','all',
                 'hint','error','repeat','corrected','status','changed'):
        assert drive.stdout.readline().strip() == step
        check(step)
        drive.stdin.write('\n')
        drive.stdin.flush()
    assert drive.wait(timeout=5) == app.wait(timeout=5) == 0
    drain(.3)
    print('event kinds', sorted({kind for kind, _ in events}))
    assert ('object:state-changed:focused',1) in events
    assert ('object:state-changed:checked',1) in events
    assert any(kind == 'object:children-changed:remove' for kind,_ in events)
    print('accessibility bus payloads', sorted(payloads))
    assert payloads == {(kind, '(siiva{sv})') for kind in ('StateChanged','ChildrenChanged','Announcement')}
    assert announcements == [('Enter a source name.', Atspi.Live.ASSERTIVE),
                              ('Connected', Atspi.Live.POLITE), ('Connecting', Atspi.Live.POLITE)]
    print('Independent AT-SPI checks passed')
finally:
    for proc in (drive, app):
        if proc is not None and proc.poll() is None:
            proc.kill()
            proc.wait()
