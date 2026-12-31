//! Audible processes from Core Audio (SPEC §2.2, §2.4): the sessions of the
//! default render endpoint and their peak meters. Microphone use: active
//! sessions on the default capture endpoints.

use std::time::Duration;

use tracker_base::model::WindowInfo;
use tracker_base::modules::{ModuleId, ModuleSet};
use tracker_signals::audio::{Focused, Hearing, ParentCache, Parents, Sound, same_family};
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eCommunications,
    eConsole, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::core::{Interface, Result};

use super::audio_endpoint::Endpoint;
use super::process::ProcessResolver;

/// How often the sessions are listed again.
const SESSIONS_MS: u64 = 2000;

/// What is listened to this tick: the Sound and the Microphone modules are
/// separate, and what is off makes no call to Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listen {
    /// The sessions that play, with their meters.
    pub sound: bool,
    /// Whether an app records.
    pub mic: bool,
}

impl Listen {
    pub fn of(modules: ModuleSet) -> Self {
        Self {
            sound: modules.contains(ModuleId::Sound),
            mic: modules.contains(ModuleId::Microphone),
        }
    }

    pub const fn any(self) -> bool {
        self.sound || self.mic
    }
}

/// COM for the calling thread; uninitialized on drop.
struct ComGuard;

impl ComGuard {
    fn new() -> Result<Self> {
        // SAFETY: no reserved pointer; balanced by `CoUninitialize` in drop,
        // on the same thread (the sources are not `Send`: they hold COM
        // pointers).
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        // SAFETY: balances the successful `CoInitializeEx` in `new`.
        unsafe { CoUninitialize() };
    }
}

/// One render session of a process.
struct RenderSession {
    pid: u32,
    /// Empty when unknown.
    exe_path: String,
    meter: IAudioMeterInformation,
}

/// The audio signals. Create and use it on one thread.
pub struct AudioSessions {
    render: Endpoint,
    /// The default microphone and the default one for calls (usually the
    /// same device).
    capture: [Endpoint; 2],
    /// The processes that record now, with their paths (empty if unknown).
    recording: Vec<(u32, String)>,
    sessions: Vec<RenderSession>,
    hearing: Hearing,
    parents: ParentCache,
    processes: ProcessResolver,
    /// Monotonic time of the next listing.
    next_sessions: u64,
    /// The last listing failed (logged once per outage).
    failed: bool,
    devices: IMMDeviceEnumerator,
    /// Last field: dropped after every COM pointer above.
    _com: ComGuard,
}

impl AudioSessions {
    pub fn new() -> Result<Self> {
        let com = ComGuard::new()?;
        // SAFETY: COM is initialized on this thread; no outer object.
        let devices = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
        Ok(Self {
            render: Endpoint::new(eRender, eConsole),
            capture: [
                Endpoint::new(eCapture, eConsole),
                Endpoint::new(eCapture, eCommunications),
            ],
            recording: Vec::new(),
            sessions: Vec::new(),
            hearing: Hearing::default(),
            parents: ParentCache::default(),
            processes: ProcessResolver::win32(),
            next_sessions: 0,
            failed: false,
            devices,
            _com: com,
        })
    }

    /// Reads the meters, listing the sessions again every [`SESSIONS_MS`].
    /// Call once per tick. What is not `listen`ed to is let go of, and asked
    /// for again as soon as it is wanted.
    pub fn update(&mut self, mono_ms: u64, listen: Listen) {
        if !listen.sound {
            self.release_render();
        }
        if !listen.mic {
            self.release_capture();
        }
        if mono_ms >= self.next_sessions {
            self.next_sessions = mono_ms.saturating_add(SESSIONS_MS);
            self.hearing.prune(mono_ms);
            if listen.sound {
                self.list_sessions();
            }
            self.recording = if listen.mic {
                self.read_mic()
            } else {
                Vec::new()
            };
        }
        for s in &self.sessions {
            // SAFETY: COM call on a live interface. A dead session reports
            // an error or 0 until the next listing drops it.
            let peak = unsafe { s.meter.GetPeakValue() }.unwrap_or(0.0);
            self.hearing.note(s.pid, peak, mono_ms);
        }
    }

