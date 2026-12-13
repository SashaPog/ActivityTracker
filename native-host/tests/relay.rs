//! The relay against an in-process pipe server (task 4.2).
#![cfg(windows)]

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use tracker_core::browser::protocol::{
    AppMessage, ExtMessage, read_frame, read_message, write_message,
};
use tracker_core::platform::windows::pipe::{PipeListener, current_user_sid};

/// Ends a test that hangs; no result depends on real time.
const HANG: Duration = Duration::from_secs(60);

/// stdin fed by a channel; ends when the sender is dropped. Each time the
/// relay wants more, so has dealt with everything before, it says so.
struct ChannelStdin {
    rx: Receiver<Vec<u8>>,
    wants_more: Sender<()>,
    buf: Vec<u8>,
}

impl Read for ChannelStdin {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.buf.is_empty() {
            let _ = self.wants_more.send(());
            match self.rx.recv() {
                Ok(bytes) => self.buf = bytes,
                Err(_) => return Ok(0),
            }
        }
        let n = out.len().min(self.buf.len());
        out[..n].copy_from_slice(&self.buf[..n]);
        self.buf.drain(..n);
        Ok(n)
    }
}

/// stdout collected in memory.
#[derive(Clone, Default)]
struct SharedStdout(Arc<(Mutex<Vec<u8>>, Condvar)>);

impl Write for SharedStdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.0.lock().unwrap().extend_from_slice(buf);
        self.0.1.notify_all();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl SharedStdout {
    /// Waits until a whole frame is on stdout and returns it.
    fn wait_message(&self) -> AppMessage {
        let first = |data: &[u8]| read_message::<AppMessage>(&mut &*data).ok().flatten();
        let (data, wait) = (self.0.0.lock().unwrap(), &self.0.1);
        let (data, _) = wait
            .wait_timeout_while(data, HANG, |d| first(d).is_none())
            .unwrap();
        first(&data).expect("no frame on stdout")
    }
}

fn frame(msg: &ExtMessage) -> Vec<u8> {
    let mut out = Vec::new();
    write_message(&mut out, msg).unwrap();
    out
}

struct Relay {
    stdin: Sender<Vec<u8>>,
    wants_more: Receiver<()>,
    stdout: SharedStdout,
    thread: thread::JoinHandle<()>,
}

fn start_relay(name: &str) -> Relay {
    let (stdin, rx) = channel();
    let (tx, wants_more) = channel();
    let stdout = SharedStdout::default();
    let out = stdout.clone();
    let name = name.to_owned();
    let thread = thread::spawn(move || {
        native_host::run(
            ChannelStdin {
                rx,
                wants_more: tx,
                buf: Vec::new(),
            },
            out,
            name,
            Duration::from_millis(50),
        );
    });
    Relay {
        stdin,
        wants_more,
        stdout,
        thread,
    }
}

#[test]
fn relays_frames_both_ways_and_ends_with_stdin() {
    let name = format!(
        r"\\.\pipe\activity-tracker-test-relay-{}",
        std::process::id()
    );
    let sid = current_user_sid().unwrap();
    let mut listener = PipeListener::new(&name, &sid);
    let (got_tx, got_rx) = channel();
    let server = thread::spawn(move || {
        let conn = listener.accept().unwrap();
        // App → browser.
        write_message(&mut &conn, &AppMessage::Resync).unwrap();
        // Browser → app.
        let m: ExtMessage = read_message(&mut &conn).unwrap().unwrap();
        got_tx.send(m).unwrap();
        // The relay closes the pipe once stdin ends.
        assert!(read_frame(&mut &conn).unwrap().is_none());
    });

    let relay = start_relay(&name);
    let (stdin, stdout) = (relay.stdin, relay.stdout);
    assert_eq!(stdout.wait_message(), AppMessage::Resync);

    let hello = ExtMessage::Hello {
        browser: "chrome".into(),
        ext_version: "0.4.0".into(),
        incognito_allowed: None,
    };
    // Split across two writes: the relay waits for the whole frame.
    let bytes = frame(&hello);
    stdin.send(bytes[..3].to_vec()).unwrap();
    stdin.send(bytes[3..].to_vec()).unwrap();
    assert_eq!(got_rx.recv_timeout(HANG).unwrap(), hello);

    drop(stdin); // stdin EOF
    relay.thread.join().unwrap();
    server.join().unwrap();
}

#[test]
fn drops_frames_while_the_app_is_missing_and_connects_later() {
    let name = format!(
        r"\\.\pipe\activity-tracker-test-late-{}",
        std::process::id()
    );
    let relay = start_relay(&name);
    let (stdin, stdout) = (relay.stdin, relay.stdout);
    // Nobody listens yet: this frame is dropped.
    stdin.send(frame(&ExtMessage::Keepalive { ts: 1 })).unwrap();
    for _ in 0..2 {
        // Before the frame and after it.
        relay.wants_more.recv_timeout(HANG).unwrap();
    }

    let sid = current_user_sid().unwrap();
    let mut listener = PipeListener::new(&name, &sid);
    let (got_tx, got_rx) = channel();
    let server = thread::spawn(move || {
        let conn = listener.accept().unwrap();
        write_message(&mut &conn, &AppMessage::Resync).unwrap();
        let m: ExtMessage = read_message(&mut &conn).unwrap().unwrap();
        got_tx.send(m).unwrap();
    });
    assert_eq!(stdout.wait_message(), AppMessage::Resync);
    stdin.send(frame(&ExtMessage::Keepalive { ts: 2 })).unwrap();
    // The first frame the app sees is the one sent after it connected.
    assert_eq!(
        got_rx.recv_timeout(HANG).unwrap(),
        ExtMessage::Keepalive { ts: 2 }
    );
    server.join().unwrap();
    drop(stdin);
    relay.thread.join().unwrap();
}

#[test]
fn oversize_stdin_frame_ends_the_relay() {
    let name = format!(r"\\.\pipe\activity-tracker-test-big-{}", std::process::id());
    let relay = start_relay(&name);
    let mut bad = Vec::new();
    bad.extend_from_slice(&(2u32 * 1024 * 1024).to_le_bytes());
    relay.stdin.send(bad).unwrap();
    // The relay returns instead of waiting for 2 MB that never come.
    relay.thread.join().unwrap();
}
