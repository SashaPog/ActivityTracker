//! Recorded days (task R.10.2): 1,000 random days and what the collector of
//! 0.5.0 made of them. A collector that is rebuilt has to give the same.
//!
//! `recorded/days.txt` holds how many days contain each case ([`CASES`]),
//! one line per day with its totals and fingerprints of all rows, names and
//! live snapshots, and the first days in full.
//!
//! - **A day differs:** set `RECORDED_DAY` to its number and run this test
//!   here and on the last good commit. Each run writes the whole day to
//!   `target/recorded-day-<number>.txt`; compare the two files.
//! - **The behavior is meant to change** (owner's OK): run this test with
//!   `RECORDED_DAYS=write` and commit the new file. First show what changes:
//!   run it with `RECORDED_DAYS=trace:<folder>` before and after the change
//!   and compare the folders with `pnpm days:compare <old> <new>`.

mod cases;
mod day;
mod output;
mod steps;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;

use cases::CASES;
use day::Day;

const DAYS: u64 = 1000;
/// Days written in full.
const FULL: u64 = 12;

/// What one day gave.
struct Recorded {
    line: String,
    full: String,
    /// Every snapshot of the day, one per line.
    trace: String,
    cases: BTreeSet<&'static str>,
}

fn record(number: u64) -> Recorded {
    let mut day = Day::new(number);
    day.run();
    day.finish()
}

/// All days in order, on all cores.
fn record_all() -> Vec<Recorded> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get() as u64);
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                scope.spawn(move || {
                    let mine = (0..DAYS).filter(move |n| n % threads == t);
                    mine.map(|n| (n, record(n))).collect::<Vec<_>>()
                })
            })
            .collect();
        let mut days: Vec<_> = workers
            .into_iter()
            .flat_map(|w| w.join().expect("a day failed"))
            .collect();
        days.sort_by_key(|(n, _)| *n);
        days.into_iter().map(|(_, day)| day).collect()
    })
}

fn days_with(days: &[Recorded], case: &str) -> usize {
    days.iter().filter(|d| d.cases.contains(case)).count()
}

fn to_text(days: &[Recorded]) -> String {
    let mut text = String::from("# Written by collector/tests/recorded.rs; do not edit.\n");
    text.push_str("\n# Cases: number of days with each\n");
    for case in CASES {
        let _ = writeln!(text, "{:>4} {case}", days_with(days, case));
    }
    text.push_str("\n# Days: totals in seconds, then fingerprints\n");
    for day in days {
        let _ = writeln!(text, "{}", day.line);
    }
    for day in days.iter().take(FULL as usize) {
        text.push_str(&day.full);
    }
    text
}

fn path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// The lines that differ, at most `max` of them.
fn differences(old: &str, new: &str, max: usize) -> Vec<String> {
    let (old, new): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    (0..old.len().max(new.len()))
        .filter(|&i| old.get(i) != new.get(i))
        .take(max)
        .map(|i| {
            let line = |l: &[&str]| (*l.get(i).unwrap_or(&"(nothing)")).to_owned();
            format!(
                "line {}:\n  was {}\n  now {}",
                i + 1,
                line(&old),
                line(&new)
            )
        })
        .collect()
}

/// One file per day with all of it: cases, totals, rows, names, snapshots.
fn write_traces(days: &[Recorded], folder: &str) {
    let folder = path("../../target").join(folder);
    std::fs::create_dir_all(&folder).expect("create the folder");
    for (number, day) in days.iter().enumerate() {
        let cases: Vec<_> = day.cases.iter().copied().collect();
        let text = format!(
            "cases\n{}\n{}\n{}\nsnapshots\n{}",
            cases.join("\n"),
            day.line,
            day.full,
            day.trace
        );
        std::fs::write(folder.join(format!("{number:03}.txt")), text).expect("write the day");
    }
}

#[test]
fn recorded_days_give_the_same_rows_and_snapshots() {
    if let Ok(number) = std::env::var("RECORDED_DAY") {
        let day = record(number.parse().expect("a day number"));
        let file = path(&format!("../target/recorded-day-{number}.txt"));
        std::fs::write(&file, day.full).expect("write the day");
        return;
    }
    let days = record_all();
    let mode = std::env::var("RECORDED_DAYS").unwrap_or_default();
    if let Some(folder) = mode.strip_prefix("trace:") {
        write_traces(&days, folder);
        return;
    }
    let missing: Vec<_> = CASES.iter().filter(|c| days_with(&days, c) < 10).collect();
    assert!(missing.is_empty(), "in fewer than 10 days: {missing:?}");

    let text = to_text(&days);
    let file = path("src/collector/tests/recorded/days.txt");
    if mode == "write" {
        std::fs::write(&file, text).expect("write the days");
        return;
    }
    let recorded = std::fs::read_to_string(&file).expect("read the days");
    let diff = differences(&recorded, &text, 5);
    assert!(
        diff.is_empty(),
        "the collector records something else than before (see recorded.rs):\n{}",
        diff.join("\n")
    );
}
