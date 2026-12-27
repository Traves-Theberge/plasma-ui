//! Activity bars from plasma/activity.blood. At most 40 trailing samples.
//! The strip fills the available width; bars are decorative.
use super::Plasma;
use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

const MAX_BARS: usize = 40;
const EMPTY_BAR: f32 = 3.0;
const MIN_BAR: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Summary {
    count: usize,
    peak: u64,
    current: u64,
}

impl Summary {
    fn from_samples(samples: &[u64]) -> Self {
        let tail = tail(samples);
        Self {
            count: tail.len(),
            peak: tail.iter().copied().max().unwrap_or(0),
            current: tail.last().copied().unwrap_or(0),
        }
    }
}

fn tail(samples: &[u64]) -> &[u64] {
    &samples[samples.len().saturating_sub(MAX_BARS)..]
}

fn trailing_samples(samples: &[u64]) -> [u64; MAX_BARS] {
    let mut bars = [0; MAX_BARS];
    let tail = tail(samples);
    bars[MAX_BARS - tail.len()..].copy_from_slice(tail);
    bars
}

fn bar_height(sample: u64, peak: u64, height: f32) -> f32 {
    let height = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    if sample == 0 {
        return EMPTY_BAR.min(height);
    }
    if peak == 0 {
        return 0.0;
    }
    let value = MIN_BAR + (height - MIN_BAR) * sample as f32 / peak as f32;
    if value.is_finite() {
        value.clamp(0.0, height)
    } else {
        height
    }
}

fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len.saturating_sub(1) / 3);
    for (i, byte) in digits.bytes().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(byte as char);
    }
    out
}

fn current_label(summary: Summary, unit: &str) -> String {
    if summary.count == 0 {
        "No samples".into()
    } else {
        format!("{} {}", grouped(summary.current), unit)
    }
}

fn count_label(summary: Summary) -> String {
    format!(
        "{} {}",
        grouped(summary.count as u64),
        if summary.count == 1 {
            "sample"
        } else {
            "samples"
        }
    )
}

fn peak_label(summary: Summary, unit: &str) -> String {
    format!("Peak {} {}", grouped(summary.peak), unit)
}

impl Plasma {
    /// At most 40 trailing samples. Bars flex to the available width. An empty
    /// slice keeps the 40-slot track and reports no samples and a zero peak.
    pub fn activity(
        self,
        label: impl Into<SharedString>,
        unit: &str,
        samples: &[u64],
        cx: &gpui::App,
    ) -> Div {
        let p = self.palette();
        let height = self.metrics().chart;
        let summary = Summary::from_samples(samples);
        let slots = trailing_samples(samples);
        let text = rgb(p.muted);
        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .min_w_0()
            .child(
                self.label(label)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(self.scale.body))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text),
            )
            .child(
                self.label(current_label(summary, unit))
                    .min_w_0()
                    .truncate()
                    .text_size(px(self.scale.title))
                    .font_family(
                        gpui::component::theme::Theme::global(cx)
                            .mono_font_family
                            .clone(),
                    )
                    .text_color(rgb(p.success)),
            );
        let mut bars = div()
            .flex()
            .flex_row()
            .items_end()
            .w_full()
            .min_w_0()
            .h(px(height))
            .gap(px(self.space.tight))
            .overflow_hidden();
        for sample in slots {
            bars = bars.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(bar_height(sample, summary.peak, height)))
                    .rounded(px(self.corners.stripe))
                    .bg(rgb(if sample == 0 { p.track } else { p.success })),
            );
        }
        let legend = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .min_w_0()
            .child(
                self.label(count_label(summary))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(self.scale.body))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text),
            )
            .child(
                self.label(peak_label(summary, unit))
                    .min_w_0()
                    .truncate()
                    .text_size(px(self.scale.body))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text),
            );
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .gap(px(self.space.row))
            .child(header)
            .child(bars)
            .child(legend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailing_samples_keep_only_the_last_forty_right_aligned() {
        assert_eq!(trailing_samples(&[]), [0; MAX_BARS]);

        let mut slots = [0; MAX_BARS];
        slots[MAX_BARS - 3..].copy_from_slice(&[7, 8, 9]);
        assert_eq!(trailing_samples(&[7, 8, 9]), slots);

        let samples: Vec<u64> = (10..50).collect();
        assert_eq!(
            trailing_samples(&samples),
            std::array::from_fn(|i| i as u64 + 10)
        );
    }

    #[test]
    fn summary_only_counts_the_trailing_samples() {
        let empty = Summary::from_samples(&[]);
        assert_eq!(
            empty,
            Summary {
                count: 0,
                peak: 0,
                current: 0
            }
        );

        let single = Summary::from_samples(&[42]);
        assert_eq!(
            single,
            Summary {
                count: 1,
                peak: 42,
                current: 42
            }
        );

        let mut samples = vec![5; 50];
        samples[0] = u64::MAX;
        samples[49] = 9;
        let long = Summary::from_samples(&samples);
        assert_eq!(
            long,
            Summary {
                count: 40,
                peak: 9,
                current: 9
            }
        );
    }

    #[test]
    fn bar_height_matches_blood_curve_for_both_densities() {
        assert_eq!(bar_height(0, 0, 48.0), 3.0);
        assert_eq!(bar_height(0, 100, 48.0), 3.0);
        assert_eq!(bar_height(50, 100, 48.0), 26.0);
        assert_eq!(bar_height(100, 100, 48.0), 48.0);
        assert_eq!(bar_height(100, 100, 32.0), 32.0);
        assert!((bar_height(10, 100, 48.0) - 8.4).abs() < 1e-5);
    }

    #[test]
    fn bar_height_stays_inside_the_chart() {
        for height in [f32::NAN, 0.0, 2.0, 32.0, 48.0] {
            let limit = if height.is_finite() { height } else { 0.0 };
            for (sample, peak) in [
                (0, 0),
                (0, 100),
                (50, 100),
                (100, 100),
                (200, 100),
                (u64::MAX, u64::MAX),
            ] {
                let drawn = bar_height(sample, peak, height);
                assert!(drawn.is_finite(), "{sample} {peak} {height}");
                assert!(drawn >= 0.0 && drawn <= limit, "{sample} {peak} {height}");
            }
        }
    }

    #[test]
    fn labels_use_english_defaults_and_grouped_integers() {
        let empty = Summary {
            count: 0,
            peak: 0,
            current: 0,
        };
        assert_eq!(current_label(empty, "evt/s"), "No samples");
        assert_eq!(count_label(empty), "0 samples");
        assert_eq!(peak_label(empty, "evt/s"), "Peak 0 evt/s");

        let one = Summary {
            count: 1,
            peak: 1234,
            current: 1500,
        };
        assert_eq!(current_label(one, "evt/s"), "1,500 evt/s");
        assert_eq!(count_label(one), "1 sample");
        assert_eq!(peak_label(one, "evt/s"), "Peak 1,234 evt/s");
        assert_eq!(grouped(u64::MAX), "18,446,744,073,709,551,615");
    }
}
