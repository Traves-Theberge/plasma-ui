//! Pure Rust port of `plasma/schedule.blood` with no GPUI dependencies.
//!
//! `Interval` is a periodic deadline on the host's monotonic nanosecond clock.
//! It is owned and polled by the host: there is no timer thread or message
//! queue. `WindowSchedule` keeps one redraw decision per surface. The host still
//! owns visibility, input dispatch, scene events and wakeup conversion.

/// A host wakeup request. `Now` wins over any deadline and `Idle` is neutral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wakeup {
    #[default]
    Idle,
    Now,
    At {
        deadline_ns: u64,
    },
}

impl Wakeup {
    /// Select the earliest request. Immediate work wins and idle is neutral.
    pub fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Now, _) | (_, Self::Now) => Self::Now,
            (Self::Idle, other) => other,
            (this, Self::Idle) => this,
            (Self::At { deadline_ns: a }, Self::At { deadline_ns: b }) => Self::At {
                deadline_ns: a.min(b),
            },
        }
    }

    /// Convert to a host wait in milliseconds, rounding a partial millisecond
    /// up before applying the idle cap. Join deadlines before converting so
    /// cancellation remains immediate.
    pub fn wait_ms(self, now_ns: u64, idle_ms: u64) -> u64 {
        match self {
            Self::Idle => idle_ms,
            Self::Now => 0,
            Self::At { deadline_ns } => {
                let remaining = deadline_ns.saturating_sub(now_ns);
                if remaining == 0 {
                    0
                } else {
                    ((remaining - 1) / 1_000_000 + 1).min(idle_ms)
                }
            }
        }
    }
}

/// A periodic deadline on the host's monotonic nanosecond clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Interval {
    due: u64,
    period: u64,
}

impl Interval {
    /// An idle interval with no wakeup deadline.
    pub const fn new() -> Self {
        Self { due: 0, period: 0 }
    }

    /// Replace any earlier deadline. A zero period or an unrepresentable first
    /// deadline disarms the interval. The first tick is one period from now.
    pub fn start(&mut self, now_ns: u64, period_ns: u64) {
        if period_ns == 0 || period_ns > u64::MAX - now_ns {
            self.cancel();
            return;
        }
        self.period = period_ns;
        self.due = now_ns + period_ns;
    }

    /// Return to idle and drop any stale wakeup.
    pub fn cancel(&mut self) {
        *self = Self::new();
    }

    /// The deadline to pass to `Wakeup::join`, or idle when cancelled.
    pub fn wakeup(&self) -> Wakeup {
        if self.period == 0 {
            Wakeup::Idle
        } else {
            Wakeup::At {
                deadline_ns: self.due,
            }
        }
    }

    /// Coalesce missed periods into one tick, retaining the original phase.
    /// Skips forward in constant time, including after a long suspension.
    pub fn poll(&mut self, now_ns: u64) -> bool {
        if self.period == 0 || now_ns < self.due {
            return false;
        }
        let remaining = self.period - (now_ns - self.due) % self.period;
        if remaining > u64::MAX - now_ns {
            self.cancel();
        } else {
            self.due = now_ns + remaining;
        }
        true
    }
}

/// Requested frame work from the host's engine for one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameKind {
    #[default]
    Idle,
    Paint,
    Relayout,
}

/// Per-step facts from the scene and host, independent of visual timers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameRequest {
    pub kind: FrameKind,
    pub pending: bool,
    pub active: bool,
}

/// Minimal scene hook used by `WindowSchedule::begin`.
///
/// A GPUI adapter can implement this for a wrapper around its scene, or call
/// `begin` with a closure because every `FnMut()` implements it.
pub trait Invalidates {
    fn invalidate(&mut self);
}

impl<F: FnMut()> Invalidates for F {
    fn invalidate(&mut self) {
        self();
    }
}

/// Keep one schedule per surface. New and remapped surfaces need one refresh.
/// The host still owns visibility, input dispatch and the scene's own events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowSchedule {
    shown: bool,
    dirty: bool,
    active: bool,
}

impl Default for WindowSchedule {
    fn default() -> Self {
        Self {
            shown: true,
            dirty: true,
            active: false,
        }
    }
}

impl WindowSchedule {
    /// A new visible window starts dirty and requests one rebuild.
    pub const fn new() -> Self {
        Self {
            shown: true,
            dirty: true,
            active: false,
        }
    }

    /// Construct a schedule with the requested initial visibility. An initially
    /// hidden schedule still starts dirty so restoring it refreshes once.
    pub const fn new_visible(visible: bool) -> Self {
        Self {
            shown: visible,
            dirty: true,
            active: false,
        }
    }

    pub const fn visible(&self) -> bool {
        self.shown
    }

    pub fn set_visible(&mut self, visible: bool) {
        if visible && !self.shown {
            self.dirty = true;
        }
        self.shown = visible;
    }

