//! Runtime checks shown in the diagnostics window.

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct Plugin {
    name: &'static str,
    file: &'static str,
    package: &'static str,
    present: bool,
}

#[derive(Serialize)]
pub struct Diagnostics {
    app_version: String,
    webkit_version: String,
    user_agent: String,
    os: String,
    session_type: String,
    desktop: String,
    gpu_vendors: Vec<String>,
    dmabuf_renderer_disabled: bool,
    spellcheck_languages: Vec<String>,
    data_dir: String,
    plugins: Vec<Plugin>,
    missing_packages: Vec<String>,
}

/// GStreamer plugins WhatsApp Web media depends on, and the Ubuntu 24.04
/// package that ships each one. Base and good are already hard dependencies
/// of libwebkit2gtk-4.1-0; the rest are in our `Recommends`.
const PLUGINS: &[(&str, &str, &str)] = &[
    ("opus (voice notes)", "libgstopus.so", "gstreamer1.0-plugins-base"),
    ("ogg (voice notes)", "libgstogg.so", "gstreamer1.0-plugins-base"),
    ("mp4 demux", "libgstisomp4.so", "gstreamer1.0-plugins-good"),
    ("webm/matroska", "libgstmatroska.so", "gstreamer1.0-plugins-good"),
    ("PulseAudio/PipeWire audio I/O", "libgstpulseaudio.so", "gstreamer1.0-pulseaudio"),
    ("libav decoders (AAC, H.264)", "libgstlibav.so", "gstreamer1.0-libav"),
    ("video parsers", "libgstvideoparsersbad.so", "gstreamer1.0-plugins-bad"),
    ("OpenGL video sink", "libgstopengl.so", "gstreamer1.0-gl"),
];

fn plugin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for var in ["GST_PLUGIN_SYSTEM_PATH_1_0", "GST_PLUGIN_SYSTEM_PATH", "GST_PLUGIN_PATH"] {
        if let Ok(v) = std::env::var(var) {
            dirs.extend(std::env::split_paths(&v));
        }
    }
    dirs.push(PathBuf::from("/usr/lib/x86_64-linux-gnu/gstreamer-1.0"));
    dirs.push(PathBuf::from("/usr/lib/aarch64-linux-gnu/gstreamer-1.0"));
    dirs.push(PathBuf::from("/usr/lib/gstreamer-1.0"));
    dirs
}

pub fn plugins() -> Vec<Plugin> {
    let dirs = plugin_dirs();
    PLUGINS
        .iter()
        .map(|&(name, file, package)| Plugin {
            name,
            file,
            package,
            present: dirs.iter().any(|d| d.join(file).exists()),
        })
        .collect()
}

pub fn missing_packages(plugins: &[Plugin]) -> Vec<String> {
    let mut pkgs: Vec<String> = plugins
        .iter()
        .filter(|p| !p.present)
        .map(|p| p.package.to_string())
        .collect();
    pkgs.dedup();
    pkgs
}

fn os_pretty_name() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
        })
        .unwrap_or_else(|| "unknown".into())
}

fn webkit_version() -> String {
    use webkit2gtk::ffi;
    // SAFETY: plain getters with no arguments or side effects.
    unsafe {
        format!(
            "{}.{}.{}",
            ffi::webkit_get_major_version(),
            ffi::webkit_get_minor_version(),
            ffi::webkit_get_micro_version()
        )
    }
}

pub fn collect(data_dir: &Path) -> Diagnostics {
    let plugins = plugins();
    let missing_packages = missing_packages(&plugins);
    Diagnostics {
        app_version: env!("CARGO_PKG_VERSION").into(),
        webkit_version: webkit_version(),
        user_agent: crate::user_agent(),
        os: os_pretty_name(),
        session_type: std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()),
        desktop: std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into()),
        gpu_vendors: crate::env::gpu_vendors(),
        dmabuf_renderer_disabled: crate::env::dmabuf_renderer_disabled(),
        spellcheck_languages: crate::webkit::spellcheck_languages(),
        data_dir: data_dir.display().to_string(),
        plugins,
        missing_packages,
    }
}
