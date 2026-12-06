// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // The embedded manifest already declares PerMonitorV2; this call is a
    // belt-and-braces guard for dev builds launched without the manifest.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
        };
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    // `relaunch_elevated` starts a new copy and exits immediately. The new copy
    // waits here so the old process releases the single-instance lock first;
    // without it the new copy forwards its argv and quits, killing the relaunch.
    if std::env::args().any(|arg| arg == "--relaunched") {
        std::thread::sleep(std::time::Duration::from_millis(1_200));
    }

    autoclicker_lib::run()
}
