use std::path::PathBuf;

#[tauri::command]
fn launch_bench(case_id: String) -> Result<String, String> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("esr-bench"));
        }
    }
    candidates.push(PathBuf::from("target/debug/esr-bench"));
    candidates.push(PathBuf::from("target/release/esr-bench"));
    candidates.push(PathBuf::from("../target/debug/esr-bench"));
    let bin = candidates
        .into_iter()
        .find(|path| path.exists())
        .ok_or_else(|| "esr-bench introuvable / not found".to_string())?;
    std::process::Command::new(&bin)
        .env("ESR_CASE", &case_id)
        .spawn()
        .map_err(|err| err.to_string())?;
    Ok(bin.display().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![launch_bench])
        .run(tauri::generate_context!())
        .expect("error while running EastSideRepair");
}
