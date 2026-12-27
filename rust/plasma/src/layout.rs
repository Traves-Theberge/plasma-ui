//! Responsive container math from plasma/layout.blood and a GPUI helper.
//!
//! A `Container` resolves a parent's offer in logical points, excluding its
//! padding. `Adaptive` selects one row or column from the unrounded inner
//! width, and `Container::adaptive` opens the corresponding GPUI flex group.

use gpui::{Axis, Div, ElementId, Stateful, div, prelude::*, px};

/// Edge insets in logical points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Insets {
    pub const ZERO: Self = Self {
        left: 0.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
    };

    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }

    pub const fn xy(x: f32, y: f32) -> Self {
        Self {
            left: x,
            right: x,
            top: y,
            bottom: y,
        }
    }
}

fn length_or_zero(n: f32) -> f32 {
    if n > 0.0 && n.is_finite() { n } else { 0.0 }
}

/// A parent's offer in logical points. Width excludes the resolved padding.
/// Use the same offer for layout decisions and for the box that consumes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Container {
    inner: f32,
    pad: Insets,
}

impl Container {
    /// Resolve the left inset first, then the right against the remaining
    /// space. A malformed or exhausted offer leaves no horizontal room.
    pub fn new(offered: f32, padding: Insets) -> Self {
        let width = length_or_zero(offered);
        let left = width.min(length_or_zero(padding.left));
        let right = (width - left).min(length_or_zero(padding.right));
        Self {
            inner: width - left - right,
            pad: Insets {
                left,
                right,
                top: length_or_zero(padding.top),
                bottom: length_or_zero(padding.bottom),
            },
        }
    }

    pub fn width(self) -> f32 {
        self.inner
    }

    pub fn padding(self) -> Insets {
        self.pad
    }

    /// Compare logical space before pixel alignment. Invalid thresholds stack.
    pub fn fits(self, minimum: f32) -> bool {
        minimum > 0.0 && self.inner >= minimum
    }

    /// Align an interior edge relative to the physical pixel grid. Supply the
    /// content origin in logical points. Adjacent spans share a single edge.
    /// The parent's outer edges remain exact, including fractional remainders.
    pub fn edge(self, offset: f32, scale: f32, origin: f32) -> f32 {
        let x = length_or_zero(offset).min(self.inner);
        if x == 0.0 || x == self.inner || length_or_zero(scale) == 0.0 || !origin.is_finite() {
            return x;
        }
        let pixel = ((origin as f64 + x as f64) * scale as f64).round();
        let local = pixel / scale as f64 - origin as f64;
        if local <= 0.0 {
            0.0
        } else if local >= self.inner as f64 {
            self.inner
        } else {
            local as f32
        }
    }

    /// Fill the parent's offer and keep one key and one declaration order
    /// across axis changes. Children receive the chosen axis and own their
    /// own sizing. The body runs once and receives the styled flex group.
    pub fn adaptive(
        self,
        id: impl Into<ElementId>,
        spec: Adaptive,
        body: impl FnOnce(Axis, Div) -> Div,
    ) -> Stateful<Div> {
        let row = spec.row(self);
        let pad = self.padding();
        let group = div()
            .flex()
            .when(row, |group| group.flex_row())
            .when(!row, |group| group.flex_col())
            .items_start()
            .w_full()
            .gap(px(spec.gap(self)))
            .pl(px(pad.left))
            .pr(px(pad.right))
            .pt(px(pad.top))
            .pb(px(pad.bottom));
        body(spec.axis(self), group).id(id)
    }
}

/// Minimum inner width for a row, including gaps between children.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Adaptive {
    pub row_min: f32,
    pub row_gap: f32,
    pub column_gap: f32,
}

impl Adaptive {
    /// Whether the container has room for a horizontal row.
    pub fn row(self, space: Container) -> bool {
        space.fits(self.row_min)
    }

    /// The axis selected for this offer.
    pub fn axis(self, space: Container) -> Axis {
        if self.row(space) {
            Axis::Horizontal
        } else {
            Axis::Vertical
        }
    }

