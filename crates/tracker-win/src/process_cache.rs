//! Per-process exe info cache, keyed by `(pid, creation time)` (SPEC §2.2).
//!
//! Windows reuses pids, so a cached pid is only trusted while the process
//! behind it has the same creation time. Checking the creation time is a cheap
//! open + `GetProcessTimes`; the image path query only runs on a miss.
//!
//! The OS access is behind [`ProcessProbe`], so this logic is tested with a fake.

use tracker_base::flavour::{APP_EXE, APP_NAME};

use std::collections::HashMap;
use std::sync::Arc;

/// `exe_name` used when a process cannot be opened (elevated or protected).
pub const ELEVATED_EXE_NAME: &str = "<elevated>";

/// Default number of processes kept in the cache.
pub const DEFAULT_CAPACITY: usize = 64;

/// The exe behind a process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    /// Lowercase file name, e.g. `chrome.exe`.
    pub exe_name: String,
    /// Full image path; empty when unknown.
    pub exe_path: String,
    /// The process runs with an elevated token (or could not be inspected).
    pub elevated: bool,
    /// The exe's FileDescription ("Google Chrome"), if it has one. Shared,
    /// so passing it on each tick does not allocate.
    pub description: Option<Arc<str>>,
}

impl ProcessInfo {
    /// Builds the info from a full image path.
    pub fn from_path(path: &str, elevated: bool, description: Option<&str>) -> Self {
        let exe_name = exe_name_from_path(path);
        // A dev build is "Hourprint DEV", but its time is of the same app.
        let description = if exe_name == APP_EXE {
            Some(APP_NAME.to_owned())
        } else {
            description.and_then(clean_description)
        };
        Self {
            exe_name,
            exe_path: path.to_owned(),
            elevated,
            description: description.map(Arc::from),
        }
    }

    /// The placeholder for a process we may not inspect.
    pub fn elevated() -> Self {
        Self {
            exe_name: ELEVATED_EXE_NAME.to_owned(),
            exe_path: String::new(),
            elevated: true,
            description: None,
        }
    }
}

/// Longest display name kept from a FileDescription, in chars.
pub const MAX_DESCRIPTION_CHARS: usize = 80;

/// A FileDescription fit to show: trimmed, not empty, at most
/// [`MAX_DESCRIPTION_CHARS`]. Some exes carry junk or nothing there.
pub fn clean_description(raw: &str) -> Option<String> {
    // What follows the terminating NUL is not part of the string.
    let s = raw.split('\0').next().unwrap_or_default().trim();
    if s.is_empty() {
        return None;
    }
    Some(s.chars().take(MAX_DESCRIPTION_CHARS).collect())
}

/// Lowercase file name of a Windows path (`C:\X\Chrome.EXE` → `chrome.exe`).
pub fn exe_name_from_path(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}

/// Why a process could not be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    /// The process exists but we lack rights (elevated/protected).
    Denied,
    /// The process is gone (or the pid is invalid).
    Gone,
}

/// OS access needed by [`ProcessCache`].
pub trait ProcessProbe {
    /// An open process; closed on drop.
    type Handle;

    fn open(&mut self, pid: u32) -> Result<Self::Handle, OpenError>;
    /// Creation time in any stable unit (FILETIME ticks on Windows).
    fn creation_time(&mut self, handle: &Self::Handle) -> Option<u64>;
    /// The full image path.
    fn image_path(&mut self, handle: &Self::Handle) -> Option<String>;
    /// Whether the process token is elevated; `None` if it cannot be read.
    fn is_elevated(&mut self, handle: &Self::Handle) -> Option<bool>;
    /// The exe's FileDescription from its version resource, if any.
    fn description(&mut self, image_path: &str) -> Option<String>;
}

struct Entry {
    created: u64,
    info: ProcessInfo,
    last_used: u64,
}

/// Bounded LRU cache of [`ProcessInfo`] by pid, validated by creation time.
pub struct ProcessCache<P: ProcessProbe> {
    probe: P,
    entries: HashMap<u32, Entry>,
    capacity: usize,
    /// Logical time for LRU eviction.
    tick: u64,
    elevated: ProcessInfo,
}

impl<P: ProcessProbe> ProcessCache<P> {
    pub fn new(probe: P) -> Self {
        Self::with_capacity(probe, DEFAULT_CAPACITY)
    }

    pub fn with_capacity(probe: P, capacity: usize) -> Self {
        Self {
            probe,
            entries: HashMap::with_capacity(capacity),
            capacity: capacity.max(1),
            tick: 0,
            elevated: ProcessInfo::elevated(),
        }
    }

