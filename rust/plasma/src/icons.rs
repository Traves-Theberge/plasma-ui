//! Geometry from examples/gallery/icons.blood, in its original 16-unit grid.
//! GPUI tints the alpha mask. No host asset bundle or external icon font required.
use gpui::{Svg, prelude::*, px, rgb, svg};

macro_rules! icons {
    ($($name:ident => $geometry:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($name),+ }

        impl Icon {
            pub const ALL: &'static [Self] = &[$(Self::$name),+];

            pub fn name(self) -> &'static str {
                match self { $(Self::$name => stringify!($name)),+ }
            }

            fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$name => concat!(
                        r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" stroke="black" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none">"#,
                        $geometry, "</svg>"
                    ).as_bytes()),+
                }
            }
        }
    }
}

icons! {
    Appearance => r#"<path d="M2 3H4M8 3H14M2 8H8M12 8H14M2 13H4M8 13H14"/><circle cx="6" cy="3" r="1.6"/><circle cx="10" cy="8" r="1.6"/><circle cx="6" cy="13" r="1.6"/>"#,
    Button => r#"<path d="M1.5 3.5h13v9h-13zM5.5 8h5"/>"#,
    Checkbox => r#"<path d="M2.5 2.5h11v11h-11zM4.5 8L7 10.5L12 5.5"/>"#,
    Segments => r#"<path d="M1.5 3.5h13v9h-13zM8 4v8"/>"#,
    Switch => r#"<path d="M5 4h6a4 4 0 0 1 0 8H5a4 4 0 0 1 0-8Z"/><circle cx="10.5" cy="8" r="1.5"/>"#,
    Text => r#"<path d="M3 3h10M8 3v10M6 13h4"/>"#,
    Status => r#"<circle cx="8" cy="8" r="6"/><path d="M4.5 8L7 10.5L12 5.5"/>"#,
    Device => r#"<path d="M1.5 3h13v10h-13zM4 6h1M7.5 6h1M11 6h1M5 10h6"/>"#,
    Notice => r#"<circle cx="8" cy="8" r="6"/><path d="M8 5v3.5M8 10v1"/>"#,
    Activity => r#"<path d="M3 13V8M6.4 13V2M9.8 13V8M13.2 13V5"/>"#,
    Monitor => r#"<path d="M1.5 2.5h13v9h-13zM5 14h6"/>"#,
    Focus => r#"<circle cx="8" cy="8" r="3"/><path d="M5 2H2v3M11 2h3v3M5 14H2v-3M11 14h3v-3"/>"#,
    Return => r#"<path d="M5.5 3.5L2 7l3.5 3.5M2 7h11v5H8.5"/>"#,
    Keyboard => r#"<path d="M1 3h14v10H1zM3 6h.7M6 6h.7M9 6h.7M12 6h.7M3 8h.7M6 8h.7M9 8h.7M12 8h.7M5 10.5h6"/>"#,
    Slider => r#"<path d="M3 2v12M8 2v12M13 2v12M1.5 10h3M6.5 5h3M11.5 10h3"/>"#,
    Plasma => r#"<path stroke-width="2.2" stroke-linecap="butt" d="M2 14L7 2M8 14L13 2"/>"#,
}

impl super::Plasma {
    /// Decorative. Name the parent control for assistive technology.
    pub fn icon(self, icon: Icon, color: u32) -> Svg {
        svg()
            .data(icon.bytes())
            .size(px(16.))
            .flex_none()
            .text_color(rgb(color))
    }
}

impl super::Plasma {
    /// Standalone meaning. Pass the localized meaning, not a file name.
    /// Keep using icon() next to visible text to avoid duplicate speech.
    pub fn named_icon(
        self,
        id: impl Into<gpui::ElementId>,
        icon: Icon,
        color: u32,
        label: impl Into<gpui::SharedString>,
    ) -> gpui::Stateful<gpui::Div> {
        use gpui::*;
        div()
            .id(id)
            .role(Role::Image)
            .aria_label(label)
            .size(px(16.))
            .flex_none()
            .child(self.icon(icon, color))
    }
}
