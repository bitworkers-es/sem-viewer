#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::time::UNIX_EPOCH;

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

fn git(repo: &str, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.current_dir(repo).args(["-c", "core.quotepath=off"]).args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

// Seconds since the epoch per file: save time for uncommitted work,
// date of the newest commit in the range otherwise.
fn dates(repo: String, base: String, files: Vec<String>) -> HashMap<String, u64> {
    let mut found = HashMap::new();
    if base.is_empty() {
        let root = git(&repo, &["rev-parse", "--show-toplevel"]).map_or(repo.clone(), |s| s.trim_end().to_string());
        for file in files {
            let saved = std::fs::metadata(PathBuf::from(&root).join(&file))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok());
            if let Some(t) = saved {
                found.insert(file, t.as_secs());
            }
        }
    } else if !base.starts_with('-') {
        let range = format!("{base}..HEAD");
        let log = git(&repo, &["log", "--format=%x01%ct", "--name-only", &range, "--"]).unwrap_or_default();
        let mut time = 0;
        for line in log.lines() {
            if let Some(stamp) = line.strip_prefix('\u{1}') {
                time = stamp.parse().unwrap_or(0);
            } else if !line.is_empty() {
                // The log is newest first: keep the first date seen.
                found.entry(line.to_string()).or_insert(time);
            }
        }
    }
    found
}

#[tauri::command]
async fn file_dates(repo: String, base: String, files: Vec<String>) -> Result<HashMap<String, u64>, String> {
    tauri::async_runtime::spawn_blocking(move || dates(repo, base, files))
        .await
        .map_err(|e| e.to_string())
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
        .invoke_handler(tauri::generate_handler![sem_diff, file_dates])
        .run(tauri::generate_context!())
        .expect("error while starting the app");
}
