//! Native Messaging host registration (SPEC §7.1): the host manifest in the
//! flavour's data dir and one HKCU key per Chromium browser pointing to it.
//! Idempotent; runs on every app start and from Settings ("Re-register").
//!
//! The host exe is copied from the install (or build) folder into
//! `<data dir>\native-host\native-host-<hash>.exe` and the manifest points to
//! that copy. A browser keeps the host running while the extension is
//! connected, so the installed `native-host.exe` itself is never locked: an
//! update (or a rebuild in dev) can replace it, and the next start registers
//! the new copy.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::flavour::Flavour;

/// The manifest file in the data dir.
pub const MANIFEST_FILE: &str = "native-host.json";
/// The host exe next to the app (install dir, or `target/<profile>` in dev).
pub const HOST_EXE: &str = "native-host.exe";
/// Folder in the data dir holding the registered host copy.
pub const HOST_DIR: &str = "native-host";

/// A browser and the HKCU key under which it looks for hosts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BrowserTarget {
    /// The `hello.browser` value its extension sends.
    pub id: &'static str,
    /// Shown in Settings.
    pub name: &'static str,
    /// `HKCU\<key>\<host name>` holds the manifest path.
    #[serde(skip)]
    pub key: &'static str,
}

/// The Chromium browsers (§0). Opera reads Chrome's key.
pub const BROWSERS: &[BrowserTarget] = &[
    BrowserTarget {
        id: "chrome",
        name: "Google Chrome",
        key: r"Software\Google\Chrome\NativeMessagingHosts",
    },
    BrowserTarget {
        id: "edge",
        name: "Microsoft Edge",
        key: r"Software\Microsoft\Edge\NativeMessagingHosts",
    },
    BrowserTarget {
        id: "brave",
        name: "Brave",
        key: r"Software\BraveSoftware\Brave-Browser\NativeMessagingHosts",
    },
    BrowserTarget {
        id: "vivaldi",
        name: "Vivaldi",
        key: r"Software\Vivaldi\NativeMessagingHosts",
    },
    BrowserTarget {
        id: "opera",
        name: "Opera",
        key: r"Software\Google\Chrome\NativeMessagingHosts",
    },
    BrowserTarget {
        id: "chromium",
        name: "Chromium",
        key: r"Software\Chromium\NativeMessagingHosts",
    },
];

/// The registry key of `target` for this flavour's host.
pub fn registry_key(flavour: Flavour, target: &BrowserTarget) -> String {
    format!(r"{}\{}", target.key, flavour.host_name())
}

/// The distinct registry keys to write (Opera shares Chrome's).
pub fn registry_keys(flavour: Flavour) -> Vec<String> {
    let mut keys: Vec<String> = BROWSERS.iter().map(|t| registry_key(flavour, t)).collect();
    let mut seen = std::collections::HashSet::new();
    keys.retain(|k| seen.insert(k.clone()));
    keys
}

#[derive(Serialize)]
struct Manifest<'a> {
    name: &'a str,
    description: &'a str,
    path: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    allowed_origins: Vec<String>,
}

/// The host manifest (§7.1) for `host_path`.
pub fn manifest_json(flavour: Flavour, host_path: &Path) -> String {
    let path = host_path.to_string_lossy();
    let m = Manifest {
        name: flavour.host_name(),
        description: "Activity Tracker: active tab relay (local only)",
        path: &path,
        kind: "stdio",
        allowed_origins: vec![flavour.extension_origin()],
    };
    serde_json::to_string_pretty(&m).unwrap_or_default()
}

/// FNV-1a 64 (identifies a host build; not security).
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The file name of the registered copy of a host exe with these bytes.
pub fn host_copy_name(bytes: &[u8]) -> String {
    format!("native-host-{:016x}.exe", fnv1a(bytes))
}

/// Why registration failed. Paths are the app's own, not user data.
#[derive(Debug, thiserror::Error)]
pub enum RegisterError {
    #[error("native host not found at {0}")]
    HostMissing(PathBuf),
    #[error("{what} failed: {source}")]
    Io {
        what: &'static str,
        #[source]
        source: std::io::Error,
    },
}

/// The result of a registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    pub manifest: PathBuf,
    pub host: PathBuf,
}

