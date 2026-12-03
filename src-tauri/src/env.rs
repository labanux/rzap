//! Process environment tweaks that must happen before WebKitGTK starts.

use std::path::Path;

const DMABUF_KEY: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";

/// PCI vendor IDs of the GPUs found under /sys/class/drm.
pub fn gpu_vendors() -> Vec<String> {
    let mut vendors = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return vendors;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // card0, card1, ... (skip connectors such as card0-HDMI-A-1)
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let vendor_file = entry.path().join("device/vendor");
        if let Ok(id) = std::fs::read_to_string(&vendor_file) {
            let label = match id.trim() {
                "0x10de" => "NVIDIA",
                "0x8086" => "Intel",
                "0x1002" => "AMD",
                other => other,
            }
            .to_string();
            if !vendors.contains(&label) {
                vendors.push(label);
            }
        }
    }
    vendors
}

fn nvidia_proprietary_driver_loaded() -> bool {
    Path::new("/proc/driver/nvidia/version").exists()
}

/// Applies the known WebKitGTK workaround for blank/white windows on the
/// proprietary NVIDIA driver, unless the user already decided.
///
/// Override with `RZAP_DISABLE_DMABUF=0|1`.
pub fn apply_webkit_workarounds() {
    if std::env::var_os(DMABUF_KEY).is_some() {
        return;
    }
    let disable = match std::env::var("RZAP_DISABLE_DMABUF").ok().as_deref() {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => nvidia_proprietary_driver_loaded(),
    };
    if disable {
        log::info!("disabling WebKit DMABUF renderer (NVIDIA workaround)");
        // SAFETY: called at the very start of main, before any threads exist.
        unsafe { std::env::set_var(DMABUF_KEY, "1") };
    }
}

pub fn dmabuf_renderer_disabled() -> bool {
    std::env::var(DMABUF_KEY).map(|v| v == "1").unwrap_or(false)
}
