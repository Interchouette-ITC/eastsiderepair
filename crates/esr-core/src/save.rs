use std::fs;
use std::path::PathBuf;

use crate::progress::Progress;

pub fn save_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("ESR_SAVE_DIR") {
        return PathBuf::from(dir);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/eastsiderepair")
}

pub fn progress_path() -> PathBuf {
    save_dir().join("progress.json")
}

pub fn load_progress_file() -> Option<Progress> {
    let raw = fs::read_to_string(progress_path()).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_progress_file(progress: &Progress) -> std::io::Result<()> {
    fs::create_dir_all(save_dir())?;
    let mut merged = progress.clone();
    if let Some(existing) = load_progress_file() {
        merged.merge(&existing);
    }
    let raw = serde_json::to_string_pretty(&merged).unwrap_or_else(|_| "{}".into());
    fs::write(progress_path(), raw)
}
