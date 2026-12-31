//! System-events source (SPEC §2.2): lock/unlock, sleep/resume, console or
//! remote disconnect/connect, and log off / shut down.
//!
//! A hidden top-level window on its own thread with its own message loop.
//! It is never shown. It is not a message-only window (`HWND_MESSAGE`):
//! those do not receive the broadcast `WM_POWERBROADCAST` and
//! `WM_QUERYENDSESSION` / `WM_ENDSESSION` messages.
//!
//! On `WM_ENDSESSION` the window procedure blocks until the collector has
//! written the open segment ([`SystemEventSink::flush`]): Windows may end the
//! process as soon as the message returns.
//!
//! The same window receives keyboard/mouse Raw Input (SPEC §2.2.1) and
//! records physical input in a shared [`PhysicalInput`].

use std::ffi::c_void;
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tracker_base::error::{Error, Result};
use tracker_base::model::SystemEventKind;
use tracker_base::source::SystemEventSink;
use tracker_signals::input::PhysicalInput;
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW,
    PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, PostMessageW, PostQuitMessage,
    RegisterClassExW, SetWindowLongPtrW, WINDOW_STYLE, WM_CLOSE, WM_DESTROY, WM_ENDSESSION,
    WM_INPUT, WM_NCDESTROY, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE,
    WNDCLASSEXW, WS_EX_TOOLWINDOW, WTS_CONSOLE_CONNECT, WTS_CONSOLE_DISCONNECT, WTS_REMOTE_CONNECT,
    WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
};
use windows::core::{PCWSTR, w};

use super::idle::last_input;
use super::pump::pump_messages;
use super::raw_input::{self, WM_REREGISTER_RAW_INPUT};

/// Window class of the hidden events window.
const CLASS_NAME: PCWSTR = w!("ActivityTrackerSystemEvents");

/// How long `WM_ENDSESSION` waits for the collector's flush. Windows shows
/// "this app is preventing shutdown" after about 5 s.
const END_SESSION_FLUSH_TIMEOUT: Duration = Duration::from_secs(4);

/// `WM_WTSSESSION_CHANGE` code → event. Codes not about this session's
/// presence (logon, remote control, ...) map to `None`.
pub fn session_event(code: u32) -> Option<SystemEventKind> {
    match code {
        WTS_SESSION_LOCK => Some(SystemEventKind::Lock),
        WTS_SESSION_UNLOCK => Some(SystemEventKind::Unlock),
        WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => Some(SystemEventKind::Disconnect),
        WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => Some(SystemEventKind::Connect),
        _ => None,
    }
}

/// `WM_POWERBROADCAST` code → event. Both resume codes map to `Resume`
/// (`PBT_APMRESUMESUSPEND` follows `PBT_APMRESUMEAUTOMATIC` when a user is
/// present; the second one is a no-op for the collector).
pub fn power_event(code: u32) -> Option<SystemEventKind> {
    match code {
        PBT_APMSUSPEND => Some(SystemEventKind::Suspend),
        PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => Some(SystemEventKind::Resume),
        _ => None,
    }
}

/// State the window procedure reaches through `GWLP_USERDATA`.
struct WindowContext {
    sink: Box<dyn SystemEventSink>,
    input: Arc<PhysicalInput>,
}

/// The running events thread. Stops it on drop.
#[derive(Debug)]
pub struct SystemEventsThread {
    /// The window, as an integer so the handle can cross threads.
    hwnd: isize,
    thread: Option<JoinHandle<()>>,
}

impl SystemEventsThread {
    /// Creates the window on a new thread and starts its message loop.
    /// Returns once the window exists and is registered for notifications
    /// and Raw Input (a Raw Input failure leaves `input` not live).
    pub fn spawn(sink: impl SystemEventSink + 'static, input: Arc<PhysicalInput>) -> Result<Self> {
        let sink = Box::new(sink);
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<isize>>(1);
        let thread = thread::Builder::new()
            .name("tracker-system-events".into())
            .spawn(move || run(sink, input, &ready_tx))
            .map_err(|e| Error::Invariant(format!("cannot spawn tracker thread: {e}")))?;
        let hwnd = match ready_rx.recv() {
            Ok(Ok(hwnd)) => hwnd,
            Ok(Err(e)) => {
                let _ = thread.join();
                return Err(e);
            }
            Err(_) => {
                let _ = thread.join();
                return Err(Error::Invariant("system events thread exited early".into()));
            }
        };
        tracing::info!("system events started");
        Ok(Self {
            hwnd,
            thread: Some(thread),
        })
    }

