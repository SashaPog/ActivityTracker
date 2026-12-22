//! Native Messaging relay (SPEC §7.1, §7.2): browser stdio ⇄ the app's named
//! pipe, frame by frame.
//!
//! The browser starts one host process per extension connection. The host
//! keeps no state and writes no files: it copies each stdin frame to the
//! pipe and each pipe frame to stdout. While the pipe is unavailable it
//! drops browser frames (they describe current state; the app asks for a
//! resync when it connects) and retries every `retry`. It ends when stdin
//! closes. It never parses messages, so it is browser-neutral.
#![forbid(unsafe_code)]

#[cfg(windows)]
mod relay {
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Duration;

    use tracker_browser::host::PipeConn;
    use tracker_browser::protocol::{read_frame, write_frame};

    type Shared<T> = Arc<Mutex<T>>;

    /// Relays until `stdin` ends (or fails). Frames from the pipe go to
    /// `stdout`; a failing `stdout` (the browser went away) also ends the
    /// pipe side.
    pub fn run<R: Read, W: Write + Send + 'static>(
        mut stdin: R,
        stdout: W,
        pipe_name: String,
        retry: Duration,
    ) {
        let current: Shared<Option<Arc<PipeConn>>> = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        {
            let current = Arc::clone(&current);
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || pipe_side(&pipe_name, retry, &current, &stop, stdout));
        }

        // stdin → pipe. A frame read while the pipe is down is dropped.
        while let Ok(Some(frame)) = read_frame(&mut stdin) {
            let conn = current
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            if let Some(conn) = conn
                && write_frame(&mut &*conn, &frame).is_err()
            {
                // The pipe side sees the broken pipe too and reconnects.
                conn.cancel();
            }
        }

        stop.store(true, Ordering::SeqCst);
        if let Some(conn) = current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            conn.cancel();
        }
    }

    /// Connects (retrying every `retry`) and copies pipe frames to stdout.
    fn pipe_side<W: Write>(
        name: &str,
        retry: Duration,
        current: &Mutex<Option<Arc<PipeConn>>>,
        stop: &AtomicBool,
        mut stdout: W,
    ) {
        while !stop.load(Ordering::SeqCst) {
            if let Ok(conn) = PipeConn::connect(name)
                && !copy_to_stdout(Arc::new(conn), current, &mut stdout)
            {
                return;
            }
            sleep_unless_stopped(retry, stop);
        }
    }

    /// Copies the frames of one connection to `stdout` until the app closes
    /// the pipe or it breaks. False if `stdout` failed: the browser is gone.
    fn copy_to_stdout<W: Write>(
        conn: Arc<PipeConn>,
        current: &Mutex<Option<Arc<PipeConn>>>,
        stdout: &mut W,
    ) -> bool {
        *current.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&conn));
        while let Ok(Some(frame)) = read_frame(&mut &*conn) {
            if write_frame(stdout, &frame).is_err() {
                // The browser is gone; stdin ends too.
                conn.cancel();
                return false;
            }
        }
        *current.lock().unwrap_or_else(PoisonError::into_inner) = None;
        true
    }

    /// Sleeps `retry` in short steps so that a stop is noticed quickly.
    fn sleep_unless_stopped(retry: Duration, stop: &AtomicBool) {
        let mut left = retry;
        while !left.is_zero() && !stop.load(Ordering::SeqCst) {
            let step = left.min(Duration::from_millis(50));
            std::thread::sleep(step);
            left -= step;
        }
    }
}

#[cfg(windows)]
pub use relay::run;
