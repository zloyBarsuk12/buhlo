use anyhow::{Result, ensure};
use std::ffi::OsStr;

pub(crate) fn open(target: &OsStr) -> Result<()> {
    use windows::{
        Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
        core::{HSTRING, PCWSTR, w},
    };
    ensure!(!target.is_empty(), "Nothing to open");
    let file = HSTRING::from(target);
    // SAFETY: `file` and `"open"` are valid NUL-terminated UTF-16 strings for the call.
    // Using ShellExecuteW instead of explorer.exe preserves paths containing `,` or `=`.
    let instance = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &file,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = instance.0 as isize;
    ensure!(
        code > 32,
        "Windows could not open {} (ShellExecuteW code {code})",
        std::path::Path::new(target).display()
    );
    Ok(())
}

fn window_error_message(error: &str, runtime_available: bool) -> String {
    let mut message = format!("BUHLO could not open the launcher window.\n\n{error}");
    if !runtime_available {
        message.push_str(
            "\n\nThe launcher uses Microsoft Edge WebView2 to display its interface. \
             Windows could not detect the runtime. Install or repair the Evergreen WebView2 Runtime, \
             then reopen the launcher.\n\nhttps://developer.microsoft.com/en-us/microsoft-edge/webview2/",
        );
    }
    message
}

fn show_window_error(error: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::{HSTRING, w};

    let message = window_error_message(error, tauri::webview_version().is_ok());
    // The webview failed to open, so there is no parent window or web UI to show this error.
    unsafe {
        let _ = MessageBoxW(
            None,
            &HSTRING::from(message),
            w!("БУХЛО Launcher"),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[test]
fn webview_guidance_only_appears_when_runtime_detection_fails() {
    let missing = window_error_message("window creation failed", false);
    assert!(missing.contains("window creation failed"));
    assert!(missing.contains("Evergreen WebView2 Runtime"));
    let other = window_error_message("access denied", true);
    assert!(other.contains("access denied"));
    assert!(!other.contains("WebView2"));
}

pub(crate) fn startup_error(app: &tauri::AppHandle, message: String) {
    show_window_error(&message);
    app.exit(1);
}
