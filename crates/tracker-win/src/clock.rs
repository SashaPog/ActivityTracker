//! How Windows writes the time of day (Settings → Time & language).

use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_STIMEFORMAT};
use windows::core::PCWSTR;

/// Whether the user's Windows shows 24 hours; also when it cannot be read.
pub fn is_24h() -> bool {
    let mut buffer = [0_u16; 80];
    // SAFETY: the buffer is passed as a slice, so with its length; no name
    // means the user's own locale.
    let len = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_STIMEFORMAT, Some(&mut buffer)) };
    if len == 0 {
        return true;
    }
    let pattern: Vec<u16> = buffer.into_iter().take_while(|&c| c != 0).collect();
    pattern_is_24h(&String::from_utf16_lossy(&pattern))
}

/// `HH:mm:ss` has a capital H, `h:mm:ss tt` has not. Text in quotes is not
/// part of the pattern.
fn pattern_is_24h(pattern: &str) -> bool {
    let outside: String = pattern.split('\'').step_by(2).collect();
    !outside.contains('h')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_pattern_of_windows() {
        for (pattern, expected) in [
            ("HH:mm:ss", true),
            ("H:mm", true),
            ("h:mm:ss tt", false),
            ("tt hh:mm", false),
            ("H 'h' mm", true),
            ("", true),
        ] {
            assert_eq!(pattern_is_24h(pattern), expected, "{pattern}");
        }
    }
}