    fn release_render(&mut self) {
        if self.sessions.is_empty() && self.render.current.is_none() {
            return;
        }
        self.sessions.clear();
        self.render.current = None;
        self.next_sessions = 0;
    }

    fn release_capture(&mut self) {
        self.recording.clear();
        if self.capture.iter().any(|c| c.current.is_some()) {
            self.capture.iter_mut().for_each(|c| c.current = None);
            self.next_sessions = 0;
        }
    }

    fn list_sessions(&mut self) {
        self.sessions.clear();
        match self.render.sessions(&self.devices) {
            Ok(list) => {
                self.failed = false;
                for s in list {
                    // SAFETY: COM calls on a live interface.
                    let (system, pid) =
                        unsafe { (s.IsSystemSoundsSession() == S_OK, s.GetProcessId()) };
                    let (false, Ok(pid), Ok(meter)) = (system, pid, s.cast()) else {
                        continue;
                    };
                    let exe_path = self
                        .processes
                        .get(pid)
                        .map(|p| p.exe_path.clone())
                        .unwrap_or_default();
                    self.sessions.push(RenderSession {
                        pid,
                        exe_path,
                        meter,
                    });
                }
            }
            Err(e) => {
                // E.g. no output device: no audio signal until there is one.
                self.render.current = None;
                if !self.failed {
                    self.failed = true;
                    tracing::info!(error = %e, "no audio sessions");
                }
            }
        }
    }

    /// Whether some app is recording, as of the last listing.
    pub fn mic_active(&self) -> bool {
        !self.recording.is_empty()
    }

    /// Whether the process family of `window` records: the call is its own.
    pub fn records(&mut self, window: &WindowInfo, mono_ms: u64) -> bool {
        let pids = self.recording.iter().map(|(pid, _)| *pid);
        let parents = self.parents.get(pids, mono_ms, parent_pids);
        let focused = focused(window);
        self.recording
            .iter()
            .any(|(pid, path)| same_family(focused, *pid, path, parents))
    }

    fn read_mic(&mut self) -> Vec<(u32, String)> {
        let mut found = Vec::new();
        for endpoint in &mut self.capture {
            // No microphone is normal: no signal, nothing logged.
            let Ok(list) = endpoint.sessions(&self.devices) else {
                continue;
            };
            for s in list {
                // SAFETY: COM calls on a live interface.
                let (state, pid) = unsafe { (s.GetState(), s.GetProcessId()) };
                if !state.is_ok_and(|st| st == AudioSessionStateActive) {
                    continue;
                }
                // A session of no one process still says that someone records.
                let pid = pid.unwrap_or_default();
                let path = self.processes.get(pid).map(|p| p.exe_path.clone());
                found.push((pid, path.unwrap_or_default()));
            }
        }
        found
    }

    /// Whether any process is audible.
    pub fn any_audible(&self, mono_ms: u64) -> bool {
        self.sessions
            .iter()
            .any(|s| self.hearing.is_audible(s.pid, mono_ms))
    }

    /// The audible processes, each once.
    pub fn sounds(&mut self, mono_ms: u64) -> Vec<Sound> {
        let mut out: Vec<Sound> = Vec::new();
        for s in &self.sessions {
            if !self.hearing.is_audible(s.pid, mono_ms) || out.iter().any(|o| o.pid == s.pid) {
                continue;
            }
            if let Some(p) = self.processes.get(s.pid) {
                out.push(Sound {
                    pid: s.pid,
                    exe_name: p.exe_name.clone(),
                    exe_path: p.exe_path.clone(),
                    description: p.description.clone(),
                });
            }
        }
        out
    }