    /// Destroys the window and waits for the thread to exit.
    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        let Some(thread) = self.thread.take() else {
            return;
        };
        // SAFETY: posting to a window that may already be destroyed is
        // harmless; the call then fails and the thread has already exited.
        let posted = unsafe {
            PostMessageW(
                Some(HWND(self.hwnd as *mut c_void)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            )
        };
        if let Err(e) = posted {
            tracing::debug!(code = e.code().0, "events window already gone");
        }
        if thread.join().is_err() {
            tracing::error!("system events thread panicked");
        }
    }
}

impl Drop for SystemEventsThread {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn os_error(api: &'static str, e: &windows::core::Error) -> Error {
    Error::Os {
        api,
        code: e.code().0,
    }
}

/// Thread body: create the window, report it, pump messages, clean up.
fn run(
    sink: Box<dyn SystemEventSink>,
    input: Arc<PhysicalInput>,
    ready_tx: &mpsc::SyncSender<Result<isize>>,
) {
    let hwnd = match create_window() {
        Ok(h) => h,
        Err(e) => {
            let _ = ready_tx.send(Err(e));
            return;
        }
    };
    register_raw_input(hwnd, sink.as_ref(), &input);
    let ctx = Box::into_raw(Box::new(WindowContext { sink, input }));
    // SAFETY: `hwnd` is our live window on this thread; `ctx` stays valid
    // until after the message loop ends, when the window no longer exists.
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx as isize) };

    // SAFETY: `hwnd` is a valid window owned by this thread.
    if let Err(e) = unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) } {
        // Power and end-session events still arrive; only lock is missed.
        tracing::error!(code = e.code().0, "session notifications unavailable");
    }
    let _ = ready_tx.send(Ok(hwnd.0 as isize));

    pump_messages();

    // SAFETY: the window is destroyed (WM_QUIT is posted from WM_DESTROY)
    // and WM_NCDESTROY cleared GWLP_USERDATA, so nothing else holds `ctx`.
    let ctx = unsafe { Box::from_raw(ctx) };
    // No window, no Raw Input: the sampler falls back.
    ctx.input.set_lost();
    drop(ctx);
    tracing::info!("system events stopped");
}

/// Registers Raw Input to `hwnd`; on success seeds the last physical input
/// with the `GetLastInputInfo` time and marks it live.
fn register_raw_input(hwnd: HWND, sink: &dyn SystemEventSink, input: &PhysicalInput) {
    match raw_input::register(hwnd) {
        Ok(()) => {
            if input.last_ms_raw().is_none() {
                let now = sink.now_ms();
                input.record(last_input(now).map_or(now, |r| r.wall_ms));
            }
            input.set_live(hwnd.0 as isize);
            tracing::info!("raw input registered");
        }
        Err(e) => {
            input.set_lost();
            tracing::warn!(error = %e, "raw input unavailable; idle falls back to GetLastInputInfo");
        }
    }
}

fn create_window() -> Result<HWND> {
    // SAFETY: `None` asks for the handle of the current executable.
    let module = unsafe { GetModuleHandleW(None) }.map_err(|e| os_error("GetModuleHandleW", &e))?;
    let class = WNDCLASSEXW {
        cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).unwrap_or(u32::MAX),
        lpfnWndProc: Some(wnd_proc),
        hInstance: module.into(),
        lpszClassName: CLASS_NAME,
        ..Default::default()
    };
    // SAFETY: `class` is fully initialized and its strings are static.
    if unsafe { RegisterClassExW(&raw const class) } == 0 {
        // SAFETY: no arguments; reads this thread's last error.
        let err = unsafe { GetLastError() };
        // Registered by an earlier events thread in this process: reuse it.
        if err != ERROR_CLASS_ALREADY_EXISTS {
            return Err(Error::Os {
                api: "RegisterClassExW",
                code: err.to_hresult().0,
            });
        }
    }
    // SAFETY: the class is registered with `wnd_proc`; a hidden top-level
    // window with no parent, menu or create parameter.
    unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS_NAME,
            w!("Activity Tracker system events"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        )
    }
    .map_err(|e| os_error("CreateWindowExW", &e))
}

