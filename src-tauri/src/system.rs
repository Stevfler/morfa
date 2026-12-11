use crate::CmdResult;
use std::{
    path::Path,
    process::{Child, Command},
};

mod split;
#[cfg(all(unix, not(target_os = "macos")))]
use split::split_command;

/// Reap the child on a detached thread so it never lingers as a zombie.
fn reap(child: Child) {
    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
    });
}

#[cfg(windows)]
#[tauri::command]
pub async fn open_with(window: tauri::Window, path: String) -> CmdResult<()> {
    if path.contains('\0') || !Path::new(&path).is_absolute() {
        return Err("Expected an absolute file path".into());
    }
    // Queue the modal dialog outside the WebView's IPC callback.
    let owner = window.clone();
    let (send, receive) = tokio::sync::oneshot::channel();
    window.run_on_main_thread(move || {
        let _ = send.send(show_open_with(&owner, Path::new(&path)));
    }).map_err(|e| e.to_string())?;
    receive.await.map_err(|e| e.to_string())?
}

#[cfg(windows)]
fn show_open_with(window: &tauri::Window, path: &Path) -> CmdResult<()> {
    use std::{os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::{
        Foundation::{ERROR_CANCELLED, E_ABORT},
        UI::Shell::{SHOpenWithDialog, OAIF_EXEC, OPENASINFO},
    };

    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let info = OPENASINFO { pcszFile: path.as_ptr(), pcszClass: ptr::null(), oaifInFlags: OAIF_EXEC };
    let owner = window.hwnd().map_err(|e| e.to_string())?;
    // `path` remains valid through the dialog call on the window thread.
    let result = unsafe { SHOpenWithDialog(owner.0, &info) };
    let cancelled = (0x8007_0000 | ERROR_CANCELLED) as i32;
    if result >= 0 || result == cancelled || result == E_ABORT {
        Ok(())
    } else {
        Err(format!("Could not open the application picker (0x{:08X})", result as u32))
    }
}

#[cfg(not(windows))]
#[tauri::command]
pub async fn open_with(path: String, application: String) -> CmdResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let file = Path::new(&path);
        let app = Path::new(&application);
        if !file.is_absolute() || !file.is_file() || !app.is_absolute() {
            return Err("Expected a local file and application".into());
        }
        let launch_error = |e: std::io::Error| format!("Could not open the file with the selected application: {e}");
        #[cfg(not(target_os = "macos"))]
        if !app.extension().is_some_and(|ext| ext == "desktop") {
            return Command::new(app).arg(file).spawn().map(reap).map_err(launch_error);
        }
        #[cfg(target_os = "macos")]
        let output = Command::new("open").arg("-a").arg(app).arg(file).output();
        #[cfg(not(target_os = "macos"))]
        let output = Command::new("gio").arg("launch").arg(app).arg(file).output();
        let output = output.map_err(launch_error)?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!("Could not open the file with the selected application: {}", String::from_utf8_lossy(&output.stderr).trim()))
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn open_terminal(path: String) -> CmdResult<()> {
    let p = path.clone();
    crate::guard::guarded(&path, crate::guard::quick_for(&path), move |_| {
        let dir = Path::new(&p);
        if !dir.is_dir() {
            return Err(format!("Not a folder: {p}"));
        }
        spawn_terminal(dir).map(reap).map_err(|e| format!("Could not open a terminal: {e}"))
    })
    .await
}

#[cfg(target_os = "macos")]
fn spawn_terminal(dir: &Path) -> std::io::Result<Child> {
    // `open -a Terminal <dir>` opens a new Terminal.app window at that directory.
    Command::new("open").arg("-a").arg("Terminal").arg(dir).spawn()
}

#[cfg(windows)]
fn spawn_terminal(dir: &Path) -> std::io::Result<Child> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    // Windows Terminal is a GUI app that opens its own window; no cmd wrapper, so
    // paths with `&`/`^` are passed verbatim.
    match Command::new("wt.exe").arg("-d").arg(dir).spawn() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        r => return r,
    }
    match Command::new("powershell.exe").arg("-NoExit").current_dir(dir).creation_flags(CREATE_NEW_CONSOLE).spawn() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        r => return r,
    }
    Command::new("cmd.exe").arg("/K").current_dir(dir).creation_flags(CREATE_NEW_CONSOLE).spawn()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn spawn_terminal(dir: &Path) -> std::io::Result<Child> {
    let mut candidates: Vec<Vec<String>> = vec![];
    if let Ok(t) = std::env::var("TERMINAL") {
        let parts = split_command(&t);
        if !parts.is_empty() {
            candidates.push(parts);
        }
    }
    for c in ["xdg-terminal-exec", "ghostty", "kitty", "alacritty", "foot", "wezterm", "gnome-terminal", "konsole", "xterm"] {
        candidates.push(vec![c.into()]);
    }
    let mut last = std::io::Error::other("no terminal found");
    for c in &candidates {
        match Command::new(&c[0]).args(&c[1..]).current_dir(dir).spawn() {
            Ok(child) => return Ok(child),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// How this install gets updates: "auto" — the built-in updater can replace it (Windows
/// installer, AppImage); "manual" — a package manager owns it (deb/rpm/Arch) or there's no
/// signed build for the platform (macOS), so the app only points to the download page.
#[tauri::command]
pub fn update_mode() -> &'static str {
    if cfg!(windows) || (cfg!(target_os = "linux") && std::env::var_os("APPIMAGE").is_some()) {
        "auto"
    } else {
        "manual"
    }
}
