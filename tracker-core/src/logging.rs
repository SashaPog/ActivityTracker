//! Size-rotated log file (SPEC §10).
//!
//! `tracker.log` is written until the next write would push it past the cap;
//! then it becomes `tracker.1.log`, older files shift up, and the oldest
//! beyond the kept count is deleted. A write is never split, so one
//! oversized event may exceed the cap. Plain `std`: the app wraps it in a
//! `Mutex` for `tracing-subscriber`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Default cap per file (SPEC §10).
pub const LOG_MAX_BYTES: u64 = 2 * 1024 * 1024;
/// Default number of files kept, the current one included (SPEC §10).
pub const LOG_KEEP_FILES: usize = 5;

/// An append-only log file that rotates by size.
#[derive(Debug)]
pub struct RollingFile {
    dir: PathBuf,
    stem: String,
    max_bytes: u64,
    keep: usize,
    /// `None` after a failed rotation: reopened on the next write.
    file: Option<File>,
    size: u64,
}

impl RollingFile {
    /// Opens (creating `dir` if needed) `<dir>/<stem>.log` for appending.
    /// `keep` counts the current file; at least 1.
    pub fn open(dir: &Path, stem: &str, max_bytes: u64, keep: usize) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let mut this = Self {
            dir: dir.to_path_buf(),
            stem: stem.to_owned(),
            max_bytes: max_bytes.max(1),
            keep: keep.max(1),
            file: None,
            size: 0,
        };
        this.open_current()?;
        Ok(this)
    }

    /// `<stem>.log` for 0, `<stem>.<i>.log` for older files.
    pub fn path(&self, i: usize) -> PathBuf {
        if i == 0 {
            self.dir.join(format!("{}.log", self.stem))
        } else {
            self.dir.join(format!("{}.{i}.log", self.stem))
        }
    }

    fn open_current(&mut self) -> io::Result<()> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.path(0))?;
        self.size = file.metadata()?.len();
        self.file = Some(file);
        Ok(())
    }

    /// Shifts every file up by one, dropping the oldest, and starts a new
    /// current file.
    fn rotate(&mut self) -> io::Result<()> {
        // Close before renaming: Windows does not rename open files.
        self.file = None;
        remove_if_exists(&self.path(self.keep - 1))?;
        for i in (0..self.keep - 1).rev() {
            let from = self.path(i);
            if from.exists() {
                fs::rename(&from, self.path(i + 1))?;
            }
        }
        self.open_current()
    }
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

impl Write for RollingFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let len = u64::try_from(buf.len()).unwrap_or(u64::MAX);
        if self.file.is_none() {
            self.open_current()?;
        }
        if self.size > 0 && self.size.saturating_add(len) > self.max_bytes {
            self.rotate()?;
        }
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("log file not open"))?;
        file.write_all(buf)?;
        self.size = self.size.saturating_add(len);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), Write::flush)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Clock, SystemClock};

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tracker-core-logging-{tag}-{}-{}",
            std::process::id(),
            SystemClock::new().now_ms()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    fn log_files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .expect("read dir")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn rotates_at_the_cap_and_keeps_the_newest_files() {
        let dir = temp_dir("rotate");
        let mut log = RollingFile::open(&dir, "tracker", 20, 3).expect("open");
        // 9-byte lines: two per file.
        for i in 0..9 {
            log.write_all(format!("line {i:03}\n").as_bytes())
                .expect("write");
        }
        log.flush().expect("flush");
        assert_eq!(
            log_files(&dir),
            ["tracker.1.log", "tracker.2.log", "tracker.log"]
        );
        assert_eq!(read(&log.path(0)), "line 008\n");
        assert_eq!(read(&log.path(1)), "line 006\nline 007\n");
        assert_eq!(read(&log.path(2)), "line 004\nline 005\n");
        for i in 0..3 {
            let len = fs::metadata(log.path(i)).expect("meta").len();
            assert!(len <= 20, "file {i} is {len} bytes");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reopening_appends_and_counts_the_existing_size() {
        let dir = temp_dir("reopen");
        {
            let mut log = RollingFile::open(&dir, "tracker", 25, 2).expect("open");
            log.write_all(b"first run\n").expect("write");
        }
        let mut log = RollingFile::open(&dir, "tracker", 25, 2).expect("reopen");
        log.write_all(b"second run\n").expect("write"); // 21 bytes: fits
        log.write_all(b"third run\n").expect("write"); // 31 > 25: rotates
        assert_eq!(read(&log.path(1)), "first run\nsecond run\n");
        assert_eq!(read(&log.path(0)), "third run\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_oversized_write_is_not_split() {
        let dir = temp_dir("oversized");
        let mut log = RollingFile::open(&dir, "tracker", 8, 2).expect("open");
        log.write_all(b"0123456789abcdef\n").expect("write");
        log.write_all(b"next\n").expect("write");
        assert_eq!(read(&log.path(1)), "0123456789abcdef\n");
        assert_eq!(read(&log.path(0)), "next\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn keep_one_overwrites_in_place() {
        let dir = temp_dir("keep1");
        let mut log = RollingFile::open(&dir, "tracker", 6, 1).expect("open");
        log.write_all(b"aaaa\n").expect("write");
        log.write_all(b"bbbb\n").expect("write");
        assert_eq!(log_files(&dir), ["tracker.log"]);
        assert_eq!(read(&log.path(0)), "bbbb\n");
        let _ = fs::remove_dir_all(&dir);
    }

    /// SPEC §10: no `tracing` call may mention a window title or URL. Scans
    /// the Rust sources of `tracker-core` and the app for the macro calls
    /// (which may span lines) and checks their text.
    #[test]
    fn no_log_statement_mentions_titles_or_urls() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        for dir in [root.join("src"), root.join("../app/src-tauri/src")] {
            collect_rs(&dir, &mut files);
        }
        assert!(files.len() > 5, "sources not found");
        let mut offenders = Vec::new();
        for file in files {
            let text = fs::read_to_string(&file).expect("read source");
            for call in tracing_calls(&text) {
                let lower = call.to_lowercase();
                if ["title", "url"].iter().any(|w| lower.contains(w)) {
                    offenders.push(format!("{}: {call}", file.display()));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "log calls mention titles/URLs: {offenders:#?}"
        );
    }

    fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// The text of every `tracing::<level>!(...)` call, up to its matching
    /// parenthesis.
    fn tracing_calls(src: &str) -> Vec<&str> {
        const LEVELS: [&str; 5] = ["trace!(", "debug!(", "info!(", "warn!(", "error!("];
        let mut calls = Vec::new();
        let mut rest = src;
        while let Some(at) = rest.find("tracing::") {
            let after = &rest[at + "tracing::".len()..];
            rest = after;
            let Some(level) = LEVELS.iter().find(|l| after.starts_with(**l)) else {
                continue;
            };
            let body = &after[level.len()..];
            let mut depth = 1usize;
            let end = body
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .map_or(body.len(), |(i, _)| i);
            calls.push(&body[..end]);
        }
        calls
    }

    #[test]
    fn the_scanner_finds_multi_line_calls() {
        // Built at run time so the source scan does not find it here.
        let t = ["tracing", "::"].concat();
        let src = format!("x; {t}info!(\n  gap_ms = 1,\n  \"window title\"\n); {t}warn!(\"ok\");");
        let calls = tracing_calls(&src);
        assert_eq!(calls.len(), 2);
        assert!(calls[0].contains("window title"));
        assert_eq!(calls[1], "\"ok\"");
    }
}
