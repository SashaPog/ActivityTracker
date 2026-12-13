//! When a gamepad was last used (SPEC §2.2), without the OS: deadzones,
//! packet numbers and the slow re-probe of empty slots.

/// XInput controller slots.
pub const SLOTS: usize = 4;
/// Asking an empty slot is slow, so it happens this often.
pub const REPROBE_MS: u64 = 5000;
/// Stick deadzones (`XINPUT_GAMEPAD_{LEFT,RIGHT}_THUMB_DEADZONE`).
pub const LEFT_DEADZONE: i16 = 7849;
pub const RIGHT_DEADZONE: i16 = 8689;
/// A trigger counts above this (`XINPUT_GAMEPAD_TRIGGER_THRESHOLD`).
pub const TRIGGER_THRESHOLD: u8 = 30;

/// One reading of a connected controller.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PadState {
    /// Changes whenever anything below does.
    pub packet: u32,
    pub buttons: u16,
    pub triggers: (u8, u8),
    pub left: (i16, i16),
    pub right: (i16, i16),
}

/// Reads a controller slot (`0..SLOTS`); `None`: nothing connected there.
pub trait PadProbe {
    fn read(&mut self, slot: usize) -> Option<PadState>;
}

fn outside(stick: (i16, i16), deadzone: i16) -> bool {
    let square = |v: i16| i64::from(v) * i64::from(v);
    square(stick.0) + square(stick.1) > square(deadzone)
}

/// Whether going from `prev` to `now` is the user's doing. A new packet
/// alone is not: a worn stick drifts inside its deadzone all the time.
fn is_input(prev: &PadState, now: &PadState) -> bool {
    let beyond = |p: &PadState| {
        p.triggers.0 > TRIGGER_THRESHOLD
            || p.triggers.1 > TRIGGER_THRESHOLD
            || outside(p.left, LEFT_DEADZONE)
            || outside(p.right, RIGHT_DEADZONE)
    };
    // `prev` too: letting a stick or trigger go is input.
    now.packet != prev.packet && (now.buttons != prev.buttons || beyond(now) || beyond(prev))
}

#[derive(Debug, Clone, Copy, Default)]
struct Slot {
    /// The last reading while connected.
    last: Option<PadState>,
    /// Monotonic time an empty slot is asked again.
    next_probe: u64,
}

/// Polls all slots once per tick.
#[derive(Debug)]
pub struct Gamepads {
    slots: [Slot; SLOTS],
    last_input_ms: Option<i64>,
}

impl Default for Gamepads {
    fn default() -> Self {
        // Staggered, so one tick asks at most one empty slot.
        let mut slots = [Slot::default(); SLOTS];
        let mut at = 0;
        for s in &mut slots {
            s.next_probe = at;
            at += 1000;
        }
        Self {
            slots,
            last_input_ms: None,
        }
    }
}

impl Gamepads {
    /// Reads the slots; returns the wall time of the last gamepad input.
    pub fn poll(&mut self, probe: &mut impl PadProbe, ts_ms: i64, mono_ms: u64) -> Option<i64> {
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if slot.last.is_none() && mono_ms < slot.next_probe {
                continue;
            }
            let now = probe.read(i);
            match (&slot.last, &now) {
                // The first reading after connecting is only the baseline.
                (Some(prev), Some(now)) if is_input(prev, now) => {
                    self.last_input_ms = Some(ts_ms);
                }
                (_, None) => slot.next_probe = mono_ms.saturating_add(REPROBE_MS),
                _ => {}
            }
            slot.last = now;
        }
        self.last_input_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scripted slots; counts the reads per slot.
    #[derive(Default)]
    struct Fake {
        pads: [Option<PadState>; SLOTS],
        reads: [usize; SLOTS],
    }

    impl PadProbe for Fake {
        fn read(&mut self, slot: usize) -> Option<PadState> {
            self.reads[slot] += 1;
            self.pads[slot]
        }
    }

    fn pad(packet: u32) -> PadState {
        PadState {
            packet,
            ..PadState::default()
        }
    }

    /// Feeds slot 0 with `states`, one per second; the last input in ticks.
    fn last_input(states: &[PadState]) -> Option<i64> {
        let (mut g, mut f) = (Gamepads::default(), Fake::default());
        let mut last = None;
        for (i, s) in states.iter().enumerate() {
            f.pads[0] = Some(*s);
            last = g.poll(&mut f, i as i64, i as u64 * 1000);
        }
        last
    }

