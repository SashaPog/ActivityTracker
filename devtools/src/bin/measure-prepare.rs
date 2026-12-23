//! Part of `pnpm perf`: writes the database the measured app starts with.
//! `measure-prepare <source db> <target dir> overlay|plain`. The source is
//! only read; its newest day becomes today and its history a year long.
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use devtools::measure;
use tracker_base::error::Error;
use tracker_overlay as overlay;
use tracker_store::{DB_FILE, Result, StoreError};

const DAY_MS: i64 = 86_400_000;

fn prepare(source: &Path, dir: &Path, overlay_on: bool) -> Result<()> {
    let mut conn = measure::open_copy(source, dir)?;
    measure::grow(&mut conn, 365)?;
    let late = jiff::Timestamp::now().as_millisecond() - measure::size(&conn)?.last_ms;
    conn.execute(
        "UPDATE segments SET start_ms = start_ms + ?1, end_ms = end_ms + ?1",
        [late / DAY_MS * DAY_MS],
    )?;
    let mut settings = overlay::settings::load(&conn)?;
    settings.enabled = overlay_on;
    settings.visible = true;
    settings.auto_hide = overlay::settings::AutoHide::Off;
    overlay::settings::save(&mut conn, settings)?;
    conn.close().map_err(|(_, e)| StoreError::from(e))?;
    let io = |e: std::io::Error| Error::Invariant(format!("rename the copy: {e}"));
    std::fs::rename(dir.join(measure::COPY), dir.join(DB_FILE)).map_err(io)?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [source, dir, mode] = args.as_slice() else {
        eprintln!("Usage: measure-prepare <source db> <target dir> overlay|plain");
        return ExitCode::FAILURE;
    };
    match prepare(Path::new(source), Path::new(dir), mode == "overlay") {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Failed: {e}");
            ExitCode::FAILURE
        }
    }
}
