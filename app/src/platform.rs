/// Linux: Wayland gives apps no way to choose their position or stay below other
/// windows, so the widgets run through XWayland, where both work. On NVIDIA
/// drivers WebKitGTK fails to allocate GPU buffers and leaves windows blank: shared memory
/// avoids that. Do not use WEBKIT_DISABLE_DMABUF_RENDERER instead, it breaks partial
/// repaints of transparent windows.
/// Values already set by the user win.
pub fn prepare() {
    #[cfg(target_os = "linux")]
    for (name, value) in [("GDK_BACKEND", "x11"), ("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1")] {
        if std::env::var_os(name).is_none() {
            std::env::set_var(name, value);
        }
    }
}

/// WebView2's own background traffic (updates, telemetry): a widget needs none of it.
/// The first argument repeats what Tauri would pass by default.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --disable-background-networking --disable-component-update --disable-domain-reliability --disable-sync";
