#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::Command;

// An app launched from the desktop does not inherit the terminal PATH.
fn sem_bin() -> PathBuf {
    if let Some(bin) = std::env::var_os("SEM_BIN") {
        return bin.into();
    }
    let mut candidates: Vec<PathBuf> = vec!["/opt/homebrew/bin/sem".into(), "/usr/local/bin/sem".into()];
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let exe = format!("sem{}", std::env::consts::EXE_SUFFIX);
        candidates.push(PathBuf::from(home).join(".cargo").join("bin").join(exe));
    }
    candidates.into_iter().find(|p| p.is_file()).unwrap_or_else(|| "sem".into())
}

fn run(repo: String, base: String) -> Result<String, String> {
    // A ref must never be parsed as an option.
    if base.starts_with('-') {
        return Err("bad-ref".into());
    }
    let mut cmd = Command::new(sem_bin());
    cmd.current_dir(&repo).args(["diff", "--format", "json"]);
    if !base.is_empty() {
        cmd.args(["--from", &base, "--to", "HEAD"]);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    let out = cmd
        .output()
        .map_err(|_| String::from("sem-not-found"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[tauri::command]
async fn sem_diff(repo: String, base: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || run(repo, base))
        .await
        .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![sem_diff])
        .run(tauri::generate_context!())
        .expect("error while starting the app");
}