    /// Accumulate independent changes. An unchanged observation cannot clear a
    /// pending invalidation.
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Invalidate only when the observation changed. True values accumulate
    /// until the next visible `begin`.
    pub fn invalidate_if(&mut self, changed: bool) {
        if changed {
            self.dirty = true;
        }
    }

    /// Call just before stepping the visible scene. False skips visual work,
    /// including scene invalidation. Input, host callbacks and service
    /// deadlines still run while hidden.
    pub fn begin(&mut self, scene: &mut impl Invalidates) -> bool {
        if !self.shown {
            return false;
        }
        if self.dirty {
            scene.invalidate();
            self.dirty = false;
        }
        true
    }

    /// Call once after stepping. Forward changes to the host's frame request
    /// even on the transition back to idle. A pending submit is independent.
    pub fn take_present(&mut self, frame: FrameRequest) -> bool {
        if !self.shown {
            return false;
        }
        let submit =
            !matches!(frame.kind, FrameKind::Idle) || frame.pending || frame.active != self.active;
        self.active = frame.active;
        submit
    }

    /// Pass fresh wakeups each time through the loop. Join results from several
    /// windows before converting to milliseconds, so cancellation is immediate.
    /// Hidden surfaces suppress visual deadlines but keep service wakeups.
    pub fn wakeup(&self, visual: Wakeup, service: Wakeup) -> Wakeup {
        if !self.shown {
            return service;
        }
        if self.dirty {
            return Wakeup::Now;
        }
        visual.join(service)
    }

