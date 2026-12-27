//! GPUI owns scrolling and item recycling. Source indices drive selection and reveal.
use crate::Plasma;
use gpui::{
    App, Bounds, Div, ElementId, FocusHandle, Role, ScrollStrategy, SharedString, Stateful,
    UniformListScrollHandle, Window,
    base::{Scrollbar, ScrollbarHandle, ScrollbarMode},
    canvas, div, fill, linear_color_stop, linear_gradient, point,
    prelude::*,
    px, rgb, rgba, size, uniform_list,
};
use std::rc::Rc;

fn destination(key: &str, selected: usize, count: usize, page: usize) -> Option<usize> {
    let end = count.checked_sub(1)?;
    Some(
        match key {
            "home" => 0,
            "end" => end,
            "up" => selected.saturating_sub(1),
            "down" => selected.saturating_add(1),
            "pageup" => selected.saturating_sub(page),
            "pagedown" => selected.saturating_add(page),
            _ => return None,
        }
        .min(end),
    )
}
impl Plasma {
    pub fn scrollbar(
        self,
        id: impl Into<ElementId>,
        handle: &(impl ScrollbarHandle + Clone),
    ) -> Scrollbar {
        let p = self.palette();
        Scrollbar::vertical(handle)
            .id(id)
            .mode(ScrollbarMode::Always)
            .styles(move |s| {
                s.track(|t| t.width(px(10.)).bg(rgb(p.background).into()))
                    .thumb(|t| t.width(px(6.)).bg(rgb(p.muted)))
                    .thumb_hover(|t| t.bg(rgb(p.accent)))
            })
    }
    /// Paint just inside the viewport using this frame's scroll position.
    pub fn scroll_fade(self, handle: &gpui::ScrollHandle) -> impl IntoElement {
        let h = handle.clone();
        let color = self.palette().surface;
        canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let pos = -h.offset().y;
                let max = h.max_offset().y;
                let height = px(5.).min(bounds.size.height / 2.);
                for (top, visible) in [(true, pos > px(0.)), (false, pos < max)] {
                    if !visible {
                        continue;
                    }
                    let y = if top {
                        bounds.origin.y
                    } else {
                        bounds.bottom() - height
                    };
                    let rect =
                        Bounds::new(point(bounds.origin.x, y), size(bounds.size.width, height));
                    w.paint_quad(fill(
                        rect,
                        linear_gradient(
                            if top { 180. } else { 0. },
                            linear_color_stop(rgb(color), 0.),
                            linear_color_stop(rgba(color << 8), 1.),
                        ),
                    ));
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
    /// Uniform rows, a single tab stop and manual selection by the host.
    pub fn virtual_list(
        self,
        id: &'static str,
        name: impl Into<SharedString>,
        count: usize,
        selected: usize,
        visible: usize,
        handle: &UniformListScrollHandle,
        focus: &FocusHandle,
        label: impl Fn(usize) -> SharedString + 'static,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        self.virtual_rows(
            id,
            name,
            count,
            selected,
            visible,
            handle,
            focus,
            move |i, active| {
                let text = label(i);
                let child = self
                    .label(text.clone())
                    .when(active, |d| d.text_color(rgb(self.palette().accent)));
                (i, text, child)
            },
            pick,
        )
    }

    /// Supply a stable row key, an accessible name and the content for each
    /// requested index. Keep keys unique within this list across reordering.
    /// Use the retained handle's scroll_to_item for external selection changes.
    pub fn virtual_rows<E: IntoElement>(
        self,
        id: &'static str,
        name: impl Into<SharedString>,
        count: usize,
        selected: usize,
        visible: usize,
        handle: &UniformListScrollHandle,
        focus: &FocusHandle,
        render: impl Fn(usize, bool) -> (usize, SharedString, E) + 'static,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let page = visible.max(1);
        let p = self.palette();
        let row = self.metrics().control;
        let pick = Rc::new(pick);
        let click = pick.clone();
        let keyboard = handle.clone();
        let target = focus.clone();
        let list = uniform_list((id, 0usize), count, move |range, _, _| {
            range
                .map(|i| {
                    let select = click.clone();
                    let focus = target.clone();
                    let (key, text, child) = render(i, i == selected);
                    div()
                        .id(("plasma-row", key))
                        .role(Role::ListBoxOption)
                        .aria_selected(i == selected)
                        .aria_position_in_set(i + 1)
                        .aria_size_of_set(count)
                        .aria_label(text)
                        .h(px(row))
                        .w_full()
                        .flex()
                        .items_center()
                        .px(px(self.space.row))
                        .bg(rgb(if selected == i { p.control } else { p.surface }))
                        .hover(move |s| s.bg(rgb(p.hover)))
                        .child(child)
                        .on_click(move |_, w, cx| {
                            focus.focus(w, cx);
                            select(&i, w, cx)
                        })
                })
                .collect()
        })
        .track_scroll(handle)
        .size_full();
        let base = handle.0.borrow().base_handle.clone();
        div()
            .id(id)
            .relative()
            .role(Role::ListBox)
            .aria_label(name)
            .track_focus(focus)
            .tab_stop(count > 0)
            .border_1()
            .border_color(rgb(p.border))
            .focus_visible(move |s| s.border_color(rgb(p.focus)))
            .rounded(px(self.corners.panel))
            .h(px(page as f32 * row + 2.))
            .pr(px(10.))
            .overflow_hidden()
            .on_key_down(move |e, w, cx| {
                if e.keystroke.modifiers.modified() {
                    return;
                }
                if let Some(i) = destination(&e.keystroke.key, selected, count, page) {
                    keyboard.scroll_to_item(i, ScrollStrategy::Nearest);
                    pick(&i, w, cx);
                    w.prevent_default();
                    cx.stop_propagation()
                }
            })
            .child(list)
            .child(self.scroll_fade(&base))
            .child(self.scrollbar((id, usize::MAX), handle))
    }
}
#[test]
fn no_phantom_rows_and_bounded_paging() {
    assert_eq!(destination("end", 0, 0, 6), None);
    assert_eq!(destination("end", 0, 10000, 6), Some(9999));
    assert_eq!(destination("pagedown", 9997, 10000, 6), Some(9999));
    assert_eq!(destination("pageup", 2, 10000, 6), Some(0));
}
