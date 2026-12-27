use super::*;
use plasma_ui::{
    focus::FocusTarget,
    keyboard::{KeyGroup, RovingFocus},
};

pub(super) struct Demo {
    focus: RovingFocus<usize>,
    handles: [FocusHandle; 4],
    selected: usize,
}

impl Demo {
    pub(super) fn new(_: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            focus: RovingFocus::default(),
            handles: std::array::from_fn(|_| cx.focus_handle()),
            selected: 0,
        }
    }
}

impl Gallery {
    pub(super) fn keyboard(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let names = ["Keyboard", "Unavailable", "Mouse", "Gamepad"];
        let order = [0, 1, 2, 3].map(|id| FocusTarget {
            id,
            disabled: id == 1,
        });
        let stop = self.keyboard.focus.stop(&order);
        let mut row = ui.row().flex_wrap();
        for (i, name) in names.into_iter().enumerate() {
            row = row.child(
                ui.toggle(
                    ("nav", i),
                    name,
                    self.keyboard.selected == i,
                    !order[i].disabled,
                )
                .track_focus(&self.keyboard.handles[i])
                .tab_stop(stop == Some(i))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let state = &mut this.keyboard;
                    if let Some(next) =
                        state
                            .focus
                            .navigate(KeyGroup::default(), &order, i, &event.keystroke.key)
                    {
                        state.handles[next.target].focus(window, cx);
                        if next.activate {
                            state.selected = next.target
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    let state = &mut this.keyboard;
                    if state.focus.activate(&order, i).is_some() {
                        state.handles[i].focus(window, cx);
                        state.selected = i;
                        cx.notify();
                    }
                })),
            );
        }
        ui.column()
            .child(row)
            .child(ui.label(format!("Selected: {}", names[self.keyboard.selected])))
    }
}