    /// Exe info for `pid`, or `None` if the process is gone.
    ///
    /// A process we may not open is reported as [`ELEVATED_EXE_NAME`] (still
    /// tracked) and is not cached, since its identity cannot be verified.
    /// Elevation is read with the image path, so once per process; a token
    /// that cannot be read counts as elevated (SPEC §2.2.1).
    pub fn get(&mut self, pid: u32) -> Option<&ProcessInfo> {
        self.tick += 1;
        let handle = match self.probe.open(pid) {
            Ok(h) => h,
            Err(OpenError::Denied) => return Some(&self.elevated),
            Err(OpenError::Gone) => return None,
        };
        let Some(created) = self.probe.creation_time(&handle) else {
            return Some(&self.elevated);
        };

        let hit = self.entries.get(&pid).is_some_and(|e| e.created == created);
        if !hit {
            let Some(path) = self.probe.image_path(&handle) else {
                return Some(&self.elevated);
            };
            let elevated = self.probe.is_elevated(&handle).unwrap_or(true);
            let description = self.probe.description(&path);
            if !self.entries.contains_key(&pid) && self.entries.len() >= self.capacity {
                self.evict_lru();
            }
            self.entries.insert(
                pid,
                Entry {
                    created,
                    info: ProcessInfo::from_path(&path, elevated, description.as_deref()),
                    last_used: 0,
                },
            );
        }

        let entry = self.entries.get_mut(&pid)?;
        entry.last_used = self.tick;
        Some(&entry.info)
    }

