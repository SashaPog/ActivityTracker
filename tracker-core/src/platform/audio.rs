//! Which audible process belongs to the focused window (SPEC §2.4), without
//! the OS: process-family matching and the 5 s hysteresis.

use std::collections::HashMap;

/// A peak above this is sound.
pub const AUDIBLE_PEAK: f32 = 0.001;
/// A process stays audible this long after its last sound (quiet moments in
/// speech).
pub const AUDIBLE_HOLD_MS: u64 = 5000;
/// How many parents of an audio process are looked at.
pub const MAX_ANCESTORS: usize = 4;

/// The shell starts most apps, so being its child says nothing: an Explorer
/// window in front must not count the music player started from it.
const SHELL_EXE: &str = "explorer.exe";

/// Child pid → parent pid, from a process snapshot.
pub type Parents = HashMap<u32, u32>;

/// The focused process, as the window source reports it.
#[derive(Debug, Clone, Copy)]
pub struct Focused<'a> {
    pub pid: u32,
    /// Lowercase.
    pub exe_name: &'a str,
    /// Empty when unknown (elevated).
    pub exe_path: &'a str,
}

/// Whether the audio session of process `pid` (image `path`, empty when
/// unknown) belongs to `focused`: the same process, the same image, or
/// `focused` is among its ancestors (the shell never counts as one).
pub fn same_family(focused: Focused<'_>, pid: u32, path: &str, parents: &Parents) -> bool {
    if pid == focused.pid || (!path.is_empty() && path.eq_ignore_ascii_case(focused.exe_path)) {
        return true;
    }
    if focused.exe_name == SHELL_EXE {
        return false;
    }
    let mut at = pid;
    for _ in 0..MAX_ANCESTORS {
        match parents.get(&at) {
            Some(&p) if p == focused.pid => return true,
            // 0 is the idle process; a process that is its own parent ends
            // the walk too.
            Some(&p) if p != 0 && p != at => at = p,
            _ => return false,
        }
    }
    false
}

/// Remembers when each process was last heard.
#[derive(Debug, Default)]
pub struct Hearing {
    /// pid → monotonic ms of its last sound.
    last: HashMap<u32, u64>,
}

impl Hearing {
    /// A peak meter reading of a session of `pid`.
    pub fn note(&mut self, pid: u32, peak: f32, mono_ms: u64) {
        if peak > AUDIBLE_PEAK {
            self.last.insert(pid, mono_ms);
        }
    }

    /// Whether `pid` made a sound within [`AUDIBLE_HOLD_MS`].
    pub fn is_audible(&self, pid: u32, mono_ms: u64) -> bool {
        self.last
            .get(&pid)
            .is_some_and(|t| mono_ms.saturating_sub(*t) <= AUDIBLE_HOLD_MS)
    }

    /// Forgets processes that have gone quiet.
    pub fn prune(&mut self, mono_ms: u64) {
        self.last
            .retain(|_, t| mono_ms.saturating_sub(*t) <= AUDIBLE_HOLD_MS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";

    fn focused(pid: u32) -> Focused<'static> {
        Focused {
            pid,
            exe_name: "chrome.exe",
            exe_path: CHROME,
        }
    }

    #[test]
    fn same_pid_or_same_image_is_family() {
        let none = Parents::new();
        assert!(same_family(focused(10), 10, "", &none));
        assert!(same_family(focused(10), 99, &CHROME.to_uppercase(), &none));
        assert!(!same_family(focused(10), 99, r"C:\vlc.exe", &none));
    }

    #[test]
    fn unknown_paths_never_match_each_other() {
        let elevated = Focused {
            pid: 10,
            exe_name: "<elevated>",
            exe_path: "",
        };
        assert!(!same_family(elevated, 99, "", &Parents::new()));
    }

    #[test]
    fn ancestors_count_up_to_four_levels() {
        // 10 ← 11 ← 12 ← 13 ← 14 ← 15
        let parents: Parents = (11..=15).map(|p| (p, p - 1)).collect();
        for pid in 11..=14 {
            assert!(same_family(focused(10), pid, "x", &parents), "{pid}");
        }
        assert!(!same_family(focused(10), 15, "x", &parents), "too deep");
        assert!(
            !same_family(focused(12), 11, "x", &parents),
            "a child in front does not own its parent's sound"
        );
    }

    #[test]
    fn parent_loops_end() {
        let parents = Parents::from([(1, 2), (2, 1), (3, 3)]);
        assert!(!same_family(focused(10), 1, "x", &parents));
        assert!(!same_family(focused(10), 3, "x", &parents));
    }

    #[test]
    fn the_shell_does_not_own_what_it_started() {
        let shell = Focused {
            pid: 10,
            exe_name: "explorer.exe",
            exe_path: r"C:\Windows\explorer.exe",
        };
        let parents = Parents::from([(20, 10)]);
        assert!(!same_family(shell, 20, r"C:\spotify.exe", &parents));
        assert!(same_family(shell, 10, "", &parents));
    }

    #[test]
    fn hearing_holds_for_five_seconds() {
        let mut h = Hearing::default();
        assert!(!h.is_audible(1, 0));
        h.note(1, 0.001, 1000);
        assert!(!h.is_audible(1, 1000), "the threshold itself is silence");
        h.note(1, 0.2, 1000);
        h.note(1, 0.0, 2000);
        assert!(h.is_audible(1, 6000));
        assert!(!h.is_audible(1, 6001));
        assert!(!h.is_audible(2, 1000));
        h.prune(6001);
        assert!(h.last.is_empty());
    }
}
