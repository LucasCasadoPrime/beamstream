//! Opening Beamstream at login, as a Login Item registered with macOS (System Settings › General › Login Items).

use objc2_service_management::{SMAppService, SMAppServiceStatus};

pub enum Status {
    On,
    Off,
    /// Registered, but the user still has to allow it in System Settings.
    NeedsApproval,
    /// Not running from Beamstream.app, so there is nothing to register.
    Unavailable,
}

pub fn status() -> Status {
    if !in_bundle() {
        return Status::Unavailable;
    }
    match unsafe { SMAppService::mainAppService().status() } {
        SMAppServiceStatus::Enabled => Status::On,
        SMAppServiceStatus::RequiresApproval => Status::NeedsApproval,
        _ => Status::Off,
    }
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    if !in_bundle() {
        return Err("Launch at login works from Beamstream.app (scripts/bundle.sh)".into());
    }
    let service = unsafe { SMAppService::mainAppService() };
    let result = unsafe { if enabled { service.registerAndReturnError() } else { service.unregisterAndReturnError() } };
    result.map_err(|e| e.localizedDescription().to_string())
}

pub fn open_settings() {
    unsafe { SMAppService::openSystemSettingsLoginItems() };
}

fn in_bundle() -> bool {
    std::env::current_exe().is_ok_and(|p| p.to_string_lossy().contains(".app/Contents/MacOS/"))
}
