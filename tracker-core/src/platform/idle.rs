//! Keyboard/mouse idle time: tick count → wall clock (SPEC §2.2).
//!
//! `GetLastInputInfo` reports the last input as a 32-bit tick count
//! (`dwTime`, ms since boot), which wraps every ~49.7 days. `GetTickCount64`
//! does not wrap. The idle time is the difference of the two, taken modulo
//! 2^32, and the wall-clock time of the last input is
//! `now_ms - (GetTickCount64() - dwTime)`.
//!
//! The arithmetic is pure so it is tested without the OS; the Win32 calls are
//! in `platform::windows::idle`.

/// One full cycle of the 32-bit tick counter.
const TICK32_PERIOD: u64 = 1 << 32;

/// Ms since the last input, given the current 64-bit tick count and the
/// 32-bit tick of the last input.
///
/// The 64-bit tick of the last input is rebuilt as the latest value with the
/// same low 32 bits that is not after `now_tick`, so a counter wrap between
/// the input and now is handled. An idle time of 49.7 days or more cannot be
/// told apart from a shorter one; that is accepted. If the input tick cannot
/// lie before `now_tick` (only possible with a racy read early after boot),
/// the idle time is 0.
pub fn idle_ms(now_tick: u64, last_input_tick32: u32) -> u64 {
    let high = now_tick & !(TICK32_PERIOD - 1);
    let mut last = high | u64::from(last_input_tick32);
    if last > now_tick {
        match last.checked_sub(TICK32_PERIOD) {
            Some(prev) => last = prev,
            None => return 0,
        }
    }
    now_tick - last
}

/// Wall-clock time (UTC epoch ms) of the last input.
///
/// `now_ms` is the wall clock read at the same moment as `now_tick`.
pub fn last_input_wall_ms(now_ms: i64, now_tick: u64, last_input_tick32: u32) -> i64 {
    let idle = i64::try_from(idle_ms(now_tick, last_input_tick32)).unwrap_or(i64::MAX);
    now_ms.saturating_sub(idle)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW_MS: i64 = 1_765_000_000_000;

    #[test]
    fn no_wrap_simple_difference() {
        assert_eq!(idle_ms(10_000, 7_000), 3_000);
        assert_eq!(last_input_wall_ms(NOW_MS, 10_000, 7_000), NOW_MS - 3_000);
    }

    #[test]
    fn input_on_this_tick_is_zero_idle() {
        assert_eq!(idle_ms(123_456, 123_456), 0);
        assert_eq!(last_input_wall_ms(NOW_MS, 123_456, 123_456), NOW_MS);
    }

    #[test]
    fn wrap_between_input_and_now() {
        // Input 500 ms before the counter wrapped; now 1_500 ms after the wrap.
        let input32 = u32::MAX - 499;
        let now_tick = TICK32_PERIOD + 1_500;
        assert_eq!(idle_ms(now_tick, input32), 2_000);
        assert_eq!(
            last_input_wall_ms(NOW_MS, now_tick, input32),
            NOW_MS - 2_000
        );
    }

    #[test]
    fn wrap_exactly_at_boundary() {
        assert_eq!(idle_ms(TICK32_PERIOD, u32::MAX), 1);
        assert_eq!(idle_ms(TICK32_PERIOD, 0), 0);
    }

    #[test]
    fn after_several_wraps_without_wrap_since_input() {
        // Uptime of ~150 days: the high bits must not leak into the result.
        let now_tick = 3 * TICK32_PERIOD + 90_000;
        assert_eq!(idle_ms(now_tick, 30_000), 60_000);
    }

    #[test]
    fn after_several_wraps_with_wrap_since_input() {
        let now_tick = 3 * TICK32_PERIOD + 100;
        let input32 = u32::MAX - 899; // 900 ms before the third wrap
        assert_eq!(idle_ms(now_tick, input32), 1_000);
    }

    #[test]
    fn input_tick_ahead_early_after_boot_is_zero() {
        // A racy read where the input tick is after now and no earlier cycle exists.
        assert_eq!(idle_ms(1_000, 2_000), 0);
        assert_eq!(last_input_wall_ms(NOW_MS, 1_000, 2_000), NOW_MS);
    }

    #[test]
    fn long_idle_just_under_a_full_cycle() {
        let now_tick = TICK32_PERIOD + 10;
        assert_eq!(idle_ms(now_tick, 11), TICK32_PERIOD - 1);
    }

    #[test]
    fn wall_conversion_saturates() {
        assert_eq!(
            last_input_wall_ms(i64::MIN + 5, TICK32_PERIOD + 10, 11),
            i64::MIN
        );
    }
}