    /// The valid gap for the selected axis. Invalid gaps contribute zero.
    pub fn gap(self, space: Container) -> f32 {
        length_or_zero(if self.row(space) {
            self.row_gap
        } else {
            self.column_gap
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_breakpoints_are_inclusive_and_use_space_after_padding_only_once() {
        for w in [315.75f32, 316.0, 316.25] {
            let c = Container::new(
                w,
                Insets {
                    left: 9.5,
                    right: 6.5,
                    top: 2.0,
                    bottom: 0.0,
                },
            );
            assert_eq!(c.width(), w - 16.0);
            assert_eq!(c.fits(300.0), w >= 316.0);
            assert_eq!(
                c.padding(),
                Insets {
                    left: 9.5,
                    right: 6.5,
                    top: 2.0,
                    bottom: 0.0,
                }
            );
            let child = Container::new(c.width(), Insets::ZERO);
            assert_eq!(child.width(), c.width());
            assert_eq!(child.fits(300.0), c.fits(300.0));
        }
        let tiny = Container::new(12.0, Insets::all(8.0));
        assert_eq!(tiny.width(), 0.0);
        assert_eq!(tiny.padding().left, 8.0);
        assert_eq!(tiny.padding().right, 4.0);
    }

    #[test]
    fn malformed_offers_and_thresholds_stack_and_invalid_insets_cannot_expand_the_box() {
        for bad in [0.0f32, -3.0, f32::NAN, f32::INFINITY] {
            let empty = Container::new(bad, Insets::all(12.0));
            assert_eq!(empty.width(), 0.0);
            assert!(!empty.fits(1.0));

            let c = Container::new(40.0, Insets::all(bad));
            assert_eq!(c.width(), 40.0);
            assert_eq!(c.padding(), Insets::ZERO);
            assert!(!c.fits(bad));
            assert_eq!(c.edge(10.25, bad, 0.0), 10.25);
            assert_eq!(c.edge(bad, 1.5, 0.0), 0.0);
        }
    }

    #[test]
    fn physical_edge_rounding_preserves_a_fractional_origin_and_shared_endpoints() {
        let c = Container::new(303.25, Insets::ZERO);
        for scale in [1.0f32, 1.25, 1.5, 1.75, 2.0] {
            for origin in [0.0f32, 3.25, -1.75] {
                let mut last = 0.0f32;
                let mut total = 0.0f32;
                for i in 0..8u64 {
                    let edge = c.edge(c.width() * i as f32 / 7.0, scale, origin);
                    assert!(edge >= last && edge <= c.width());
                    if i != 0 && i != 7 {
                        let pixel = (edge + origin) * scale;
                        assert!((pixel - pixel.round()).abs() < 0.0001);
                    }
                    total += edge - last;
                    last = edge;
                }
                assert_eq!(last, c.width());
                assert!((total - c.width()).abs() < 0.0001);
                assert_eq!(c.edge(-1.0, scale, 0.0), 0.0);
                assert_eq!(c.edge(400.0, scale, 0.0), c.width());
            }
        }
    }

    #[test]
    fn edge_disables_alignment_for_invalid_scale_or_origin() {
        let c = Container::new(80.0, Insets::ZERO);
        for scale in [0.0f32, -2.0, f32::NAN, f32::INFINITY] {
            assert_eq!(c.edge(10.25, scale, 0.0), 10.25);
        }
        for origin in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(c.edge(10.25, 1.5, origin), 10.25);
        }
        assert_eq!(c.edge(f32::NAN, 1.5, 0.0), 0.0);
        assert_eq!(c.edge(f32::INFINITY, 1.5, 0.0), 0.0);
    }

    #[test]
    fn adaptive_selects_axis_and_gap_from_the_unrounded_inner_width() {
        let space = Container::new(100.0, Insets::all(10.0));
        let spec = Adaptive {
            row_min: 80.0,
            row_gap: 8.0,
            column_gap: 4.0,
        };
        assert!(spec.row(space));
        assert_eq!(spec.axis(space), Axis::Horizontal);
        assert_eq!(spec.gap(space), 8.0);

        let below = Container::new(99.999, Insets::all(10.0));
        assert!(!spec.row(below));
        assert_eq!(spec.axis(below), Axis::Vertical);
        assert_eq!(spec.gap(below), 4.0);

        for bad in [0.0f32, -1.0, f32::NAN, f32::INFINITY] {
            let invalid_min = Adaptive {
                row_min: bad,
                row_gap: 8.0,
                column_gap: 4.0,
            };
            assert_eq!(invalid_min.axis(space), Axis::Vertical);
            let invalid_gaps = Adaptive {
                row_min: 80.0,
                row_gap: bad,
                column_gap: bad,
            };
            assert_eq!(invalid_gaps.gap(space), 0.0);
            assert_eq!(invalid_gaps.gap(below), 0.0);
        }
    }

    #[test]
    fn adaptive_helper_passes_the_selected_axis() {
        let space = Container::new(100.0, Insets::xy(8.0, 2.0));
        let spec = Adaptive {
            row_min: 80.0,
            row_gap: 8.0,
            column_gap: 4.0,
        };
        let mut seen = None;
        let _ = space.adaptive("pair", spec, |axis, group| {
            seen = Some(axis);
            group
        });
        assert_eq!(seen, Some(Axis::Horizontal));
        let narrow = Container::new(60.0, Insets::xy(8.0, 2.0));
        let mut seen = None;
        let _ = narrow.adaptive("pair", spec, |axis, group| {
            seen = Some(axis);
            group
        });
        assert_eq!(seen, Some(Axis::Vertical));
    }
}