/// Handles the notifications; everything else goes to `DefWindowProcW`.
///
/// Must not panic: unwinding out of an `extern "system"` function aborts.
extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if let Some(done) = on_lifecycle(hwnd, msg) {
        return done;
    }
    // SAFETY: GWLP_USERDATA is 0 or the `WindowContext` set by `run`, which
    // outlives the window (it is freed after the message loop ends).
    let ctx = unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowContext).as_ref() };
    if let Some(done) = ctx.and_then(|ctx| on_notification(ctx, hwnd, msg, wparam, lparam)) {
        return done;
    }
    // SAFETY: forwarding the unmodified message to the default procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// The messages about the window itself; `None`: not one of them, or one that
/// the default procedure must see too.
fn on_lifecycle(hwnd: HWND, msg: u32) -> Option<LRESULT> {
    match msg {
        WM_DESTROY => {
            // SAFETY: `hwnd` is the window being destroyed; unregistering a
            // window that was never registered just fails.
            let _ = unsafe { WTSUnRegisterSessionNotification(hwnd) };
            // Only if still ours: another component may have taken it over.
            if raw_input::is_registered_to(hwnd.0 as isize) {
                raw_input::unregister();
            }
            // SAFETY: no pointers; posts WM_QUIT to this thread's queue.
            unsafe { PostQuitMessage(0) };
            Some(LRESULT(0))
        }
        WM_NCDESTROY => {
            // SAFETY: last message for `hwnd`; the context is freed by `run`.
            unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
            None
        }
        WM_CLOSE => {
            // SAFETY: called on the window's own thread.
            if let Err(e) = unsafe { DestroyWindow(hwnd) } {
                tracing::error!(code = e.code().0, "cannot destroy events window");
            }
            Some(LRESULT(0))
        }
        _ => None,
    }
}

/// The notifications the tracker listens to; `None`: not for us.
fn on_notification(
    ctx: &WindowContext,
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    // The notification codes are small integers; truncation is intended.
    let code = wparam.0 as u32;
    match msg {
        WM_WTSSESSION_CHANGE => {
            session_event(code).into_iter().for_each(|k| send(ctx, k));
            Some(LRESULT(0))
        }
        WM_POWERBROADCAST => {
            power_event(code).into_iter().for_each(|k| send(ctx, k));
            Some(LRESULT(1))
        }
        WM_INPUT => {
            on_raw_input(ctx, lparam);
            // Not handled: DefWindowProcW must see WM_INPUT for cleanup.
            None
        }
        WM_REREGISTER_RAW_INPUT => {
            register_raw_input(hwnd, ctx.sink.as_ref(), &ctx.input);
            Some(LRESULT(0))
        }
        // Never block log off or shut down.
        WM_QUERYENDSESSION => Some(LRESULT(1)),
        WM_ENDSESSION => {
            // wParam FALSE: the session end was cancelled.
            if wparam.0 != 0 {
                on_end_session(ctx);
            }
            Some(LRESULT(0))
        }
        _ => None,
    }
}

fn on_raw_input(ctx: &WindowContext, lparam: LPARAM) {
    match raw_input::is_physical(lparam.0) {
        Some(true) => ctx.input.record(ctx.sink.now_ms()),
        Some(false) => ctx.input.record_injected(),
        None => {}
    }
}

