use std::path::PathBuf;

#[tauri::command]
fn launch_bench(case_id: String, screens: Option<u8>) -> Result<String, String> {
    let mut candidates = Vec::new();
    candidates.push(PathBuf::from("target/release/esr-bench"));
    candidates.push(PathBuf::from("../target/release/esr-bench"));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("esr-bench"));
        }
    }
    candidates.push(PathBuf::from("target/debug/esr-bench"));
    candidates.push(PathBuf::from("../target/debug/esr-bench"));
    let bin = candidates
        .into_iter()
        .find(|path| path.exists())
        .ok_or_else(|| "esr-bench introuvable / not found".to_string())?;
    let screens = screens.unwrap_or(1).clamp(1, 3);
    let mut cmd = std::process::Command::new(&bin);
    cmd.env("ESR_CASE", &case_id)
        .env("ESR_SCREENS", screens.to_string())
        .arg("--screens")
        .arg(screens.to_string())
        .arg("--case")
        .arg(&case_id);
    if std::env::var("ESR_LOW").ok().as_deref() == Some("1")
        || std::env::var("LIBGL_ALWAYS_SOFTWARE").ok().as_deref() == Some("1")
    {
        cmd.arg("--low");
    }
    cmd.spawn().map_err(|err| err.to_string())?;
    Ok(bin.display().to_string())
}

fn progress_file() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/eastsiderepair/progress.json")
}

#[tauri::command]
fn load_save() -> Result<String, String> {
    std::fs::read_to_string(progress_file()).map_err(|err| err.to_string())
}

#[tauri::command]
fn store_save(raw: String) -> Result<(), String> {
    let path = progress_file();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    }
    let incoming: serde_json::Value = serde_json::from_str(&raw).map_err(|err| err.to_string())?;
    let merged = match std::fs::read_to_string(&path) {
        Ok(existing) => merge_progress_json(&existing, &incoming),
        Err(_) => incoming,
    };
    let pretty = serde_json::to_string_pretty(&merged).map_err(|err| err.to_string())?;
    std::fs::write(path, pretty).map_err(|err| err.to_string())
}

fn merge_progress_json(existing_raw: &str, incoming: &serde_json::Value) -> serde_json::Value {
    let Ok(existing) = serde_json::from_str::<serde_json::Value>(existing_raw) else {
        return incoming.clone();
    };
    let mut out = incoming.clone();
    for key in [
        "completed_lessons",
        "completed_cases",
        "achievements",
        "qcm_awarded",
        "sessions_done",
        "badges_seen",
    ] {
        let mut items = Vec::new();
        for source in [existing.get(key), incoming.get(key)] {
            if let Some(serde_json::Value::Array(list)) = source {
                for item in list {
                    if !items.contains(item) {
                        items.push(item.clone());
                    }
                }
            }
        }
        out[key] = serde_json::Value::Array(items);
    }
    let xp_a = existing.get("xp").and_then(|v| v.as_u64()).unwrap_or(0);
    let xp_b = incoming.get("xp").and_then(|v| v.as_u64()).unwrap_or(0);
    out["xp"] = serde_json::json!(xp_a.max(xp_b));
    let mut scores = serde_json::Map::new();
    for source in [existing.get("best_scores"), incoming.get("best_scores")] {
        if let Some(serde_json::Value::Array(list)) = source {
            for item in list {
                if let Some(pair) = item.as_array() {
                    if pair.len() == 2 {
                        if let (Some(id), Some(score)) = (pair[0].as_str(), pair[1].as_i64()) {
                            let best = scores
                                .get(id)
                                .and_then(|v| v.as_i64())
                                .unwrap_or(i64::MIN)
                                .max(score);
                            scores.insert(id.to_string(), serde_json::json!(best));
                        }
                    }
                }
            }
        }
    }
    out["best_scores"] = serde_json::Value::Array(
        scores
            .into_iter()
            .map(|(id, score)| serde_json::json!([id, score]))
            .collect(),
    );
    let seen = out
        .get("badges_seen")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut queue = Vec::new();
    for source in [incoming.get("badge_queue"), existing.get("badge_queue")] {
        if let Some(serde_json::Value::Array(list)) = source {
            for item in list {
                if !seen.contains(item) && !queue.contains(item) {
                    queue.push(item.clone());
                }
            }
        }
    }
    out["badge_queue"] = serde_json::Value::Array(queue);
    out
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            launch_bench,
            load_save,
            store_save
        ])
        .run(tauri::generate_context!())
        .expect("error while running EastSideRepair");
}