    /// `WindowSchedule::wakeup` with both default idle wakeups.
    pub fn wakeup_idle(&self) -> Wakeup {
        self.wakeup(Wakeup::Idle, Wakeup::Idle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_work_coalesces_late_ticks_preserves_phase_and_cancels_without_stale_wake() {
        let mut beat = Interval::new();
        assert_eq!(beat.wakeup(), Wakeup::Idle);
        assert!(!beat.poll(0));
        beat.start(0, 10);
        assert!(!beat.poll(9));
        assert!(beat.poll(10));
        assert!(!beat.poll(10));
        assert!(beat.poll(107));
        assert!(!beat.poll(108));
        assert_eq!(beat.wakeup(), Wakeup::At { deadline_ns: 110 });
        beat.start(108, 50);
        assert!(!beat.poll(110));
        assert!(!beat.poll(157));
        assert!(beat.poll(158));
        beat.cancel();
        assert!(!beat.poll(1000));
        assert_eq!(beat.wakeup(), Wakeup::Idle);
    }

    #[test]
    fn zero_saturated_and_final_host_times_cannot_spin_or_wrap_the_clock() {
        let mut beat = Interval::new();
        beat.start(2, 30);
        beat.start(6, 0);
        assert_eq!(beat.wakeup(), Wakeup::Idle);
        beat.start(u64::MAX - 1, 2);
        assert_eq!(beat.wakeup(), Wakeup::Idle);
        beat.start(0, 1);
        assert!(beat.poll(u64::MAX - 1));
        assert_eq!(beat.wakeup().wait_ms(u64::MAX - 1, 10), 1);
        assert!(beat.poll(u64::MAX));
        assert!(!beat.poll(u64::MAX));
        assert_eq!(beat.wakeup(), Wakeup::Idle);
    }

    #[test]
    fn wakeup_join_and_wait_rounding() {
        assert_eq!(Wakeup::Idle.join(Wakeup::Now), Wakeup::Now);
        assert_eq!(Wakeup::Now.join(Wakeup::Idle), Wakeup::Now);
        assert_eq!(Wakeup::Idle.join(Wakeup::Idle), Wakeup::Idle);
        let early = Wakeup::At {
            deadline_ns: 8_000_001,
        };
        let late = Wakeup::At {
            deadline_ns: 9_000_001,
        };
        assert_eq!(early.join(late), early);
        assert_eq!(late.join(early), early);
        assert_eq!(early.join(Wakeup::Now), Wakeup::Now);
        assert_eq!(Wakeup::Idle.wait_ms(0, 2000), 2000);
        assert_eq!(Wakeup::Now.wait_ms(0, 2000), 0);
        assert_eq!(early.wait_ms(1, 2000), 8);
        assert_eq!(early.wait_ms(0, 2000), 9);
        assert_eq!(early.wait_ms(8_000_001, 2000), 0);
        assert_eq!(early.wait_ms(8_000_002, 2000), 0);
        assert_eq!(early.wait_ms(0, 3), 3);
    }

    #[test]
    fn window_wakeups_merge_service_paint_and_independent_deadlines_with_a_single_ceiling() {
        let mut a = WindowSchedule::new();
        let mut b = WindowSchedule::new();
        let mut wa = 0;
        let mut wb = 0;
        assert_eq!(a.wakeup_idle(), Wakeup::Now);
        assert_eq!(b.wakeup_idle(), Wakeup::Now);
        assert!(a.begin(&mut || wa += 1));
        assert!(b.begin(&mut || wb += 1));
        assert_eq!((wa, wb), (1, 1));
        let visual = Wakeup::At {
            deadline_ns: 9_000_001,
        };
        let service = Wakeup::At {
            deadline_ns: 12_000_000,
        };
        let other = Wakeup::At {
            deadline_ns: 8_000_001,
        };
        let wake = a
            .wakeup(visual, service)
            .join(b.wakeup(other, Wakeup::Idle));
        assert_eq!(wake, other);
        assert_eq!(wake.wait_ms(1, 2000), 8);
        assert_eq!(wake.wait_ms(0, 2000), 9);
        assert_eq!(a.wakeup(visual, service), visual);
        assert_eq!(a.wakeup(service, visual), visual);
        assert_eq!(a.wakeup(visual, Wakeup::Idle).wait_ms(0, 3), 3);
        a.set_visible(false);
        a.invalidate();
        assert!(!a.begin(&mut || wa += 1));
        assert_eq!((wa, wb), (1, 1));
        assert_eq!(a.wakeup(Wakeup::Now, service), service);
        assert_eq!(a.wakeup(visual, Wakeup::Now), Wakeup::Now);
        assert_eq!(a.wakeup(visual, Wakeup::Idle), Wakeup::Idle);
        assert_eq!(b.wakeup_idle(), Wakeup::Idle);
        a.set_visible(true);
        assert_eq!(a.wakeup_idle(), Wakeup::Now);
        assert!(a.begin(&mut || wa += 1));
        assert_eq!(wa, 2);
        a.set_visible(true);
        assert_eq!(a.wakeup_idle(), Wakeup::Idle);
    }

    #[test]
    fn pending_submits_and_changes_of_display_link_state_survive_idle_and_hidden_turns() {
        let mut s = WindowSchedule::new();
        assert!(s.take_present(FrameRequest {
            kind: FrameKind::Paint,
            ..FrameRequest::default()
        }));
        assert!(!s.take_present(FrameRequest::default()));
        assert!(s.take_present(FrameRequest {
            pending: true,
            ..FrameRequest::default()
        }));
        assert!(s.take_present(FrameRequest {
            active: true,
            ..FrameRequest::default()
        }));
        assert!(!s.take_present(FrameRequest {
            active: true,
            ..FrameRequest::default()
        }));
        s.set_visible(false);
        assert!(!s.take_present(FrameRequest {
            kind: FrameKind::Relayout,
            pending: true,
            active: false,
        }));
        s.set_visible(true);
        assert!(s.take_present(FrameRequest::default()));
        assert!(!s.take_present(FrameRequest::default()));
    }

    #[test]
    fn a_hidden_window_coalesces_external_updates_and_redraws_exactly_once_on_restore() {
        let mut schedule = WindowSchedule::new();
        let mut invalidations = 0;
        assert!(schedule.begin(&mut || invalidations += 1));
        assert_eq!(invalidations, 1);
        schedule.set_visible(false);
        for n in 0..120u64 {
            schedule.invalidate_if(n == 0);
            assert!(!schedule.begin(&mut || invalidations += 1));
            assert_eq!(schedule.wakeup(Wakeup::Now, Wakeup::Idle), Wakeup::Idle);
        }
        assert_eq!(invalidations, 1);
        schedule.set_visible(true);
        schedule.invalidate();
        schedule.invalidate_if(false);
        assert!(schedule.begin(&mut || invalidations += 1));
        assert_eq!(invalidations, 2);
        assert!(schedule.begin(&mut || invalidations += 1));
        assert_eq!(invalidations, 2);
    }

    #[test]
    fn initially_hidden_schedule_waits_for_restore_before_invalidating() {
        let mut schedule = WindowSchedule::new_visible(false);
        let mut scene = FakeScene::default();
        assert!(!schedule.visible());
        assert_eq!(
            schedule.wakeup(
                Wakeup::At { deadline_ns: 100 },
                Wakeup::At { deadline_ns: 200 }
            ),
            Wakeup::At { deadline_ns: 200 }
        );
        assert!(!schedule.begin(&mut scene));
        assert_eq!(scene.invalidations, 0);
        schedule.set_visible(true);
        assert_eq!(schedule.wakeup_idle(), Wakeup::Now);
        assert!(schedule.begin(&mut scene));
        assert_eq!(scene.invalidations, 1);
        assert_eq!(schedule.wakeup_idle(), Wakeup::Idle);
    }

    #[derive(Default)]
    struct FakeScene {
        invalidations: usize,
    }

    impl Invalidates for FakeScene {
        fn invalidate(&mut self) {
            self.invalidations += 1;
        }
    }
}