    /// Number of cached processes.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn evict_lru(&mut self) {
        if let Some(pid) = self
            .entries
            .iter()
            .min_by_key(|(_, e)| e.last_used)
            .map(|(pid, _)| *pid)
        {
            self.entries.remove(&pid);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake process table: pid → (creation time, path) or an open error.
    #[derive(Default)]
    struct FakeProbe {
        procs: HashMap<u32, Result<(u64, String), OpenError>>,
        image_queries: usize,
        /// Token elevation per pid; missing: not elevated.
        elevation: HashMap<u32, Option<bool>>,
        elevation_queries: usize,
        description_queries: usize,
    }

    impl FakeProbe {
        fn spawn(&mut self, pid: u32, created: u64, path: &str) {
            self.procs.insert(pid, Ok((created, path.to_owned())));
        }
    }

    impl ProcessProbe for FakeProbe {
        type Handle = (u32, u64, String);

        fn open(&mut self, pid: u32) -> Result<Self::Handle, OpenError> {
            match self.procs.get(&pid).cloned() {
                Some(Ok((created, path))) => Ok((pid, created, path)),
                Some(Err(e)) => Err(e),
                None => Err(OpenError::Gone),
            }
        }

        fn creation_time(&mut self, h: &Self::Handle) -> Option<u64> {
            Some(h.1)
        }

        fn image_path(&mut self, h: &Self::Handle) -> Option<String> {
            self.image_queries += 1;
            Some(h.2.clone())
        }

        fn is_elevated(&mut self, h: &Self::Handle) -> Option<bool> {
            self.elevation_queries += 1;
            self.elevation.get(&h.0).copied().unwrap_or(Some(false))
        }

        fn description(&mut self, image_path: &str) -> Option<String> {
            self.description_queries += 1;
            image_path
                .ends_with("Chrome.exe")
                .then(|| "  Google Chrome ".to_owned())
        }
    }

    fn cache() -> ProcessCache<FakeProbe> {
        ProcessCache::with_capacity(FakeProbe::default(), 3)
    }

    fn name(c: &mut ProcessCache<FakeProbe>, pid: u32) -> Option<String> {
        c.get(pid).map(|i| i.exe_name.clone())
    }

    #[test]
    fn same_process_is_queried_once() {
        let mut c = cache();
        c.probe.spawn(10, 100, r"C:\Apps\Chrome.exe");
        for _ in 0..5 {
            assert_eq!(name(&mut c, 10).as_deref(), Some("chrome.exe"));
        }
        assert_eq!(c.probe.image_queries, 1);
        assert_eq!(c.probe.description_queries, 1);
        assert_eq!(
            c.get(10).map(|i| i.exe_path.as_str()),
            Some(r"C:\Apps\Chrome.exe")
        );
    }

    #[test]
    fn description_is_cleaned_and_kept_with_the_process() {
        let mut c = cache();
        c.probe.spawn(10, 100, r"C:\Apps\Chrome.exe");
        c.probe.spawn(11, 100, r"C:\Apps\tool.exe");
        assert_eq!(
            c.get(10).and_then(|i| i.description.as_deref()),
            Some("Google Chrome")
        );
        assert_eq!(c.get(11).and_then(|i| i.description.clone()), None);
    }

    #[test]
    fn clean_description_drops_empty_and_cuts_long_values() {
        assert_eq!(clean_description(" \0 "), None);
        assert_eq!(clean_description("Steam\0").as_deref(), Some("Steam"));
        assert_eq!(
            clean_description("Player\0\u{8}FileV").as_deref(),
            Some("Player")
        );
        let long = "x".repeat(200);
        assert_eq!(
            clean_description(&long).map(|d| d.chars().count()),
            Some(MAX_DESCRIPTION_CHARS)
        );
    }

    #[test]
    fn reused_pid_with_new_creation_time_is_requeried() {
        let mut c = cache();
        c.probe.spawn(10, 100, r"C:\a\chrome.exe");
        assert_eq!(name(&mut c, 10).as_deref(), Some("chrome.exe"));

        // chrome exits, and the pid is reused by another process.
        c.probe.spawn(10, 200, r"C:\b\notepad.exe");
        assert_eq!(name(&mut c, 10).as_deref(), Some("notepad.exe"));
        assert_eq!(c.probe.image_queries, 2);
        assert_eq!(c.len(), 1);

        assert_eq!(name(&mut c, 10).as_deref(), Some("notepad.exe"));
        assert_eq!(c.probe.image_queries, 2);
    }

    #[test]
    fn exited_process_is_gone() {
        let mut c = cache();
        c.probe.spawn(10, 100, r"C:\a\x.exe");
        assert!(c.get(10).is_some());
        c.probe.procs.remove(&10);
        assert_eq!(c.get(10), None);
    }

    #[test]
    fn denied_process_is_elevated_and_not_cached() {
        let mut c = cache();
        c.probe.procs.insert(7, Err(OpenError::Denied));
        assert_eq!(name(&mut c, 7).as_deref(), Some(ELEVATED_EXE_NAME));
        assert_eq!(c.get(7).map(|i| i.exe_path.as_str()), Some(""));
        assert!(c.is_empty());

        // Once the process can be opened (e.g. pid reused), it is identified.
        c.probe.spawn(7, 1, r"C:\x\Game.exe");
        assert_eq!(name(&mut c, 7).as_deref(), Some("game.exe"));
    }

    fn elevated(c: &mut ProcessCache<FakeProbe>, pid: u32) -> Option<bool> {
        c.get(pid).map(|i| i.elevated)
    }

    #[test]
    fn elevation_is_read_once_per_process() {
        let mut c = cache();
        c.probe.spawn(10, 100, r"C:\Windows\System32\cmd.exe");
        c.probe.elevation.insert(10, Some(true));
        c.probe.spawn(11, 100, r"C:\x\notepad.exe");
        for _ in 0..3 {
            assert_eq!(elevated(&mut c, 10), Some(true));
            assert_eq!(elevated(&mut c, 11), Some(false));
        }
        assert_eq!(c.probe.elevation_queries, 2, "cached with the exe info");

        // The pid is reused by a non-elevated process: read again.
        c.probe.spawn(10, 200, r"C:\x\calc.exe");
        c.probe.elevation.insert(10, Some(false));
        assert_eq!(elevated(&mut c, 10), Some(false));
        assert_eq!(c.probe.elevation_queries, 3);
    }

    #[test]
    fn unreadable_token_and_denied_open_count_as_elevated() {
        let mut c = cache();
        c.probe.spawn(10, 100, r"C:\x\svc.exe");
        c.probe.elevation.insert(10, None);
        assert_eq!(elevated(&mut c, 10), Some(true));
        c.probe.procs.insert(7, Err(OpenError::Denied));
        assert_eq!(elevated(&mut c, 7), Some(true));
    }

    #[test]
    fn least_recently_used_is_evicted_at_capacity() {
        let mut c = cache();
        for pid in 1..=4 {
            c.probe
                .spawn(pid, u64::from(pid), &format!(r"C:\p{pid}.exe"));
        }
        name(&mut c, 1);
        name(&mut c, 2);
        name(&mut c, 3);
        name(&mut c, 1); // 2 is now the least recently used
        name(&mut c, 4);
        assert_eq!(c.len(), 3);
        assert!(!c.entries.contains_key(&2));
        assert!(c.entries.contains_key(&1));

        let before = c.probe.image_queries;
        name(&mut c, 1);
        assert_eq!(c.probe.image_queries, before, "1 stayed cached");
    }

    #[test]
    fn the_app_itself_has_one_name_in_every_flavour() {
        let of = |path, said| ProcessInfo::from_path(path, false, Some(said)).description;
        assert_eq!(
            of(r"C:\dev\Hourprint.exe", "Hourprint DEV").as_deref(),
            Some("Hourprint")
        );
        assert_eq!(of(r"C:\x\a.exe", "Any DEV").as_deref(), Some("Any DEV"));
    }

    #[test]
    fn exe_name_is_lowercase_file_name() {
        assert_eq!(
            exe_name_from_path(r"C:\Program Files\App\App.EXE"),
            "app.exe"
        );
        assert_eq!(exe_name_from_path("c:/x/y.exe"), "y.exe");
        assert_eq!(exe_name_from_path("Bare.exe"), "bare.exe");
        assert_eq!(exe_name_from_path(""), "");
    }
}
