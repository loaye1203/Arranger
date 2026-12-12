//! Desktop launcher for Explorer, Start menu and file associations.
//!
//! `arranger.exe` stays the console program used by scripts and agents. On
//! Windows this launcher is a GUI-subsystem executable, so double-clicking a
//! shortcut or an `.arranger` file never opens a console window. It starts one
//! `arranger gui` per file without a console, gives it a writable per-user
//! endpoint and log, and reports startup failures in a message box instead of
//! failing silently.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime},
};

const STARTUP_WAIT: Duration = Duration::from_secs(30);
const LOG_RETENTION: Duration = Duration::from_secs(7 * 24 * 3600);

fn runtime_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_RUNTIME_DIR"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Arranger").join("runtime")
}

fn program() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("无法确定程序位置：{e}"))?;
    let name = if cfg!(windows) { "arranger.exe" } else { "arranger" };
    let program = exe.parent().map(|dir| dir.join(name)).ok_or("无法确定程序目录")?;
    if program.is_file() {
        Ok(program)
    } else {
        Err(format!("找不到 {}，请重新安装 Arranger。", program.display()))
    }
}

/// Old per-launch logs and endpoints of finished sessions are pruned; files
/// still held open by a running session fail to delete and are kept.
fn prune(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|age| age > LOG_RETENTION);
        let name = entry.file_name().to_string_lossy().into_owned();
        if old && name.starts_with("launch-") {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn spawn(program: &Path, dir: &Path, file: Option<&Path>, serial: usize) -> Result<(Child, PathBuf, PathBuf), String> {
    let stem = format!("launch-{}-{serial}", std::process::id());
    let endpoint = dir.join(format!("{stem}.json"));
    let log_path = dir.join(format!("{stem}.log"));
    let log = fs::File::create(&log_path).map_err(|e| format!("无法写入启动日志 {}：{e}", log_path.display()))?;
    let err = log.try_clone().map_err(|e| e.to_string())?;
    let mut command = Command::new(program);
    command.arg("gui").arg("--endpoint").arg(&endpoint);
    if let Some(file) = file {
        command.arg("--open").arg(file);
    }
    // Relative fallbacks inside the program resolve to the writable runtime
    // folder, never to System32 or the install directory.
    command.current_dir(dir).stdin(Stdio::null()).stdout(log).stderr(err);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let child = command.spawn().map_err(|e| format!("无法启动 {}：{e}", program.display()))?;
    Ok((child, endpoint, log_path))
}

/// The endpoint is published only after the document opened and the session
/// started, so it is the readiness signal. An early exit is a startup failure.
fn wait_ready(child: &mut Child, endpoint: &Path, log: &Path, file: Option<&Path>) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < STARTUP_WAIT {
        if endpoint.is_file() {
            return Ok(());
        }
        if let Ok(Some(status)) = child.try_wait() {
            if status.success() {
                return Ok(());
            }
            let detail = fs::read_to_string(log).unwrap_or_default();
            let detail = detail.trim();
            let what = file.map_or_else(|| "Arranger".to_owned(), |f| f.display().to_string());
            return Err(format!(
                "无法打开 {what}。\n\n{}\n\n日志：{}",
                if detail.is_empty() { "程序没有给出原因。" } else { detail },
                log.display()
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

fn report(message: &str) {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
        }
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (text, caption) = (wide(message), wide("Arranger"));
        const MB_ICONERROR: u32 = 0x10;
        // SAFETY: both pointers are NUL-terminated UTF-16 buffers that outlive the call.
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), MB_ICONERROR) };
    }
    #[cfg(not(windows))]
    eprintln!("{message}");
}

fn launch() -> Result<(), Vec<String>> {
    let program = program().map_err(|e| vec![e])?;
    let dir = runtime_dir();
    fs::create_dir_all(&dir).map_err(|e| vec![format!("无法创建 {}：{e}", dir.display())])?;
    prune(&dir);
    let files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let targets: Vec<Option<&Path>> =
        if files.is_empty() { vec![None] } else { files.iter().map(|f| Some(f.as_path())).collect() };
    let mut errors = vec![];
    for (serial, file) in targets.into_iter().enumerate() {
        let absolute = file.map(std::path::absolute).transpose();
        let result = absolute.map_err(|e| e.to_string()).and_then(|file| {
            let (mut child, endpoint, log) = spawn(&program, &dir, file.as_deref(), serial)?;
            wait_ready(&mut child, &endpoint, &log, file.as_deref())
        });
        if let Err(error) = result {
            errors.push(error);
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

fn main() {
    if let Err(errors) = launch() {
        report(&errors.join("\n\n"));
        std::process::exit(1);
    }
}
