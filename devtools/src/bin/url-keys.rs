//! `pnpm url-keys [days] [history file]`: which URL query keys name one item
//! on the sites you visit (task 4.5.1, SPEC §5.1). Reads a copy of a
//! Chromium `History` file (default: Chrome's Default profile) and prints,
//! per domain and key, how many URLs carry it and how many distinct values
//! it has. Values and paths are never printed. Prints to this terminal only.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

/// Chrome stores times as microseconds since 1601-01-01.
const EPOCH_DIFF_US: i64 = 11_644_473_600_000_000;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let days: i64 = args.next().and_then(|d| d.parse().ok()).unwrap_or(7);
    let src = args.next().map(PathBuf::from).or_else(|| {
        std::env::var_os("LOCALAPPDATA")
            .map(|l| PathBuf::from(l).join(r"Google\Chrome\User Data\Default\History"))
    });
    let Some(src) = src else {
        eprintln!("LOCALAPPDATA is not set; pass the History file path.");
        return ExitCode::FAILURE;
    };
    // The browser locks the file while it runs: read a copy.
    let copy = std::env::temp_dir().join(format!("url-keys-{}.db", std::process::id()));
    if let Err(e) = std::fs::copy(&src, &copy) {
        eprintln!("Cannot copy {}: {e}", src.display());
        return ExitCode::FAILURE;
    }
    let result = run(&copy, days);
    let _ = std::fs::remove_file(&copy);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Failed: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(db: &std::path::Path, days: i64) -> rusqlite::Result<()> {
    let conn =
        rusqlite::Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let now_us = jiff::Timestamp::now().as_microsecond() + EPOCH_DIFF_US;
    let since = now_us - days * 86_400_000_000;
    let mut stmt = conn.prepare("SELECT url FROM urls WHERE last_visit_time >= ?1")?;
    let urls: Vec<String> = stmt
        .query_map([since], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let stats = devtools::url_keys::key_stats(urls.iter().map(String::as_str));
    println!("{} URLs from the last {days} days.", urls.len());
    println!(
        "Keys with several distinct values probably name one item. kept = already in the allowlist.\n"
    );
    println!(
        "{:<32} {:<20} {:>6} {:>9}  kept",
        "domain", "key", "urls", "distinct"
    );
    for s in stats.iter().filter(|s| s.distinct > 1).take(60) {
        println!(
            "{:<32} {:<20} {:>6} {:>9}  {}",
            s.domain,
            s.key,
            s.urls,
            s.distinct,
            if s.kept { "yes" } else { "" }
        );
    }
    Ok(())
}
