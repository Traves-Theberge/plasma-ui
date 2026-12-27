//! Native counterpart to visual/recovery. Reset is outside the managed region.
use gpui::{prelude::*, *};
use plasma_ui::{
    Action, Plasma,
    focus::{FocusTarget, repair_focus},
};

#[derive(Clone, Copy, PartialEq)]
enum Row {
    Inbox,
    Projects,
    Archive,
    Later,
    Review,
}

impl Row {
    const INITIAL: [Self; 4] = [Self::Inbox, Self::Projects, Self::Archive, Self::Later];
    fn label(self) -> &'static str {
        match self {
            Self::Inbox => "Remove Inbox",
            Self::Projects => "Disable Projects",
            Self::Archive => "Replace Archive",
            Self::Later => "Remove Later",
            Self::Review => "Remove Review",
        }
    }
}

struct List {
    rows: Vec<Row>,
    disabled: bool,
}

impl List {
    fn initial() -> Self {
        Self {
            rows: Row::INITIAL.to_vec(),
            disabled: false,
        }
    }
    fn disabled(&self, row: Row) -> bool {
        self.disabled && row == Row::Projects
    }
    fn order<'a>(&self, handles: &'a [FocusHandle; 5]) -> Vec<FocusTarget<&'a FocusHandle>> {
        self.rows
            .iter()
            .map(|&row| FocusTarget {
                id: &handles[row as usize],
                disabled: self.disabled(row),
            })
            .collect()
    }
}

struct RecoveryView {
    list: List,
    handles: [FocusHandle; 5],
    face: SharedString,
}

impl RecoveryView {
    fn activate(&mut self, row: Row, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.list.order(&self.handles);
        match row {
            Row::Projects => self.list.disabled = true,
            Row::Archive => {
                if let Some(slot) = self.list.rows.iter_mut().find(|r| **r == row) {
                    *slot = Row::Review;
                }
            }
            _ => self.list.rows.retain(|r| *r != row),
        }
        repair_focus(&before, &self.list.order(&self.handles), window, cx);
        cx.notify();
    }
}

impl Render for RecoveryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Plasma::default();
        let p = ui.palette();
        ui.column()
            .size_full()
            .bg(rgb(p.background))
            .font_family(self.face.clone())
            .p(px(24.))
            .gap(px(10.))
            .child(
                ui.label("Focus recovery")
                    .h(px(24.))
                    .line_height(px(24.))
                    .text_size(px(ui.scale.display))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                ui.label("Tab between actions. Press Enter or Space to apply.")
                    .h(px(20.))
                    .line_height(px(20.))
                    .text_color(rgb(p.muted)),
            )
            .child(
                ui.button("reset", "Reset", Action::Secondary, true)
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.list = List::initial();
                        cx.notify();
                    })),
            )
            .child(ui.separator())
            .children(self.list.rows.iter().map(|&row| {
                ui.button(
                    row.label(),
                    row.label(),
                    Action::Secondary,
                    !self.list.disabled(row),
                )
                .track_focus(&self.handles[row as usize])
                .w_full()
                .on_click(cx.listener(move |this, _, window, cx| this.activate(row, window, cx)))
            }))
    }
}

fn main() {
    gpui::application()
        .with_assets(gpui::assets::Assets)
        .run(|cx| {
            gpui::init(cx);
            Plasma::default().install(cx);
            let bounds = Bounds::centered(None, size(px(472.), px(334.)), cx);
            gpui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                move |_, cx| {
                    cx.new(|cx| RecoveryView {
                        list: List::initial(),
                        handles: std::array::from_fn(|_| cx.focus_handle()),
                        face: std::env::var("PLASMA_TEST_FACE")
                            .unwrap_or_else(|_| "Noto Sans".into())
                            .into(),
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}
