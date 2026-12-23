//! `pnpm db:copy-prod`: copies the prod DB into the dev data dir so the
//! dev build can be tested on real data (SPEC §10.1). Prod is only read.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use tracker_base::flavour::Flavour;

fn main() -> ExitCode {
    let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        eprintln!("LOCALAPPDATA is not set");
        return ExitCode::FAILURE;
    };
    #[cfg(windows)]
    if tracker_win::instance_running(Flavour::Dev.identifier()) {
        eprintln!("The dev app is running: quit it (tray → Quit) and try again.");
        return ExitCode::FAILURE;
    }
    match devtools::copy_prod_to_dev(&local, jiff::Timestamp::now()) {
        Ok(report) => {
            println!("Copied the prod DB to {}", report.dev_db.display());
            if let Some(b) = report.dev_backup {
                println!("The previous dev DB is backed up at {}", b.display());
            }
            let prod = devtools::data_dir(&local, Flavour::Prod);
            println!("Prod ({}) was only read.", prod.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Copy failed: {e}");
            ExitCode::FAILURE
        }
    }
}
