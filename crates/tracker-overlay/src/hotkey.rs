//! The hotkey that shows and hides the overlay (SPEC §9.10).

use tracker_base::error::{Error, Result};

pub const HOTKEY: &str = "overlay.hotkey";

/// A parsed hotkey: modifiers plus one key (`A`–`Z`, `0`–`9`, `F1`–`F24`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: String,
}

impl Hotkey {
    /// `Ctrl+Alt+Shift+Win+Key`, the form stored and shown.
    pub fn canonical(&self) -> String {
        self.join("Win")
    }

    /// The form `tauri-plugin-global-shortcut` parses (`Super` for Win).
    pub fn shortcut(&self) -> String {
        self.join("Super")
    }

    fn join(&self, win: &str) -> String {
        let mut parts: Vec<&str> = Vec::with_capacity(5);
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.win {
            parts.push(win);
        }
        parts.push(&self.key);
        parts.join("+")
    }
}

fn valid_key(key: &str) -> Option<String> {
    let up = key.to_ascii_uppercase();
    let mut chars = up.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => return Some(up),
        _ => {}
    }
    let n: u8 = up.strip_prefix('F')?.parse().ok()?;
    (1..=24).contains(&n).then_some(up)
}

/// Parses `Ctrl+Shift+O` and the like (case and spaces ignored; `Control`,
/// `Win`, `Super` and `Meta` accepted). It needs Ctrl, Alt or Win, so a
/// hotkey never swallows plain typing.
pub fn parse_hotkey(text: &str) -> Result<Hotkey> {
    let invalid = |reason| Error::InvalidSetting {
        key: HOTKEY,
        reason,
    };
    let mut hk = Hotkey {
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
        key: String::new(),
    };
    for part in text.split('+').map(str::trim) {
        let flag = match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => &mut hk.ctrl,
            "alt" => &mut hk.alt,
            "shift" => &mut hk.shift,
            "win" | "super" | "meta" => &mut hk.win,
            _ => {
                if !hk.key.is_empty() {
                    return Err(invalid("more than one key"));
                }
                hk.key = valid_key(part).ok_or_else(|| invalid("unknown key"))?;
                continue;
            }
        };
        *flag = true;
    }
    if hk.key.is_empty() {
        return Err(invalid("no key"));
    }
    if !(hk.ctrl || hk.alt || hk.win) {
        return Err(invalid("needs Ctrl, Alt or Win"));
    }
    Ok(hk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_parse_to_canonical_form() {
        let ok = |t: &str| parse_hotkey(t).expect(t).canonical();
        assert_eq!(ok("Ctrl+Shift+O"), "Ctrl+Shift+O");
        assert_eq!(ok("shift+control+o"), "Ctrl+Shift+O");
        assert_eq!(ok("Win + Alt + 5"), "Alt+Win+5");
        assert_eq!(ok("Ctrl+F12"), "Ctrl+F12");
        assert_eq!(ok("meta+f24"), "Win+F24");
        assert_eq!(
            parse_hotkey("Super+Ctrl+K").expect("k").shortcut(),
            "Ctrl+Super+K"
        );
        for bad in [
            "",
            "O",
            "Shift+O",
            "Ctrl",
            "Ctrl+O+P",
            "Ctrl+F25",
            "Ctrl+Space",
            "Ctrl+é",
        ] {
            assert!(parse_hotkey(bad).is_err(), "{bad:?}");
        }
    }
}
