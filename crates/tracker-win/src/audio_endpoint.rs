//! The audio sessions of a default Core Audio device, in or out.

use windows::Win32::Media::Audio::{
    EDataFlow, ERole, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoTaskMemFree};
use windows::core::{Interface, Result};

/// The session manager of a default endpoint, kept while the default device
/// stays the same.
pub(super) struct Endpoint {
    flow: EDataFlow,
    role: ERole,
    pub(super) current: Option<(Vec<u16>, IAudioSessionManager2)>,
}

impl Endpoint {
    pub(super) const fn new(flow: EDataFlow, role: ERole) -> Self {
        Self {
            flow,
            role,
            current: None,
        }
    }

    /// The sessions on the default device now. An error when there is no
    /// such device.
    pub(super) fn sessions(
        &mut self,
        devices: &IMMDeviceEnumerator,
    ) -> Result<Vec<IAudioSessionControl2>> {
        // SAFETY: COM calls on a live interface; results are owned wrappers.
        let device = unsafe { devices.GetDefaultAudioEndpoint(self.flow, self.role) }?;
        // SAFETY: `GetId` returns a NUL-terminated string allocated with
        // CoTaskMemAlloc; it is copied, then freed exactly once.
        let id = unsafe {
            let raw = device.GetId()?;
            let id = raw.as_wide().to_vec();
            CoTaskMemFree(Some(raw.0.cast()));
            id
        };
        let manager = match &self.current {
            Some((known, m)) if *known == id => m.clone(),
            _ => {
                // SAFETY: as above; no activation parameters.
                let m: IAudioSessionManager2 = unsafe { device.Activate(CLSCTX_ALL, None) }?;
                self.current = Some((id, m.clone()));
                m
            }
        };
        // SAFETY: COM calls on live interfaces; indexes are below the count.
        unsafe {
            let list = manager.GetSessionEnumerator()?;
            let n = list.GetCount()?;
            // A session that vanishes meanwhile is skipped.
            Ok((0..n)
                .filter_map(|i| list.GetSession(i).ok()?.cast().ok())
                .collect())
        }
    }
}
