//! Which audible process belongs to the focused window (SPEC §2.4), without
//! the OS: process-family matching and the 5 s hysteresis.

use std::collections::HashMap;
use std::sync::Arc;

use tracker_base::model::{AudioSource, SideWindow};

/// A peak above this is sound.
pub const AUDIBLE_PEAK: f32 = 0.001;
/// A process stays audible this long after its last sound (quiet moments in
/// speech).
pub const AUDIBLE_HOLD_MS: u64 = 5000;
/// How many parents of an audio process are looked at.
pub const MAX_ANCESTORS: usize = 4;

/// The shell starts most apps, so being its child says nothing: an Explorer
/// window in front must not count the music player started from it.
pub(crate) const SHELL_EXE: &str = "explorer.exe";

/// Child pid → parent pid, from a process snapshot.
pub type Parents = HashMap<u32, u32>;

/// How long after a snapshot the next one may be taken for a new process.
const PARENTS_MIN_MS: u64 = 10_000;
/// How long a snapshot is used at most: Windows gives the id of a process
/// that ended to a new one.
const PARENTS_MAX_MS: u64 = 60_000;

/// The last process snapshot. Taking one walks every process of the PC
/// (about 10 ms), and the parent of a running process never changes, so it is
/// kept while it knows the processes that matter (task P.7).
#[derive(Debug, Default)]
pub struct ParentCache {
    parents: Parents,
    taken_ms: Option<u64>,
}

impl ParentCache {
    /// The parents, for walks that start at `pids`; `take` makes a snapshot.
    pub fn get(
        &mut self,
        mut pids: impl Iterator<Item = u32>,
        mono_ms: u64,
        take: impl FnOnce() -> Parents,
    ) -> &Parents {
        let fresh = self.taken_ms.is_some_and(|taken| {
            let age = mono_ms.saturating_sub(taken);
            age < PARENTS_MIN_MS
                || (age < PARENTS_MAX_MS && pids.all(|p| self.parents.contains_key(&p)))
        });
        if !fresh {
            self.taken_ms = Some(mono_ms);
            self.parents = take();
        }
        &self.parents
    }
}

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

/// A process that is audible now.
#[derive(Debug, Clone)]
pub struct Sound {
    pub pid: u32,
    pub exe_name: String,
    /// Empty when unknown.
    pub exe_path: String,
    pub description: Option<Arc<str>>,
}

/// A top-level window and its process.
#[derive(Debug, Clone)]
pub struct TopWindow {
    pub pid: u32,
    pub exe_name: String,
    pub exe_path: String,
    pub description: Option<Arc<str>>,
    /// `None` while minimized or covered: it only names the sound's app.
    pub side: Option<SideWindow>,
}

