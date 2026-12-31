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

use tracker_base::browsers::{BROWSERS, Browser};
use tracker_base::flavour::{Flavour, old_name};

/// The manifest file in the data dir.
pub const MANIFEST_FILE: &str = "native-host.json";
/// The host exe next to the app (install dir, or `target/<profile>` in dev).
pub const HOST_EXE: &str = "native-host.exe";
/// Folder in the data dir holding the registered host copy.
pub const HOST_DIR: &str = "native-host";

/// The registry key of `target` for this flavour's host.
pub fn registry_key(flavour: Flavour, target: &Browser) -> String {
    format!(r"{}\{}", target.host_key, flavour.host_name())
}

/// The distinct registry keys to write (Opera shares Chrome's).
pub fn registry_keys(flavour: Flavour) -> Vec<String> {
    let mut keys: Vec<String> = BROWSERS.iter().map(|t| registry_key(flavour, t)).collect();
    let mut seen = std::collections::HashSet::new();
    keys.retain(|k| seen.insert(k.clone()));
    keys
}

/// The keys the app wrote up to 0.7.0, under its old name. Their manifest is
/// gone with the old data folder.
fn delete_old_keys(keys: &mut impl KeyStore, flavour: Flavour) -> std::io::Result<()> {
    let host = flavour.host_name();
    let Some(old) = old_name(host) else {
        return Ok(());
    };
    for key in registry_keys(flavour) {
        keys.delete(&key.replace(host, &old))?;
    }
    Ok(())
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
        description: "Hourprint: active tab relay (local only)",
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

/// The registry keys of the host manifest: `HKCU` in the app, a made-up one
/// in tests (they must not touch the keys of the PC they run on).
pub trait KeyStore {
    /// The default value of the key, if it is there.
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: &str) -> std::io::Result<()>;
    /// Deletes the key; a missing one is fine.
    fn delete(&mut self, key: &str) -> std::io::Result<()>;
}

/// `HKCU`.
#[cfg(windows)]
#[derive(Debug, Default)]
pub struct Hkcu;

#[cfg(windows)]
impl KeyStore for Hkcu {
    fn get(&self, key: &str) -> Option<String> {
        tracker_win::registry::get_default_value(key)
    }

    fn set(&mut self, key: &str, value: &str) -> std::io::Result<()> {
        tracker_win::registry::set_default_value(key, value)
    }

    fn delete(&mut self, key: &str) -> std::io::Result<()> {
        tracker_win::registry::delete_key(key)
    }
}

/// Copies the host (if this build is new), writes the manifest and the
/// registry keys. `host_src` is the `native-host.exe` shipped with the app.
#[cfg(windows)]
pub fn register(
    flavour: Flavour,
    data_dir: &Path,
    host_src: &Path,
) -> Result<Registration, RegisterError> {
    register_with(&mut Hkcu, flavour, data_dir, host_src)
}

/// Takes the registration away again (the Browser module is off): the
/// registry keys, the manifest and the copies of the host. Nothing is left
/// for a browser to start; what is not there is fine.
#[cfg(windows)]
pub fn unregister(flavour: Flavour, data_dir: &Path) -> Result<(), RegisterError> {
    unregister_with(&mut Hkcu, flavour, data_dir)
}

/// [`register`] over any [`KeyStore`].
pub fn register_with(
    keys: &mut impl KeyStore,
    flavour: Flavour,
    data_dir: &Path,
    host_src: &Path,
) -> Result<Registration, RegisterError> {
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
    remove_old_copies(&dir, &name);

    let manifest = data_dir.join(MANIFEST_FILE);
    let json = manifest_json(flavour, &host);
    if std::fs::read_to_string(&manifest).ok().as_deref() != Some(json.as_str()) {
        std::fs::write(&manifest, json).map_err(io("writing the manifest"))?;
    }
    delete_old_keys(keys, flavour).map_err(io("removing the old registry keys"))?;
    let value = manifest.to_string_lossy();
    for key in registry_keys(flavour) {
        if keys.get(&key).as_deref() != Some(&*value) {
            keys.set(&key, &value).map_err(io("writing the registry"))?;
        }
    }
    Ok(Registration { manifest, host })
}

