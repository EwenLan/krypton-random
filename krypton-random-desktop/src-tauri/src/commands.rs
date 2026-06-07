use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use tauri::State;

use crate::db::{self, StudentInfo};
use crate::picker;
use crate::server;

/// Shared application state accessible from both Tauri commands and the axum server.
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
}

/// Picks a random student using weighted probability.
#[tauri::command]
pub fn pick_student(state: State<AppState>) -> Result<StudentInfo, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    picker::pick_student(&conn).ok_or_else(|| "没有可抽取的学生".to_string())
}

/// Returns all students ordered by account.
#[tauri::command]
pub fn get_students(state: State<AppState>) -> Result<Vec<StudentInfo>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_all_students(&conn).map_err(|e| e.to_string())
}

/// Adds a new student to the database.
#[tauri::command]
pub fn add_student(
    state: State<AppState>,
    account: String,
    name: String,
    power: i32,
) -> Result<(), String> {
    if !(0..=100).contains(&power) {
        return Err("权重必须在 0-100 之间".to_string());
    }
    if account.trim().is_empty() {
        return Err("学号不能为空".to_string());
    }
    if name.trim().is_empty() {
        return Err("姓名不能为空".to_string());
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::add_student(&conn, account.trim(), name.trim(), power)
        .map_err(|e| format!("添加学生失败：{}", e))
}

/// Updates an existing student's name and power.
#[tauri::command]
pub fn update_student(
    state: State<AppState>,
    account: String,
    name: String,
    power: i32,
) -> Result<(), String> {
    if !(0..=100).contains(&power) {
        return Err("权重必须在 0-100 之间".to_string());
    }
    if name.trim().is_empty() {
        return Err("姓名不能为空".to_string());
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_student(&conn, account.trim(), name.trim(), power)
        .map_err(|e| format!("更新学生失败：{}", e))
}

/// Deletes a student by their account (student ID).
#[tauri::command]
pub fn delete_student(state: State<AppState>, account: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_student(&conn, &account).map_err(|e| format!("删除学生失败：{}", e))
}

/// Returns the HTTPS server URL for the remote control page.
#[tauri::command]
pub fn get_server_url() -> String {
    let ip = server::get_local_ip();
    format!("https://{}:{}", ip, server::SERVER_PORT)
}

/// Prints a debug message from the frontend to the Rust terminal output.
#[tauri::command]
pub fn debug_log(message: String) {
    eprintln!("[DEBUG] {}", message);
}
