fn main() {
    // Declaring the app commands enables Tauri's ACL for them: only windows
    // granted `allow-diagnostics` in a capability can call `diagnostics`.
    // The WhatsApp window (remote origin) has no capability, so it gets no IPC.
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["diagnostics"])),
    )
    .expect("failed to run tauri-build");
}