/// Groups what is audible into apps for the background layers (SPEC §3.3).
/// A sound belongs to the app whose window's family it is in (a helper
/// process plays for its parent); one without a window is its own app.
pub fn audible_sources(
    sounds: &[Sound],
    windows: &[TopWindow],
    focused: Option<Focused<'_>>,
    parents: &Parents,
) -> Vec<AudioSource> {
    let mut out: Vec<AudioSource> = Vec::new();
    for s in sounds {
        let family: Vec<&TopWindow> = windows
            .iter()
            .filter(|w| {
                let owner = Focused {
                    pid: w.pid,
                    exe_name: &w.exe_name,
                    exe_path: &w.exe_path,
                };
                same_family(owner, s.pid, &s.exe_path, parents)
            })
            .collect();
        let in_front = focused.filter(|f| same_family(*f, s.pid, &s.exe_path, parents));
        // The app in front, else the sound's own image, else a parent's.
        let owner = family
            .iter()
            .find(|w| in_front.is_some_and(|f| f.exe_name == w.exe_name))
            .or_else(|| family.iter().find(|w| w.exe_name == s.exe_name))
            .or_else(|| family.first());
        let (exe_name, exe_path, description) = match owner {
            Some(w) => (&w.exe_name, &w.exe_path, &w.description),
            None => (&s.exe_name, &s.exe_path, &s.description),
        };
        let at = match out.iter().position(|o| o.exe_name == *exe_name) {
            Some(i) => i,
            None => {
                out.push(AudioSource {
                    exe_name: exe_name.clone(),
                    exe_path: exe_path.clone(),
                    description: description.clone(),
                    focused: false,
                    windows: Vec::new(),
                });
                out.len() - 1
            }
        };
        let Some(source) = out.get_mut(at) else {
            continue;
        };
        source.focused |= in_front.is_some();
        for side in family
            .iter()
            .filter(|w| w.exe_name == *exe_name)
            .filter_map(|w| w.side.as_ref())
        {
            if source.windows.iter().all(|w| w.hwnd != side.hwnd) {
                source.windows.push(side.clone());
            }
        }
    }
    out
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

    /// Task P.7: how many snapshots a cache takes for `(ms, pid)` lookups,
    /// each snapshot knowing the processes 10 and 11.
    fn snapshots(lookups: &[(u64, u32)]) -> usize {
        let mut cache = ParentCache::default();
        let mut taken = 0;
        for &(ms, pid) in lookups {
            cache.get(std::iter::once(pid), ms, || {
                taken += 1;
                Parents::from([(10, 1), (11, 10)])
            });
        }
        taken
    }

    #[test]
    fn a_snapshot_is_kept_while_it_knows_the_processes() {
        assert_eq!(snapshots(&[(0, 10), (15_000, 11), (59_000, 10)]), 1);
        assert_eq!(snapshots(&[(0, 10), (60_000, 10)]), 2, "ids are reused");
    }

    #[test]
    fn an_unknown_process_asks_for_a_new_snapshot_every_ten_seconds() {
        assert_eq!(snapshots(&[(0, 10), (9_000, 99)]), 1);
        assert_eq!(snapshots(&[(0, 10), (10_000, 99)]), 2);
        assert_eq!(snapshots(&[(0, 99), (10_000, 99), (15_000, 99)]), 2);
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

    fn path(exe: &str) -> String {
        format!(r"C:\Apps\{exe}")
    }

    fn sound(pid: u32, exe: &str) -> Sound {
        Sound {
            pid,
            exe_name: exe.into(),
            exe_path: path(exe),
            description: None,
        }
    }

    fn top(pid: u32, exe: &str, hwnd: Option<isize>) -> TopWindow {
        TopWindow {
            pid,
            exe_name: exe.into(),
            exe_path: path(exe),
            description: None,
            side: hwnd.map(|hwnd| SideWindow {
                hwnd,
                monitor: 1,
                area: 100,
                title: String::new(),
            }),
        }
    }

    /// (exe, focused, hwnds) per source.
    fn summary(sources: &[AudioSource]) -> Vec<(&str, bool, Vec<isize>)> {
        sources
            .iter()
            .map(|s| {
                let hwnds = s.windows.iter().map(|w| w.hwnd).collect();
                (s.exe_name.as_str(), s.focused, hwnds)
            })
            .collect()
    }

    #[test]
    fn sounds_are_grouped_into_the_app_that_owns_them() {
        let parents = Parents::from([(21, 20), (31, 30)]);
        let sounds = [
            sound(21, "webview.exe"), // a helper of chat.exe
            sound(22, "chat.exe"),
            sound(31, "helper.exe"), // its app's only window is minimized
            sound(40, "music.exe"),  // no window at all
        ];
        let windows = [
            top(20, "chat.exe", Some(1)),
            top(20, "chat.exe", Some(2)),
            top(30, "player.exe", None),
            top(50, "code.exe", Some(3)),
        ];
        assert_eq!(
            summary(&audible_sources(&sounds, &windows, None, &parents)),
            [
                ("chat.exe", false, vec![1, 2]),
                ("player.exe", false, vec![]),
                ("music.exe", false, vec![]),
            ]
        );
    }

    #[test]
    fn the_family_in_front_is_marked() {
        let windows = [
            top(10, "chrome.exe", Some(1)),
            top(10, "chrome.exe", Some(2)),
        ];
        let sounds = [sound(11, "chrome.exe"), sound(40, "music.exe")];
        let chrome = path("chrome.exe");
        let front = Focused {
            pid: 10,
            exe_name: "chrome.exe",
            exe_path: &chrome,
        };
        let sources = audible_sources(&sounds, &windows, Some(front), &Parents::new());
        assert_eq!(
            summary(&sources),
            [
                ("chrome.exe", true, vec![1, 2]),
                ("music.exe", false, vec![])
            ]
        );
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
