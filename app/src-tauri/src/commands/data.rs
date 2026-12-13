//! The Data page of Settings.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::{CmdResult, blocking};
use crate::Tracker;

/// The Data page of Settings (SPEC §9.7): where the database is, how big
/// it is (with its WAL file) and the app version.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DataInfo"))]
pub struct DataInfoDto {
    pub db_path: String,
    pub db_bytes: u64,
    pub version: String,
}

/// The database file plus its `-wal` file, in bytes (missing files count 0).
pub(super) fn db_bytes(path: &std::path::Path) -> u64 {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    [path.to_path_buf(), std::path::PathBuf::from(wal)]
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum()
}

#[tauri::command]
pub async fn data_info(app: AppHandle) -> CmdResult<DataInfoDto> {
    blocking(app, |app| {
        let path = &app.state::<Tracker>().db_path;
        Ok(DataInfoDto {
            db_path: path.display().to_string(),
            db_bytes: db_bytes(path),
            version: app.package_info().version.to_string(),
        })
    })
    .await
}