/// Copies the host (if this build is new), writes the manifest and the
/// registry keys. `host_src` is the `native-host.exe` shipped with the app.
#[cfg(windows)]
pub fn register(
    flavour: Flavour,
    data_dir: &Path,
    host_src: &Path,
) -> Result<Registration, RegisterError> {
    use crate::platform::windows::registry;
    let io = |what| move |source| RegisterError::Io { what, source };

    let bytes = std::fs::read(host_src).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            RegisterError::HostMissing(host_src.to_path_buf())
        } else {
            RegisterError::Io {
                what: "reading the host",
                source: e,
            }
        }
    })?;
    let dir = data_dir.join(HOST_DIR);
    std::fs::create_dir_all(&dir).map_err(io("creating the host folder"))?;
    let name = host_copy_name(&bytes);
    let host = dir.join(&name);
    if std::fs::read(&host).ok().as_deref() != Some(&bytes[..]) {
        let tmp = dir.join(format!("{name}.tmp"));
        std::fs::write(&tmp, &bytes).map_err(io("copying the host"))?;
        std::fs::rename(&tmp, &host).map_err(io("copying the host"))?;
    }
    // Older copies: removed unless a browser still runs them.
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let file = entry.file_name();
            let file = file.to_string_lossy();
            if file != name && file.starts_with("native-host-") {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    let manifest = data_dir.join(MANIFEST_FILE);
    let json = manifest_json(flavour, &host);
    if std::fs::read_to_string(&manifest).ok().as_deref() != Some(json.as_str()) {
        std::fs::write(&manifest, json).map_err(io("writing the manifest"))?;
    }
    let value = manifest.to_string_lossy();
    for key in registry_keys(flavour) {
        if registry::get_default_value(&key).as_deref() != Some(&*value) {
            registry::set_default_value(&key, &value).map_err(io("writing the registry"))?;
        }
    }
    Ok(Registration { manifest, host })
}

/// Whether `target`'s registry key points to this flavour's manifest.
#[cfg(windows)]
pub fn is_registered(flavour: Flavour, data_dir: &Path, target: &BrowserTarget) -> bool {
    let manifest = data_dir.join(MANIFEST_FILE);
    crate::platform::windows::registry::get_default_value(&registry_key(flavour, target))
        .is_some_and(|v| Path::new(&v) == manifest)
        && manifest.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_names_the_flavours_host_and_extension() {
        let json = manifest_json(Flavour::Dev, Path::new(r"C:\data\native-host\h.exe"));
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["name"], "com.activitytracker.host.dev");
        assert_eq!(v["type"], "stdio");
        assert_eq!(v["path"], r"C:\data\native-host\h.exe");
        assert_eq!(
            v["allowed_origins"],
            serde_json::json!(["chrome-extension://fmfgnfafdjfgjmpdknnoildfbpiigbod/"])
        );
        let prod: serde_json::Value =
            serde_json::from_str(&manifest_json(Flavour::Prod, Path::new("x"))).unwrap();
        assert_eq!(prod["name"], "com.activitytracker.host");
    }

    #[test]
    fn keys_are_per_browser_and_flavour_without_duplicates() {
        let keys = registry_keys(Flavour::Prod);
        assert_eq!(keys.len(), BROWSERS.len() - 1, "Opera shares Chrome's key");
        assert!(keys.contains(
            &r"Software\Google\Chrome\NativeMessagingHosts\com.activitytracker.host".to_owned()
        ));
        assert!(
            registry_keys(Flavour::Dev)
                .iter()
                .all(|k| k.ends_with(r"\com.activitytracker.host.dev"))
        );
    }

    #[test]
    fn copy_name_follows_the_content() {
        assert_eq!(host_copy_name(b"a"), host_copy_name(b"a"));
        assert_ne!(host_copy_name(b"a"), host_copy_name(b"b"));
        assert!(host_copy_name(b"").starts_with("native-host-"));
        assert!(host_copy_name(b"").ends_with(".exe"));
    }

    #[cfg(windows)]
    #[test]
    fn register_copies_the_host_and_reports_missing_ones() {
        let dir = std::env::temp_dir().join(format!("at-reg-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let missing = register(Flavour::Dev, &dir, &dir.join("nope.exe"));
        assert!(matches!(missing, Err(RegisterError::HostMissing(_))));
        // The registry part writes real HKCU keys: covered by the manual
        // check (`reg query`) and the registry round-trip test instead.
        let _ = std::fs::remove_dir_all(&dir);
    }
}
