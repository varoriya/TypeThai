//! Embeds the application icon into the Windows executable (best-effort:
//! a missing resource compiler only skips the exe icon, the tray icon is
//! loaded from an embedded PNG at runtime).
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon embed skipped: {e}");
        }
    }
}