    #[test]
    fn connecting_is_not_input() {
        let held = PadState {
            buttons: 1,
            ..pad(7)
        };
        assert_eq!(last_input(&[held]), None);
        assert_eq!(last_input(&[held, held, held]), None, "same packet");
    }

    #[test]
    fn drift_inside_the_deadzone_is_not_input() {
        let drift = |packet, x| PadState {
            left: (x, -3000),
            right: (x, 2000),
            ..pad(packet)
        };
        assert_eq!(
            last_input(&[drift(1, 0), drift(2, 900), drift(3, -50)]),
            None
        );
    }

    #[test]
    fn sticks_count_outside_their_own_deadzone() {
        let left = |packet, x| PadState {
            left: (x, 0),
            ..pad(packet)
        };
        let right = |packet, x| PadState {
            right: (x, 0),
            ..pad(packet)
        };
        assert_eq!(last_input(&[pad(1), left(2, LEFT_DEADZONE)]), None);
        assert_eq!(last_input(&[pad(1), left(2, LEFT_DEADZONE + 1)]), Some(1));
        assert_eq!(last_input(&[pad(1), right(2, LEFT_DEADZONE + 1)]), None);
        assert_eq!(last_input(&[pad(1), right(2, i16::MIN)]), Some(1));
    }

    #[test]
    fn the_deadzone_is_round() {
        let diagonal = PadState {
            left: (6000, 6000),
            ..pad(2)
        };
        assert_eq!(last_input(&[pad(1), diagonal]), Some(1));
    }

    #[test]
    fn triggers_count_above_the_threshold() {
        let trigger = |packet, v| PadState {
            triggers: (0, v),
            ..pad(packet)
        };
        assert_eq!(last_input(&[pad(1), trigger(2, 30)]), None);
        assert_eq!(last_input(&[pad(1), trigger(2, 31)]), Some(1));
    }

    #[test]
    fn press_and_release_count_but_holding_does_not() {
        let held = PadState {
            buttons: 0x1000,
            ..pad(2)
        };
        assert_eq!(last_input(&[pad(1), held, held, held]), Some(1));
        assert_eq!(last_input(&[pad(1), held, held, pad(3)]), Some(3));
        // A held button does not turn drift into input.
        let drift = PadState {
            left: (500, 0),
            packet: 3,
            ..held
        };
        assert_eq!(last_input(&[pad(1), held, drift]), Some(1));
        // Letting a stick go counts as well.
        let pushed = PadState {
            left: (30_000, 0),
            ..pad(2)
        };
        assert_eq!(last_input(&[pad(1), pushed, pushed, pad(3)]), Some(3));
    }

    #[test]
    fn empty_slots_are_asked_every_5_s_and_one_per_tick() {
        let (mut g, mut f) = (Gamepads::default(), Fake::default());
        for s in 0..20u64 {
            let before: usize = f.reads.iter().sum();
            g.poll(&mut f, s as i64, s * 1000);
            let reads = f.reads.iter().sum::<usize>() - before;
            assert!(reads <= 1, "tick {s}");
        }
        assert_eq!(f.reads, [4, 4, 4, 4]);
    }

    #[test]
    fn connected_slots_are_read_every_tick_and_reconnecting_is_not_input() {
        let (mut g, mut f) = (Gamepads::default(), Fake::default());
        f.pads[0] = Some(pad(1));
        for s in 0..5u64 {
            g.poll(&mut f, s as i64, s * 1000);
        }
        assert_eq!(f.reads[0], 5);
        f.pads[0] = None;
        g.poll(&mut f, 5, 5000);
        f.pads[0] = Some(PadState {
            buttons: 1,
            ..pad(99)
        });
        for s in 6..10u64 {
            g.poll(&mut f, s as i64, s * 1000);
        }
        assert_eq!(f.reads[0], 6, "not asked again yet");
        assert_eq!(g.poll(&mut f, 10, 10_000), None);
        f.pads[0] = Some(pad(100));
        assert_eq!(g.poll(&mut f, 11, 11_000), Some(11));
        assert_eq!(g.poll(&mut f, 12, 12_000), Some(11), "kept");
    }
}