    /// Child → parent pids, for the audible processes.
    pub fn parents(&mut self, mono_ms: u64) -> &Parents {
        let pids = self.sessions.iter().map(|s| s.pid);
        let audible = pids.filter(|&pid| self.hearing.is_audible(pid, mono_ms));
        self.parents.get(audible, mono_ms, parent_pids)
    }

    /// Whether the process family of `window` is audible (SPEC §2.4).
    pub fn is_audible(&mut self, window: &WindowInfo, mono_ms: u64) -> bool {
        if !self.any_audible(mono_ms) {
            return false;
        }
        let audible = |s: &&RenderSession| self.hearing.is_audible(s.pid, mono_ms);
        let pids = self.sessions.iter().filter(audible).map(|s| s.pid);
        let parents = self.parents.get(pids, mono_ms, parent_pids);
        let focused = focused(window);
        self.sessions
            .iter()
            .filter(audible)
            .any(|s| same_family(focused, s.pid, &s.exe_path, parents))
    }
}

/// The process of `window` for family matching.
pub fn focused(window: &WindowInfo) -> Focused<'_> {
    Focused {
        pid: window.pid,
        exe_name: &window.exe_name,
        exe_path: &window.exe_path,
    }
}

/// Every process's parent; empty if the snapshot fails.
fn parent_pids() -> Parents {
    let mut parents = Parents::new();
    // SAFETY: plain FFI call; the handle is closed below.
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return parents;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: u32::try_from(size_of::<PROCESSENTRY32W>()).unwrap_or(0),
        ..Default::default()
    };
    // SAFETY: `snapshot` is open; `entry` is valid with `dwSize` set.
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) };
    while more.is_ok() {
        parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot, &mut entry) };
    }
    // SAFETY: the handle is open and closed exactly once.
    let _ = unsafe { CloseHandle(snapshot) };
    parents
}

/// The audio signals, created on first use and retried if COM or the audio
/// service is not there yet.
#[derive(Default)]
pub struct AudioSource {
    sessions: Option<AudioSessions>,
    next_try: u64,
}

impl AudioSource {
    /// Whether COM and the sessions are held: false while nothing is
    /// listened to.
    #[cfg(test)]
    pub fn is_open(&self) -> bool {
        self.sessions.is_some()
    }

    /// How long to wait before trying to start again.
    const RETRY: Duration = Duration::from_secs(60);

    /// Reads the audio signals for this tick; `None` while unavailable, and
    /// while nothing is listened to: then COM is let go of too.
    pub fn update(&mut self, mono_ms: u64, listen: Listen) -> Option<&mut AudioSessions> {
        if !listen.any() {
            self.sessions = None;
            self.next_try = 0;
            return None;
        }
        if self.sessions.is_none() && mono_ms >= self.next_try {
            match AudioSessions::new() {
                Ok(s) => self.sessions = Some(s),
                Err(e) => {
                    tracing::warn!(error = %e, "audio source unavailable");
                    let retry = u64::try_from(Self::RETRY.as_millis()).unwrap_or(u64::MAX);
                    self.next_try = mono_ms.saturating_add(retry);
                }
            }
        }
        let s = self.sessions.as_mut()?;
        s.update(mono_ms, listen);
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_snapshot_knows_this_process() {
        assert!(parent_pids().contains_key(&std::process::id()));
    }

    /// Prints the render sessions and the cost of a tick for 5 s:
    /// `cargo test -p tracker-win -- --ignored --nocapture audio_smoke`
    #[test]
    #[ignore = "needs an audio device"]
    fn audio_smoke() {
        let mut a = AudioSessions::new().expect("audio");
        for mono in (0..5000).step_by(1000) {
            let t = std::time::Instant::now();
            a.update(
                mono,
                Listen {
                    sound: true,
                    mic: true,
                },
            );
            println!("tick {mono}: {:?}", t.elapsed());
            for s in &a.sessions {
                println!(
                    "  pid {} audible {} {}",
                    s.pid,
                    a.hearing.is_audible(s.pid, mono),
                    s.exe_path
                );
            }
            std::thread::sleep(Duration::from_millis(1000));
        }
    }
}
