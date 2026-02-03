// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::process::{Command, Child};
use std::sync::Mutex;
use tauri::State;

// 全局状态：存储 oxdraw 进程
struct AppState {
    oxdraw_process: Mutex<Option<Child>>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn start_oxdraw(file_path: String, port: u16, state: State<'_, AppState>) -> Result<String, String> {
    // 检查是否已有运行中的 oxdraw
    let mut process = state.oxdraw_process.lock().unwrap();
    if process.is_some() {
        return Err("oxdraw is already running".to_string());
    }

    // 启动 oxdraw 进程
    let child = Command::new("oxdraw")
        .arg("--input")
        .arg(&file_path)
        .arg("--edit")
        .arg("--serve-host")
        .arg("127.0.0.1")
        .arg("--serve-port")
        .arg(port.to_string())
        .spawn()
        .map_err(|e| format!("Failed to start oxdraw: {}", e))?;

    *process = Some(child);
    Ok(format!("oxdraw started on http://127.0.0.1:{}", port))
}

#[tauri::command]
fn stop_oxdraw(state: State<'_, AppState>) -> Result<String, String> {
    let mut process = state.oxdraw_process.lock().unwrap();
    if let Some(mut child) = process.take() {
        child.kill().map_err(|e| format!("Failed to kill oxdraw: {}", e))?;
        Ok("oxdraw stopped".to_string())
    } else {
        Err("oxdraw is not running".to_string())
    }
}

#[tauri::command]
fn is_oxdraw_running(state: State<'_, AppState>) -> bool {
    let process = state.oxdraw_process.lock().unwrap();
    process.is_some()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            oxdraw_process: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            start_oxdraw,
            stop_oxdraw,
            is_oxdraw_running
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}