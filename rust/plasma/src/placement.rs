//! Pure popup placement math. Contains no GPUI dependencies.

/// An axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Preferred side of the anchor for a popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// Alignment of the popup along the side's perpendicular axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Align {
    Start,
    Center,
    End,
}

/// Result of placing a popup: clamped bounds and the side actually used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub bounds: Rect,
    pub side: Side,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Edge {
    #[default]
    Below,
    Above,
    Start,
    End,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Insets {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl Insets {
    pub fn all(n: f32) -> Self {
        Self {
            left: n,
            top: n,
            right: n,
            bottom: n,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct PlacementSpec {
    pub edge: Edge,
    pub align: Align,
    pub rtl: bool,
    pub gap: f32,
    pub inset: Insets,
    pub scale: f32,
}
impl Default for PlacementSpec {
    fn default() -> Self {
        Self {
            edge: Edge::Below,
            align: Align::Start,
            rtl: false,
            gap: 0.,
            inset: Insets::default(),
            scale: 1.,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub rect: Rect,
    pub edge: Edge,
    pub flipped: bool,
    pub shifted: bool,
    pub shrunk: bool,
}
const MAX: f32 = 1e30;
fn positive(v: f32) -> bool {
    v > 0. && v <= MAX
}
fn nonneg(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0., MAX) } else { 0. }
}
impl Rect {
    fn valid(self) -> bool {
        self.x.abs() <= MAX
            && self.y.abs() <= MAX
            && positive(self.width)
            && positive(self.height)
            && self.x + self.width > self.x
            && self.y + self.height > self.y
    }
}
impl Edge {
    pub fn from_side(side: Side, rtl: bool) -> Self {
        match side {
            Side::Top => Self::Above,
            Side::Bottom => Self::Below,
            Side::Left if rtl => Self::End,
            Side::Right if !rtl => Self::End,
            _ => Self::Start,
        }
    }
    pub fn side(self, rtl: bool) -> Side {
        match self {
            Self::Above => Side::Top,
            Self::Below => Side::Bottom,
            Self::End if !rtl => Side::Right,
            Self::Start if rtl => Side::Right,
            _ => Side::Left,
        }
    }
    fn opposite(self) -> Self {
        match self {
            Self::Above => Self::Below,
            Self::Below => Self::Above,
            Self::Start => Self::End,
            Self::End => Self::Start,
        }
    }
}
impl PlacementSpec {
    /// Use the latest committed origin. Missing and fully clipped anchors have no offer.
    pub fn at(self, anchor: Option<Rect>, view: Rect, size: (f32, f32)) -> Option<Placed> {
        self.place(anchor?, view, size)
    }
    pub fn place(self, a: Rect, v: Rect, (w, h): (f32, f32)) -> Option<Placed> {
        if !a.valid() || !v.valid() || !positive(w) || !positive(h) || !positive(self.scale) {
            return None;
        }
        let l = v.x + nonneg(self.inset.left);
        let r = v.x + v.width - nonneg(self.inset.right);
        let t = v.y + nonneg(self.inset.top);
        let b = v.y + v.height - nonneg(self.inset.bottom);
        if l >= r || t >= b || a.x >= r || a.y >= b || a.x + a.width <= l || a.y + a.height <= t {
            return None;
        }
        let vertical = matches!(self.edge, Edge::Above | Edge::Below);
        let forward = matches!(self.edge.side(self.rtl), Side::Bottom | Side::Right);
        let (origin, end, lo, hi, base, span, want, across, min, max) = if vertical {
            (a.y, a.y + a.height, l, r, a.x, a.width, h, w, t, b)
        } else {
            (a.x, a.x + a.width, t, b, a.y, a.height, w, h, l, r)
        };
        let gap = nonneg(self.gap);
        let (before, after) = (origin - min - gap, max - end - gap);
        let (preferred, other) = if forward {
            (after, before)
        } else {
            (before, after)
        };
        let flipped = preferred < want && other > preferred;
        let length = want.min(if flipped { other } else { preferred });
        if length <= 0. {
            return None;
        }
        let main = if forward != flipped {
            end + gap
        } else {
            origin - gap - length
        };
        let breadth = across.min(hi - lo);
        let spare = span - breadth;
        let cross = base
            + match self.align {
                Align::Center => spare * 0.5,
                align if (align == Align::Start) == (vertical && self.rtl) => spare,
                _ => 0.,
            };
        let shifted = cross < lo || cross > hi - breadth;
        let scale = f64::from(self.scale);
        let start = (((f64::from(cross) * scale).round() / scale) as f32)
            .min(hi - breadth)
            .max(lo);
        let rect = if vertical {
            Rect {
                x: start,
                y: main,
                width: breadth,
                height: length,
            }
        } else {
            Rect {
                x: main,
                y: start,
                width: length,
                height: breadth,
            }
        };
        Some(Placed {
            rect,
            edge: if flipped {
                self.edge.opposite()
            } else {
                self.edge
            },
            flipped,
            shifted,
            shrunk: rect.width < w || rect.height < h,
        })
    }
}
/// Physical-side compatibility API. A rejected offer has zero extent.
pub fn place(
    anchor: Rect,
    size: (f32, f32),
    viewport: Rect,
    side: Side,
    align: Align,
    rtl: bool,
    gap: f32,
    padding: f32,
) -> Placement {
    let edge = Edge::from_side(side, rtl);
    let spec = PlacementSpec {
        edge,
        rtl,
        align,
        gap,
        inset: Insets::all(padding),
        ..Default::default()
    };
    match spec.place(anchor, viewport, size) {
        Some(p) => Placement {
            bounds: p.rect,
            side: p.edge.side(rtl),
        },
        None => Placement {
            side,
            bounds: Rect {
                x: viewport.x + nonneg(padding).min(nonneg(viewport.width) * 0.5),
                y: viewport.y + nonneg(padding).min(nonneg(viewport.height) * 0.5),
                width: 0.,
                height: 0.,
            },
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 400.0,
        height: 300.0,
    };
    const ANCHOR: Rect = Rect {
        x: 180.0,
        y: 140.0,
        width: 40.0,
        height: 20.0,
    };

    fn assert_close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "expected {b}, got {a}");
    }

    #[test]
    fn places_bottom_with_gap_and_centers() {
        let p = place(
            ANCHOR,
            (100.0, 50.0),
            VIEW,
            Side::Bottom,
            Align::Center,
            false,
            8.0,
            6.0,
        );
        assert_eq!(p.side, Side::Bottom);
        assert_close(p.bounds.x, 150.0);
        assert_close(p.bounds.y, 168.0);
        assert_close(p.bounds.width, 100.0);
        assert_close(p.bounds.height, 50.0);
    }

    #[test]
    fn aligns_start_and_end_with_rtl_mirroring() {
        let start = place(
            ANCHOR,
            (30.0, 20.0),
            VIEW,
            Side::Bottom,
            Align::Start,
            false,
            4.0,
            0.0,
        );
        assert_close(start.bounds.x, 180.0);
        let end = place(
            ANCHOR,
            (30.0, 20.0),
            VIEW,
            Side::Bottom,
            Align::End,
            false,
            4.0,
            0.0,
        );
        assert_close(end.bounds.x, 190.0);
        let rtl_start = place(
            ANCHOR,
            (30.0, 20.0),
            VIEW,
            Side::Bottom,
            Align::Start,
            true,
            4.0,
            0.0,
        );
        assert_close(rtl_start.bounds.x, 190.0);
        let rtl_end = place(
            ANCHOR,
            (30.0, 20.0),
            VIEW,
            Side::Bottom,
            Align::End,
            true,
            4.0,
            0.0,
        );
        assert_close(rtl_end.bounds.x, 180.0);
    }

    #[test]
    fn places_top_and_left_right_with_vertical_alignment() {
        let top = place(
            ANCHOR,
            (40.0, 30.0),
            VIEW,
            Side::Top,
            Align::Start,
            false,
            5.0,
            0.0,
        );
        assert_eq!(top.side, Side::Top);
        assert_close(top.bounds.y, 105.0);
        let right = place(
            ANCHOR,
            (50.0, 30.0),
            VIEW,
            Side::Right,
            Align::Center,
            false,
            10.0,
            0.0,
        );
        assert_eq!(right.side, Side::Right);
        assert_close(right.bounds.x, 230.0);
        assert_close(right.bounds.y, 135.0);
        let left = place(
            ANCHOR,
            (50.0, 30.0),
            VIEW,
            Side::Left,
            Align::End,
            false,
            10.0,
            0.0,
        );
        assert_eq!(left.side, Side::Left);
        assert_close(left.bounds.x, 120.0);
        assert_close(left.bounds.y, 130.0);
    }

    #[test]
    fn flips_to_opposite_when_preferred_side_does_not_fit() {
        let high_anchor = Rect {
            x: 180.0,
            y: 10.0,
            width: 40.0,
            height: 20.0,
        };
        let p = place(
            high_anchor,
            (60.0, 50.0),
            VIEW,
            Side::Top,
            Align::Center,
            false,
            5.0,
            0.0,
        );
        assert_eq!(p.side, Side::Bottom);
        assert_close(p.bounds.y, 35.0);
    }

    #[test]
    fn picks_roomier_side_when_neither_fits() {
        let tiny = Rect {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        };
        let anchor = Rect {
            x: 80.0,
            y: 10.0,
            width: 40.0,
            height: 10.0,
        };
        let p = place(
            anchor,
            (40.0, 80.0),
            tiny,
            Side::Top,
            Align::Center,
            false,
            0.0,
            0.0,
        );
        assert_eq!(p.side, Side::Bottom);
        assert_close(p.bounds.y, 20.0);
    }

    #[test]
    fn clamps_position_within_padding() {
        let anchor = Rect {
            x: 380.0,
            y: 270.0,
            width: 20.0,
            height: 20.0,
        };
        let p = place(
            anchor,
            (100.0, 40.0),
            VIEW,
            Side::Bottom,
            Align::End,
            false,
            10.0,
            12.0,
        );
        assert_close(p.bounds.x, 288.0);
        assert_eq!(p.side, Side::Top);
        assert_close(p.bounds.y, 270.0 - 10.0 - 40.0);
        assert!(p.bounds.x >= 12.0);
        assert!(p.bounds.x + p.bounds.width <= 388.0);
        assert!(p.bounds.y + p.bounds.height <= 288.0);
    }

    #[test]
    fn handles_tiny_viewport_and_oversized_popup() {
        let tiny = Rect {
            x: 10.0,
            y: 20.0,
            width: 12.0,
            height: 8.0,
        };
        let anchor = Rect {
            x: 14.0,
            y: 22.0,
            width: 4.0,
            height: 4.0,
        };
        let p = place(
            anchor,
            (100.0, 100.0),
            tiny,
            Side::Bottom,
            Align::Center,
            false,
            4.0,
            3.0,
        );
        assert_close(p.bounds.x, 13.0);
        assert_close(p.bounds.y, 23.0);
        assert_close(p.bounds.width, 0.0);
        assert_close(p.bounds.height, 0.0);
        assert!(p.bounds.x >= 10.0 && p.bounds.x + p.bounds.width <= 22.0);
        assert!(p.bounds.y >= 20.0 && p.bounds.y + p.bounds.height <= 28.0);
    }

    #[test]
    fn padding_larger_than_half_viewport_stays_inside() {
        let view = Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let anchor = Rect {
            x: 5.0,
            y: 5.0,
            width: 0.0,
            height: 0.0,
        };
        let p = place(
            anchor,
            (50.0, 50.0),
            view,
            Side::Right,
            Align::Center,
            false,
            2.0,
            20.0,
        );
        assert_eq!(p.side, Side::Right);
        assert_close(p.bounds.width, 0.0);
        assert_close(p.bounds.height, 0.0);
        assert_close(p.bounds.x, 5.0);
        assert_close(p.bounds.y, 5.0);
    }

    #[test]
    fn zero_sized_viewport_collapses_to_origin() {
        let empty = Rect {
            x: 7.0,
            y: 9.0,
            width: 0.0,
            height: 0.0,
        };
        let anchor = Rect {
            x: 7.0,
            y: 9.0,
            width: 0.0,
            height: 0.0,
        };
        let p = place(
            anchor,
            (20.0, 20.0),
            empty,
            Side::Top,
            Align::Center,
            true,
            4.0,
            2.0,
        );
        assert_eq!(
            p.bounds,
            Rect {
                x: 7.0,
                y: 9.0,
                width: 0.0,
                height: 0.0
            }
        );
        assert_eq!(p.side, Side::Top);
    }
}
#[cfg(test)]
mod contract {
    use super::*;
    const V: Rect = Rect {
        x: 0.,
        y: 0.,
        width: 200.,
        height: 120.,
    };
    const A: Rect = Rect {
        x: 30.25,
        y: 50.,
        width: 20.,
        height: 20.,
    };
    #[test]
    fn ties_keep_the_gap_and_round_only_across() {
        let spec = PlacementSpec {
            scale: 2.,
            gap: 3.,
            ..Default::default()
        };
        let p = spec.place(A, V, (33., 100.)).unwrap();
        assert_eq!(
            p.rect,
            Rect {
                x: 30.5,
                y: 73.,
                width: 33.,
                height: 47.
            }
        );
        assert!(p.shrunk && !p.flipped && !p.shifted);
    }
    #[test]
    fn stale_or_offscreen_origins_are_inert() {
        let s = PlacementSpec::default();
        assert!(s.at(None, V, (5., 5.)).is_none());
        for x in [200., -20., f32::NAN, f32::INFINITY] {
            assert!(s.place(Rect { x, ..A }, V, (5., 5.)).is_none())
        }
        for scale in [0., -1., f32::NAN, 1e31] {
            assert!(PlacementSpec { scale, ..s }.place(A, V, (5., 5.)).is_none())
        }
    }
    #[test]
    fn physical_edges_mirror_and_shrink_in_safe_area() {
        for edge in [Edge::Above, Edge::Below, Edge::Start, Edge::End] {
            for rtl in [true, false] {
                for align in [Align::Start, Align::Center, Align::End] {
                    let s = PlacementSpec {
                        edge,
                        rtl,
                        align,
                        scale: 1.5,
                        inset: Insets {
                            left: 7.,
                            top: 4.,
                            right: 8.,
                            bottom: 6.,
                        },
                        gap: 4.,
                    };
                    let p = s.place(A, V, (300., 220.)).unwrap();
                    let r = p.rect;
                    assert!(
                        r.x >= 7. && r.y >= 4. && r.x + r.width <= 192. && r.y + r.height <= 114.
                    );
                    assert!(
                        r.x + r.width <= A.x - 4.
                            || r.x >= A.x + A.width + 4.
                            || r.y + r.height <= A.y - 4.
                            || r.y >= A.y + A.height + 4.
                    );
                    assert!(p.shrunk);
                    if matches!(edge, Edge::Start | Edge::End) {
                        assert_eq!(p.edge.side(rtl), Side::Right);
                        assert_eq!(p.flipped, (edge == Edge::Start) != rtl);
                    }
                }
            }
        }
    }
}
