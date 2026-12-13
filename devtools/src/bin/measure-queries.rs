//! `pnpm db:measure [--db <file>] [--days <n>] [--sql "<statements>"]`: how
//! long the app's queries take on a temporary copy of a database (default:
//! the dev one), as it is and grown to `n` days (default 365). `--sql` runs
//! on the copy first, to try an index. The source is only read, the copy is
//! deleted, and only counts and times are printed.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use devtools::measure;
use tracker_base::flavour::Flavour;
use tracker_store::Result;

fn report(conn: &mut rusqlite::Connection, label: &str) -> Result<()> {
    let s = measure::size(conn)?;
    let bytes: i64 = conn.query_row(
        "SELECT page_count * page_size FROM pragma_page_count, pragma_page_size",
        [],
        |r| r.get(0),
    )?;
    let mb = bytes as f64 / 1e6;
    println!(
        "\n{label}: {} rows ({} main), {mb:.1} MB",
        s.rows, s.main_rows
    );
    for (name, t) in measure::measure(conn)? {
        println!("  {name:<40}{:>9.2} ms", t.as_secs_f64() * 1000.0);
    }
    Ok(())
}

fn run(source: &Path, dir: &Path, days: i64, sql: Option<&str>) -> Result<()> {
    let mut conn = measure::open_copy(source, dir)?;
    if let Some(sql) = sql {
        conn.execute_batch(sql)?;
    }
    println!("Rows per day (all, main):");
    for (day, all, main) in measure::rows_per_day(&conn)? {
        println!("  {day}  {all:>6}  {main:>6}");
    }
    report(&mut conn, "As recorded")?;
    measure::grow(&mut conn, days)?;
    report(&mut conn, &format!("Grown to {days} days"))
}

fn main() -> ExitCode {
    let mut db: Option<PathBuf> = None;
    let mut days = 365;
    let mut sql = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.next()) {
            ("--db", Some(v)) => db = Some(v.into()),
            ("--days", Some(v)) if v.parse::<i64>().is_ok_and(|d| d > 0) => {
                days = v.parse().unwrap_or(days);
            }
            ("--sql", Some(v)) => sql = Some(v),
            _ => {
                eprintln!("Usage: measure-queries [--db <file>] [--days <n>] [--sql <statements>]");
                return ExitCode::FAILURE;
            }
        }
    }
    let Some(db) = db.or_else(|| {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        Some(devtools::data_dir(&local, Flavour::Dev).join(tracker_store::DB_FILE))
    }) else {
        eprintln!("LOCALAPPDATA is not set");
        return ExitCode::FAILURE;
    };
    let result = measure::temp_dir().and_then(|dir| {
        let result = run(&db, &dir, days, sql.as_deref());
        if let Err(e) = std::fs::remove_dir_all(&dir) {
            eprintln!("The copy is still in {}: {e}", dir.display());
        }
        result
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Failed: {e}");
            ExitCode::FAILURE
        }
    }
}
