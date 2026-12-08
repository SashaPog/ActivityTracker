//! System-events source (SPEC §2.2): lock/unlock, sleep/resume, console or
//! remote disconnect/connect, and log off / shut down.
//!
//! A hidden top-level window on its own thread with its own message loop.
//! It is never shown. It is not a message-only window (`HWND_MESSAGE`):
//! those do not receive the broadcast `WM_POWERBROADCAST` and
//! `WM_QUERYENDSESSION` / `WM_ENDSESSION` messages.
//!
//! On `WM_ENDSESSION` the window procedure blocks until the collector has
//! written the open segment ([`EventSink::flush`]): Windows may end the
//! process as soon as the message returns.

use std::ffi::c_void;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetMessageW,
    GetWindowLongPtrW, MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, PBT_APMSUSPEND,
    PostMessageW, PostQuitMessage, RegisterClassExW, SetWindowLongPtrW, WINDOW_STYLE, WM_CLOSE,
    WM_DESTROY, WM_ENDSESSION, WM_NCDESTROY, WM_POWERBROADCAST, WM_QUERYENDSESSION,
    WM_WTSSESSION_CHANGE, WNDCLASSEXW, WS_EX_TOOLWINDOW, WTS_CONSOLE_CONNECT,
    WTS_CONSOLE_DISCONNECT, WTS_REMOTE_CONNECT, WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK,
    WTS_SESSION_UNLOCK,
};
use windows::core::{PCWSTR, w};

use crate::error::{Error, Result};
use crate::model::SystemEventKind;
use crate::runtime::EventSink;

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
    sink: EventSink,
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
    /// Returns once the window exists and is registered for notifications.
    pub fn spawn(sink: EventSink) -> Result<Self> {
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<isize>>(1);
        let thread = thread::Builder::new()
            .name("tracker-system-events".into())
            .spawn(move || run(sink, &ready_tx))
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
fn run(sink: EventSink, ready_tx: &mpsc::SyncSender<Result<isize>>) {
    let hwnd = match create_window() {
        Ok(h) => h,
        Err(e) => {
            let _ = ready_tx.send(Err(e));
            return;
        }
    };
    let ctx = Box::into_raw(Box::new(WindowContext { sink }));
    // SAFETY: `hwnd` is our live window on this thread; `ctx` stays valid
    // until after the message loop ends, when the window no longer exists.
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx as isize) };

    // SAFETY: `hwnd` is a valid window owned by this thread.
    if let Err(e) = unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) } {
        // Power and end-session events still arrive; only lock is missed.
        tracing::error!(code = e.code().0, "session notifications unavailable");
    }
    let _ = ready_tx.send(Ok(hwnd.0 as isize));

    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid out-pointer; GetMessageW returns 0 on
    // WM_QUIT and -1 on error, both of which end the loop.
    while unsafe { GetMessageW(&raw mut msg, None, 0, 0) }.0 > 0 {
        // SAFETY: `msg` was filled by GetMessageW.
        unsafe { DispatchMessageW(&raw const msg) };
    }

    // SAFETY: the window is destroyed (WM_QUIT is posted from WM_DESTROY)
    // and WM_NCDESTROY cleared GWLP_USERDATA, so nothing else holds `ctx`.
    drop(unsafe { Box::from_raw(ctx) });
    tracing::info!("system events stopped");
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
    match msg {
        WM_DESTROY => {
            // SAFETY: `hwnd` is the window being destroyed; unregistering a
            // window that was never registered just fails.
            let _ = unsafe { WTSUnRegisterSessionNotification(hwnd) };
            // SAFETY: no pointers; posts WM_QUIT to this thread's queue.
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        WM_NCDESTROY => {
            // SAFETY: last message for `hwnd`; the context is freed by `run`.
            unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
        }
        WM_CLOSE => {
            // SAFETY: called on the window's own thread.
            if let Err(e) = unsafe { DestroyWindow(hwnd) } {
                tracing::error!(code = e.code().0, "cannot destroy events window");
            }
            return LRESULT(0);
        }
        _ => {}
    }

    // SAFETY: GWLP_USERDATA is 0 or the `WindowContext` set by `run`, which
    // outlives the window (it is freed after the message loop ends).
    let ctx = unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowContext).as_ref() };
    if let Some(ctx) = ctx {
        // The notification codes are small integers; truncation is intended.
        let code = wparam.0 as u32;
        match msg {
            WM_WTSSESSION_CHANGE => {
                if let Some(kind) = session_event(code) {
                    send(ctx, kind);
                }
                return LRESULT(0);
            }
            WM_POWERBROADCAST => {
                if let Some(kind) = power_event(code) {
                    send(ctx, kind);
                }
                return LRESULT(1);
            }
            // Never block log off or shut down.
            WM_QUERYENDSESSION => return LRESULT(1),
            WM_ENDSESSION => {
                // wParam FALSE: the session end was cancelled.
                if wparam.0 != 0 {
                    send(ctx, SystemEventKind::EndSession);
                    if ctx.sink.flush(END_SESSION_FLUSH_TIMEOUT) {
                        tracing::info!("flushed for end of session");
                    } else {
                        tracing::error!("end-of-session flush timed out");
                    }
                }
                return LRESULT(0);
            }
            _ => {}
        }
    }
    // SAFETY: forwarding the unmodified message to the default procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn send(ctx: &WindowContext, kind: SystemEventKind) {
    if !ctx.sink.send(kind) {
        tracing::warn!(event = ?kind, "collector gone; system event dropped");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Clock, SystemClock};
    use crate::runtime::CollectorMsg;
    use std::sync::Arc;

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

    fn sink() -> (EventSink, mpsc::Receiver<CollectorMsg>) {
        let (tx, rx) = mpsc::channel();
        let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
        (EventSink::new(tx, clock), rx)
    }

    #[test]
    fn window_starts_and_stops_twice() {
        // Twice: the second thread reuses the registered class.
        for _ in 0..2 {
            let (sink, rx) = sink();
            let events = SystemEventsThread::spawn(sink).expect("spawn");
            events.stop();
            // The thread dropped its sink: the channel is closed and empty.
            assert!(rx.recv().is_err());
        }
    }

    #[test]
    fn end_session_message_sends_the_event_and_waits_for_the_flush() {
        let (sink, rx) = sink();
        let events = SystemEventsThread::spawn(sink).expect("spawn");
        // Play the collector: acknowledge the flush.
        let collector = thread::spawn(move || {
            let mut got = Vec::new();
            for msg in rx {
                match msg {
                    CollectorMsg::Event(ev) => got.push(ev.kind),
                    CollectorMsg::Flush(ack) => {
                        let _ = ack.try_send(());
                        got.push(SystemEventKind::EndSession);
                    }
                    CollectorMsg::Heartbeat(_) => {}
                }
            }
            got
        });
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
            collector.join().expect("collector"),
            [
                SystemEventKind::Suspend,
                SystemEventKind::EndSession,
                SystemEventKind::EndSession, // the flush request
            ]
        );
    }
}
