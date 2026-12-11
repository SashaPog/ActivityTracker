//! The relay against an in-process pipe server (task 4.2).
#![cfg(windows)]

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use tracker_core::browser::protocol::{
    AppMessage, ExtMessage, read_frame, read_message, write_message,
};
use tracker_core::platform::windows::pipe::{PipeListener, current_user_sid};

/// stdin fed by a channel; ends when the sender is dropped.
struct ChannelStdin {
    rx: Receiver<Vec<u8>>,
    buf: Vec<u8>,
}

impl Read for ChannelStdin {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.buf.is_empty() {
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
struct SharedStdout(Arc<Mutex<Vec<u8>>>);

impl Write for SharedStdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl SharedStdout {
    /// Waits until a whole frame is on stdout and returns it.
    fn wait_message(&self) -> AppMessage {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            {
                let data = self.0.lock().unwrap();
                if data.len() >= 4 {
                    let mut r = data.as_slice();
                    if let Ok(Some(m)) = read_message::<AppMessage>(&mut r) {
                        return m;
                    }
                }
            }
            assert!(Instant::now() < deadline, "no frame on stdout");
            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn frame(msg: &ExtMessage) -> Vec<u8> {
    let mut out = Vec::new();
    write_message(&mut out, msg).unwrap();
    out
}

fn start_relay(name: &str) -> (Sender<Vec<u8>>, SharedStdout, thread::JoinHandle<()>) {
    let (tx, rx) = channel();
    let stdout = SharedStdout::default();
    let out = stdout.clone();
    let name = name.to_owned();
    let relay = thread::spawn(move || {
        native_host::run(
            ChannelStdin {
                rx,
                buf: Vec::new(),
            },
            out,
            name,
            Duration::from_millis(50),
        );
    });
    (tx, stdout, relay)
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

    let (stdin, stdout, relay) = start_relay(&name);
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
    assert_eq!(got_rx.recv_timeout(Duration::from_secs(5)).unwrap(), hello);

    drop(stdin); // stdin EOF
    relay.join().unwrap();
    server.join().unwrap();
}

#[test]
fn drops_frames_while_the_app_is_missing_and_connects_later() {
    let name = format!(
        r"\\.\pipe\activity-tracker-test-late-{}",
        std::process::id()
    );
    let (stdin, stdout, relay) = start_relay(&name);
    // Nobody listens yet: this frame is dropped.
    stdin.send(frame(&ExtMessage::Keepalive { ts: 1 })).unwrap();
    thread::sleep(Duration::from_millis(120));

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
        got_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
        ExtMessage::Keepalive { ts: 2 }
    );
    server.join().unwrap();
    drop(stdin);
    relay.join().unwrap();
}

#[test]
fn oversize_stdin_frame_ends_the_relay() {
    let name = format!(r"\\.\pipe\activity-tracker-test-big-{}", std::process::id());
    let (stdin, _stdout, relay) = start_relay(&name);
    let mut bad = Vec::new();
    bad.extend_from_slice(&(2u32 * 1024 * 1024).to_le_bytes());
    stdin.send(bad).unwrap();
    // The relay returns instead of waiting for 2 MB that never come.
    relay.join().unwrap();
}