/// Older copies of the host: removed unless a browser still runs them.
fn remove_old_copies(dir: &Path, keep: &str) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let file = entry.file_name();
        let file = file.to_string_lossy();
        if file != keep && file.starts_with("native-host-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// [`unregister`] over any [`KeyStore`].
pub fn unregister_with(
    keys: &mut impl KeyStore,
    flavour: Flavour,
    data_dir: &Path,
) -> Result<(), RegisterError> {
    let io = |what| move |source| RegisterError::Io { what, source };
    delete_old_keys(keys, flavour).map_err(io("removing the old registry keys"))?;
    for key in registry_keys(flavour) {
        keys.delete(&key).map_err(io("removing the registry key"))?;
    }
    let gone = |r: std::io::Result<()>| match r {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    };
    gone(std::fs::remove_file(data_dir.join(MANIFEST_FILE)))
        .map_err(io("removing the manifest"))?;
    // A host that a browser still runs can't be deleted: the next
    // registration clears it.
    remove_old_copies(&data_dir.join(HOST_DIR), "");
    let _ = std::fs::remove_dir(data_dir.join(HOST_DIR));
    Ok(())
}

/// Whether `target`'s registry key points to this flavour's manifest.
#[cfg(windows)]
pub fn is_registered(flavour: Flavour, data_dir: &Path, target: &Browser) -> bool {
    let manifest = data_dir.join(MANIFEST_FILE);
    tracker_win::registry::get_default_value(&registry_key(flavour, target))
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
        assert_eq!(v["name"], "com.hourprint.host.dev");
        assert_eq!(v["type"], "stdio");
        assert_eq!(v["path"], r"C:\data\native-host\h.exe");
        assert_eq!(
            v["allowed_origins"],
            serde_json::json!(["chrome-extension://fmfgnfafdjfgjmpdknnoildfbpiigbod/"])
        );
        let prod: serde_json::Value =
            serde_json::from_str(&manifest_json(Flavour::Prod, Path::new("x"))).unwrap();
        assert_eq!(prod["name"], "com.hourprint.host");
    }

    /// The uninstaller has a list of its own (NSIS can't read this one).
    #[test]
    fn the_uninstaller_removes_every_key() {
        let hooks = include_str!("../../../app/src-tauri/nsis/hooks.nsh");
        let host = Flavour::Prod.host_name();
        assert!(hooks.contains(&format!("!define HOST_NAME \"{host}\"")));
        let keys = registry_keys(Flavour::Prod);
        for key in &keys {
            let in_hooks = key
                .replacen("Software", "${HOST_ROOT}", 1)
                .replace(host, "${HOST_NAME}");
            assert!(hooks.contains(&format!("DeleteRegKey HKCU \"{in_hooks}\"")));
        }
        assert_eq!(hooks.matches(r"\NativeMessagingHosts\").count(), keys.len());
    }

    #[test]
    fn keys_are_per_browser_and_flavour_without_duplicates() {
        let keys = registry_keys(Flavour::Prod);
        assert_eq!(keys.len(), BROWSERS.len() - 1, "Opera shares Chrome's key");
        assert!(keys.contains(
            &r"Software\Google\Chrome\NativeMessagingHosts\com.hourprint.host".to_owned()
        ));
        assert!(
            registry_keys(Flavour::Dev)
                .iter()
                .all(|k| k.ends_with(r"\com.hourprint.host.dev"))
        );
    }

    #[test]
    fn copy_name_follows_the_content() {
        assert_eq!(host_copy_name(b"a"), host_copy_name(b"a"));
        assert_ne!(host_copy_name(b"a"), host_copy_name(b"b"));
        assert!(host_copy_name(b"").starts_with("native-host-"));
        assert!(host_copy_name(b"").ends_with(".exe"));
    }

    use std::collections::BTreeMap;

    /// Keys in memory; `fail_set` makes every write fail.
    #[derive(Default)]
    struct Fake {
        keys: BTreeMap<String, String>,
        fail_set: bool,
    }

    impl KeyStore for Fake {
        fn get(&self, key: &str) -> Option<String> {
            self.keys.get(key).cloned()
        }

        fn set(&mut self, key: &str, value: &str) -> std::io::Result<()> {
            if self.fail_set {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            }
            self.keys.insert(key.into(), value.into());
            Ok(())
        }

        fn delete(&mut self, key: &str) -> std::io::Result<()> {
            self.keys.remove(key);
            Ok(())
        }
    }

    /// A data folder with a host exe to register.
    fn folder(tag: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("at-reg-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("native-host.exe");
        std::fs::write(&src, b"host build one").unwrap();
        (dir, src)
    }

    #[test]
    fn registering_writes_the_copy_the_manifest_and_every_key() {
        let (dir, src) = folder("write");
        let mut keys = Fake::default();
        let done = register_with(&mut keys, Flavour::Dev, &dir, &src).unwrap();
        assert!(done.host.exists() && done.manifest.exists());
        assert_eq!(keys.keys.len(), registry_keys(Flavour::Dev).len());
        let manifest = done.manifest.to_string_lossy().into_owned();
        assert!(keys.keys.values().all(|v| *v == manifest));
        // Again: nothing changes.
        let again = register_with(&mut keys, Flavour::Dev, &dir, &src).unwrap();
        assert_eq!(again, done);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn registering_removes_the_keys_of_the_old_name() {
        let (dir, src) = folder("old-name");
        let mut keys = Fake::default();
        let old = r"Software\Chromium\NativeMessagingHosts\com.activitytracker.host";
        let old_dev = format!("{old}.dev");
        for key in [old.to_owned(), old_dev.clone()] {
            keys.keys.insert(key, "old".into());
        }
        register_with(&mut keys, Flavour::Prod, &dir, &src).unwrap();
        assert!(!keys.keys.contains_key(old));
        assert!(keys.keys.contains_key(&old_dev), "the other flavour's");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_host_and_a_failing_registry_are_errors() {
        let (dir, src) = folder("fail");
        let mut keys = Fake::default();
        let missing = register_with(&mut keys, Flavour::Dev, &dir, &dir.join("nope.exe"));
        assert!(matches!(missing, Err(RegisterError::HostMissing(_))));
        keys.fail_set = true;
        let denied = register_with(&mut keys, Flavour::Dev, &dir, &src);
        assert!(matches!(
            denied,
            Err(RegisterError::Io {
                what: "writing the registry",
                ..
            })
        ));
        assert!(keys.keys.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unregistering_leaves_no_key_manifest_or_host_and_may_be_repeated() {
        let (dir, src) = folder("remove");
        let mut keys = Fake::default();
        // A key of the other flavour is not ours to remove.
        let other = registry_keys(Flavour::Prod).remove(0);
        keys.keys.insert(other.clone(), "prod".into());
        register_with(&mut keys, Flavour::Dev, &dir, &src).unwrap();
        unregister_with(&mut keys, Flavour::Dev, &dir).unwrap();
        assert_eq!(keys.keys.keys().collect::<Vec<_>>(), [&other]);
        assert!(!dir.join(MANIFEST_FILE).exists());
        assert!(!dir.join(HOST_DIR).exists());
        unregister_with(&mut keys, Flavour::Dev, &dir).unwrap();
        // And on again: the same as the first time.
        register_with(&mut keys, Flavour::Dev, &dir, &src).unwrap();
        assert!(dir.join(MANIFEST_FILE).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
