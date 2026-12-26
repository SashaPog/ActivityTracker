//! The app starts itself again after a panic (SPEC §10, task 7.9): release
//! builds abort on one, and nothing would be recorded until the user noticed.

use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::autostart::MINIMIZED_ARG;

/// The times of the earlier restarts, handed from a process to the next.
const HISTORY_ENV: &str = "ACTIVITY_TRACKER_RESTARTS";
const WINDOW_S: u64 = 600;
/// At most this many restarts within the window, so a panic at every start
/// does not go round for ever.
const MOST_RESTARTS: usize = 3;

/// The history to hand to the next process; `None`: do not start one.
fn next_history(previous: &str, now_s: u64) -> Option<String> {
    let mut times: Vec<u64> = previous
        .split(',')
        .filter_map(|t| t.parse().ok())
        .filter(|&t| now_s.abs_diff(t) < WINDOW_S)
        .collect();
    if times.len() >= MOST_RESTARTS {
        return None;
    }
    times.push(now_s);
    Some(
        times
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(","),
    )
}

fn start_again() {
    let previous = std::env::var(HISTORY_ENV).unwrap_or_default();
    let now_s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let Some(history) = next_history(&previous, now_s) else {
        tracing::error!("not restarting: too many restarts already");
        return;
    };
    let started = std::env::current_exe().and_then(|exe| {
        Command::new(exe)
            .arg(MINIMIZED_ARG)
            .env(HISTORY_ENV, history)
            .spawn()
    });
    match started {
        Ok(_) => tracing::info!("restarting after a panic"),
        Err(e) => tracing::error!(error = %e, "restart failed"),
    }
}

/// From now on a panic, once logged, starts the app again. Armed after a
/// start that worked; only in release builds, which abort on a panic.
pub fn arm() {
    if cfg!(debug_assertions) {
        return;
    }
    let log = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log(info);
        start_again();
    }));
}

/// A restarted process waits for the one that panicked to be gone, or the
/// single-instance check would end the new one.
pub fn wait_for_the_old(identifier: &str) {
    if std::env::var_os(HISTORY_ENV).is_none() {
        return;
    }
    let until = Instant::now() + Duration::from_secs(10);
    while tracker_win::instance_running(identifier) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restarts_stop_after_three_in_ten_minutes() {
        let mut history = String::new();
        for now in [1000, 1001, 1002] {
            history = next_history(&history, now).expect("restart");
        }
        assert_eq!(history, "1000,1001,1002");
        assert_eq!(next_history(&history, 1003), None);
        let later = next_history(&history, 1000 + WINDOW_S);
        assert_eq!(later.as_deref(), Some("1001,1002,1600"));
    }

    #[test]
    fn a_damaged_history_is_no_history() {
        assert_eq!(next_history("x,,-1", 50).as_deref(), Some("50"));
    }
}
