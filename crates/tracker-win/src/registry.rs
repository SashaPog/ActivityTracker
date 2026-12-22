//! HKCU registry access for the Native Messaging host registration (§7.1).
//! Current user only: no admin rights needed.

use std::io;

use windows::Win32::Foundation::{ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteKeyW, RegGetValueW, RegSetValueExW,
};
use windows::core::{HSTRING, PCWSTR};

fn check(err: WIN32_ERROR) -> io::Result<()> {
    if err == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(err.0 as i32))
    }
}

/// Creates `HKCU\<subkey>` if needed and sets its default value to `value`.
pub fn set_default_value(subkey: &str, value: &str) -> io::Result<()> {
    let mut key = HKEY::default();
    // SAFETY: `subkey` lives for the call; `key` is a valid out-pointer and
    // is closed below on success.
    check(unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &HSTRING::from(subkey),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    })?;
    // REG_SZ data: UTF-16LE with the terminating NUL.
    let bytes: Vec<u8> = value
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    // SAFETY: `key` is open with KEY_SET_VALUE; `bytes` lives for the call.
    let res = check(unsafe { RegSetValueExW(key, PCWSTR::null(), None, REG_SZ, Some(&bytes)) });
    // SAFETY: `key` came from RegCreateKeyExW and is closed exactly once.
    let _ = unsafe { RegCloseKey(key) };
    res
}

/// The default value of `HKCU\<subkey>`; `None` if the key or value is
/// missing or not a string.
pub fn get_default_value(subkey: &str) -> Option<String> {
    let subkey = HSTRING::from(subkey);
    let mut len = 0u32;
    // SAFETY: size query; `len` is a valid out-pointer.
    check(unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &subkey,
            PCWSTR::null(),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut len),
        )
    })
    .ok()?;
    let mut buf = vec![0u16; (len as usize).div_ceil(2)];
    // SAFETY: `buf` holds `len` bytes and lives for the call.
    check(unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &subkey,
            PCWSTR::null(),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
    })
    .ok()?;
    let chars = (len as usize / 2).min(buf.len());
    let s = String::from_utf16(buf.get(..chars)?).ok()?;
    Some(s.trim_end_matches('\0').to_owned())
}

/// Deletes `HKCU\<subkey>` (a key without subkeys). Missing is fine.
pub fn delete_key(subkey: &str) -> io::Result<()> {
    // SAFETY: `subkey` lives for the call.
    let err = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(subkey)) };
    match err.0 {
        0 | 2 => Ok(()), // ERROR_SUCCESS, ERROR_FILE_NOT_FOUND
        _ => check(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_round_trips() {
        let key = format!(r"Software\ActivityTrackerTest\reg-{}", std::process::id());
        assert_eq!(get_default_value(&key), None);
        set_default_value(&key, r"C:\Users\x\AppData\Local\é\native-host.json").unwrap();
        assert_eq!(
            get_default_value(&key).as_deref(),
            Some(r"C:\Users\x\AppData\Local\é\native-host.json")
        );
        set_default_value(&key, "second").unwrap();
        assert_eq!(get_default_value(&key).as_deref(), Some("second"));
        delete_key(&key).unwrap();
        assert_eq!(get_default_value(&key), None);
        delete_key(&key).unwrap();
        let _ = delete_key(r"Software\ActivityTrackerTest");
    }
}
