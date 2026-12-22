use super::*;
use std::sync::Arc;

fn test_pipe_name(tag: &str) -> String {
    format!(
        r"\\.\pipe\activity-tracker-test-{tag}-{}",
        std::process::id()
    )
}

/// Tries until the server has created the pipe.
fn connect_once_there(name: &str) -> PipeConn {
    loop {
        match PipeConn::connect(name) {
            Ok(c) => return c,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(1)),
        }
    }
}

#[test]
fn sid_looks_like_a_sid() {
    let sid = current_user_sid().unwrap();
    assert!(sid.starts_with("S-1-"), "{sid}");
}

#[test]
fn client_and_server_exchange_bytes_both_ways_at_once() {
    let name = test_pipe_name("conn");
    let sid = current_user_sid().unwrap();
    let mut listener = PipeListener::new(&name, &sid);
    let server = std::thread::spawn(move || {
        let conn = Arc::new(listener.accept().unwrap());
        // Read blocks in one thread while the other writes.
        let reader = Arc::clone(&conn);
        let r = std::thread::spawn(move || {
            let mut buf = [0u8; 5];
            (&*reader).read_exact(&mut buf).unwrap();
            buf
        });
        (&*conn).write_all(b"from server").unwrap();
        r.join().unwrap()
    });
    let client = connect_once_there(&name);
    let mut buf = [0u8; 11];
    (&client).read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"from server");
    (&client).write_all(b"hello").unwrap();
    assert_eq!(&server.join().unwrap(), b"hello");
    // Server gone: the client reads end of stream.
    let mut one = [0u8; 1];
    assert_eq!((&client).read(&mut one).unwrap(), 0);
}

/// A server connection and its client, which is never read from.
fn pair(tag: &str, stop: Option<Arc<Stop>>) -> (PipeConn, PipeConn) {
    let name = test_pipe_name(tag);
    let sid = current_user_sid().unwrap();
    let mut listener = PipeListener::new(&name, &sid);
    if let Some(stop) = stop {
        listener = listener.with_stop(stop);
    }
    let server = std::thread::spawn(move || listener.accept().unwrap());
    let client = connect_once_there(&name);
    (server.join().unwrap(), client)
}

#[test]
fn a_stop_ends_a_wait_for_a_client() {
    let name = test_pipe_name("stop-accept");
    let sid = current_user_sid().unwrap();
    let stop = Stop::new().unwrap();
    let mut listener = PipeListener::new(&name, &sid).with_stop(Arc::clone(&stop));
    let waiting = std::thread::spawn(move || listener.accept().err().map(|e| e.kind()));
    std::thread::sleep(Duration::from_millis(50));
    stop.trigger();
    assert_eq!(waiting.join().unwrap(), Some(ENDED));
}

#[test]
fn a_stop_ends_a_read_and_a_write_to_a_host_that_does_not_read() {
    let stop = Stop::new().unwrap();
    let (server, _client) = pair("stop-io", Some(Arc::clone(&stop)));
    let server = Arc::new(server);
    let reader = Arc::clone(&server);
    let read = std::thread::spawn(move || (&*reader).read(&mut [0u8; 8]).map_err(|e| e.kind()));
    let writer = Arc::clone(&server);
    // Far more than the pipe holds: the write waits for a reader.
    let write = std::thread::spawn(move || {
        writer
            .write_all_bytes(&vec![7u8; 4 * 1024 * 1024])
            .map_err(|e| e.kind())
    });
    std::thread::sleep(Duration::from_millis(100));
    assert!(!read.is_finished() && !write.is_finished());
    stop.trigger();
    assert_eq!(read.join().unwrap(), Err(ENDED));
    assert_eq!(write.join().unwrap(), Err(ENDED));
    // And nothing starts again.
    assert!(server.write_all_bytes(b"x").is_err());
}

#[test]
fn a_write_that_waits_too_long_gives_up() {
    let (server, _client) = pair("slow-write", None);
    let server = server.with_write_limit(Duration::from_millis(100));
    let kind = server
        .write_all_bytes(&vec![7u8; 4 * 1024 * 1024])
        .unwrap_err()
        .kind();
    assert_eq!(kind, io::ErrorKind::TimedOut);
}

#[test]
fn a_cancelled_pipe_starts_nothing() {
    let (server, _client) = pair("cancelled", None);
    server.cancel();
    assert!((&server).read(&mut [0u8; 1]).is_err());
    assert!(server.write_all_bytes(b"x").is_err());
}

#[test]
fn connecting_to_a_missing_pipe_fails() {
    assert!(PipeConn::connect(&test_pipe_name("missing")).is_err());
}

#[test]
fn a_second_owner_of_the_name_is_refused() {
    let name = test_pipe_name("squat");
    let sid = current_user_sid().unwrap();
    let mut a = PipeListener::new(&name, &sid);
    // A connected client shows that the first instance exists.
    let server = std::thread::spawn(move || a.accept());
    let _client = connect_once_there(&name);
    let _conn = server.join().unwrap().unwrap();
    let mut b = PipeListener::new(&name, &sid);
    assert!(b.accept().is_err());
}
