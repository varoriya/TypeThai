//! TypeThai — auto-detect and fix text typed in the wrong keyboard layout
//! (Thai <-> English) on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod engine;
mod mapper;
mod scorer;

#[cfg(windows)]
mod platform;

fn main() {
    let config = config::Config::load_or_default();

    #[cfg(windows)]
    platform::run(config);

    #[cfg(not(windows))]
    {
        let _ = config;
        eprintln!("TypeThai currently supports Windows only.");
    }
}