fn on_end_session(ctx: &WindowContext) {
    send(ctx, SystemEventKind::EndSession);
    if ctx.sink.flush(END_SESSION_FLUSH_TIMEOUT) {
        tracing::info!("flushed for end of session");
    } else {
        tracing::error!("end-of-session flush timed out");
    }
}

fn send(ctx: &WindowContext, kind: SystemEventKind) {
    if !ctx.sink.send(kind) {
        tracing::warn!(event = ?kind, "collector gone; system event dropped");
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use tracker_base::model::{Clock, SystemClock};

    use super::*;
    use crate::pump::INPUT_REST_MS;

    /// Raw Input registration is per process: windows created by tests that
    /// run in parallel would take it from each other.
    static WINDOWS: Mutex<()> = Mutex::new(());

    fn one_window_at_a_time() -> std::sync::MutexGuard<'static, ()> {
        WINDOWS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn input() -> Arc<PhysicalInput> {
        Arc::new(PhysicalInput::new())
    }

    #[test]
    fn session_codes_map_to_events() {
        assert_eq!(session_event(WTS_SESSION_LOCK), Some(SystemEventKind::Lock));
        assert_eq!(
            session_event(WTS_SESSION_UNLOCK),
            Some(SystemEventKind::Unlock)
        );
        for code in [WTS_CONSOLE_DISCONNECT, WTS_REMOTE_DISCONNECT] {
            assert_eq!(session_event(code), Some(SystemEventKind::Disconnect));
        }
        for code in [WTS_CONSOLE_CONNECT, WTS_REMOTE_CONNECT] {
            assert_eq!(session_event(code), Some(SystemEventKind::Connect));
        }
        assert_eq!(session_event(5), None, "WTS_SESSION_LOGON");
    }

    #[test]
    fn power_codes_map_to_events() {
        assert_eq!(power_event(PBT_APMSUSPEND), Some(SystemEventKind::Suspend));
        assert_eq!(
            power_event(PBT_APMRESUMEAUTOMATIC),
            Some(SystemEventKind::Resume)
        );
        assert_eq!(
            power_event(PBT_APMRESUMESUSPEND),
            Some(SystemEventKind::Resume)
        );
        assert_eq!(power_event(10), None, "PBT_APMPOWERSTATUSCHANGE");
    }

    /// What reached the engine.
    #[derive(Debug, PartialEq, Eq)]
    enum Got {
        Event(SystemEventKind),
        Flush,
    }

    /// Plays the engine: passes everything on and confirms each flush.
    struct FakeSink(mpsc::Sender<Got>);

    impl SystemEventSink for FakeSink {
        fn now_ms(&self) -> i64 {
            SystemClock::new().now_ms()
        }

        fn send(&self, kind: SystemEventKind) -> bool {
            self.0.send(Got::Event(kind)).is_ok()
        }

        fn flush(&self, _timeout: Duration) -> bool {
            self.0.send(Got::Flush).is_ok()
        }
    }

    fn sink() -> (FakeSink, mpsc::Receiver<Got>) {
        let (tx, rx) = mpsc::channel();
        (FakeSink(tx), rx)
    }

    #[test]
    fn window_starts_and_stops_twice() {
        let _guard = one_window_at_a_time();
        // Twice: the second thread reuses the registered class.
        for _ in 0..2 {
            let (sink, rx) = sink();
            let events = SystemEventsThread::spawn(sink, input()).expect("spawn");
            events.stop();
            // The thread dropped its sink: the channel is closed and empty.
            assert!(rx.recv().is_err());
        }
    }

    /// Task P.7: while the thread rests after input, a lock or a shutdown
    /// is still handled at once.
    #[test]
    fn other_messages_end_the_rest_after_input() {
        let _guard = one_window_at_a_time();
        let (sink, rx) = sink();
        let events = SystemEventsThread::spawn(sink, input()).expect("spawn");
        let post = |msg, wparam: u32| {
            let hwnd = Some(HWND(events.hwnd as *mut c_void));
            // SAFETY: posts to a live window of this process; a WM_INPUT
            // without a handle is read as "no input".
            unsafe { PostMessageW(hwnd, msg, WPARAM(wparam as usize), LPARAM(0)) }.expect("post");
        };
        let half_rest = Duration::from_millis(u64::from(INPUT_REST_MS) / 2);
        for (code, kind) in [
            (WTS_SESSION_LOCK, SystemEventKind::Lock),
            (WTS_SESSION_UNLOCK, SystemEventKind::Unlock),
        ] {
            post(WM_INPUT, 0);
            thread::sleep(Duration::from_millis(20)); // it rests now
            post(WM_WTSSESSION_CHANGE, code);
            assert_eq!(rx.recv_timeout(half_rest), Ok(Got::Event(kind)));
        }
        events.stop();
    }

    #[test]
    fn end_session_message_sends_the_event_and_waits_for_the_flush() {
        let _guard = one_window_at_a_time();
        let (sink, rx) = sink();
        let events = SystemEventsThread::spawn(sink, input()).expect("spawn");
        let hwnd = HWND(events.hwnd as *mut c_void);
        // SAFETY: a live window of this process; SendMessageW blocks until
        // the window procedure (on the events thread) has returned.
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                hwnd,
                WM_POWERBROADCAST,
                Some(WPARAM(PBT_APMSUSPEND as usize)),
                Some(LPARAM(0)),
            );
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                hwnd,
                WM_ENDSESSION,
                Some(WPARAM(1)),
                Some(LPARAM(0)),
            );
        }
        events.stop();
        assert_eq!(
            rx.iter().collect::<Vec<_>>(),
            [
                Got::Event(SystemEventKind::Suspend),
                Got::Event(SystemEventKind::EndSession),
                Got::Flush,
            ]
        );
    }

    #[test]
    fn raw_input_is_registered_seeded_and_removed_on_stop() {
        let _guard = one_window_at_a_time();
        let (sink, _rx) = sink();
        let input = input();
        let events = SystemEventsThread::spawn(sink, Arc::clone(&input)).expect("spawn");
        assert!(input.is_live());
        assert_eq!(input.target(), events.hwnd);
        assert!(raw_input::is_registered_to(events.hwnd));
        assert!(input.last_ms().is_some(), "seeded from GetLastInputInfo");
        let hwnd = events.hwnd;
        events.stop();
        assert!(!input.is_live());
        assert!(!raw_input::is_registered_to(hwnd));
    }

    #[test]
    fn reregister_message_restores_a_replaced_registration() {
        let _guard = one_window_at_a_time();
        let (sink, _rx) = sink();
        let input = input();
        let events = SystemEventsThread::spawn(sink, Arc::clone(&input)).expect("spawn");
        let seeded = input.last_ms_raw();
        raw_input::unregister(); // as another component replacing it would
        assert!(!raw_input::is_registered_to(events.hwnd));
        // SAFETY: a live window of this process; SendMessageW blocks until
        // the window procedure has handled the message.
        unsafe {
            windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                HWND(events.hwnd as *mut c_void),
                WM_REREGISTER_RAW_INPUT,
                None,
                None,
            );
        }
        assert!(raw_input::is_registered_to(events.hwnd));
        assert!(input.is_live());
        assert!(
            input.last_ms_raw() >= seeded,
            "re-registering keeps the recorded time"
        );
        events.stop();
    }

    /// Waits up to 15 s for physical keyboard/mouse input. Run with
    /// `cargo test -p tracker-win -- --ignored --nocapture physical_input_smoke`
    /// and move the mouse.
    #[test]
    #[ignore = "needs an interactive desktop and a person moving the mouse"]
    fn physical_input_smoke() {
        let _guard = one_window_at_a_time();
        let (sink, _rx) = sink();
        let input = input();
        let events = SystemEventsThread::spawn(sink, Arc::clone(&input)).expect("spawn");
        let start = input.last_ms().expect("live and seeded");
        println!("move the mouse or press a key...");
        let got = (0..150).any(|_| {
            thread::sleep(Duration::from_millis(100));
            input.last_ms().is_some_and(|t| t > start)
        });
        events.stop();
        assert!(got, "no physical input received");
        println!("physical input received");
    }
}
