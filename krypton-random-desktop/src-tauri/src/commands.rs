use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use tauri::State;

use crate::db::{self, StudentInfo};
use crate::picker;
use crate::server;

/// Default number of exam questions.
const DEFAULT_QUESTION_COUNT: i32 = 10;

/// Shared application state accessible from both Tauri commands and the axum server.
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    /// Number of questions to include in each exam (configurable by teacher).
    pub question_count: Arc<AtomicI32>,
}

/// Picks a random student using weighted probability.
///
/// Students with `power == 0` are excluded. Returns an error string
/// when no eligible students exist.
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

/// Adds a new student to the database. The password is hashed before storage.
#[tauri::command]
pub fn add_student(
    state: State<AppState>,
    account: String,
    name: String,
    password: String,
    power: i32,
) -> Result<(), String> {
    // Validate power range.
    if !(0..=100).contains(&power) {
        return Err("权重必须在 0-100 之间".to_string());
    }
    if account.trim().is_empty() {
        return Err("学号不能为空".to_string());
    }
    if name.trim().is_empty() {
        return Err("姓名不能为空".to_string());
    }
    if password.is_empty() {
        return Err("密码不能为空".to_string());
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::add_student(&conn, account.trim(), name.trim(), &password, power)
        .map_err(|e| format!("添加学生失败：{}", e))
}

/// Updates an existing student's name, optional password, and power.
///
/// When `password` is `None` or an empty string, the password is left unchanged.
#[tauri::command]
pub fn update_student(
    state: State<AppState>,
    account: String,
    name: String,
    password: Option<String>,
    power: i32,
) -> Result<(), String> {
    if !(0..=100).contains(&power) {
        return Err("权重必须在 0-100 之间".to_string());
    }
    if name.trim().is_empty() {
        return Err("姓名不能为空".to_string());
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;

    // Use None when password is empty or missing, signaling no change.
    let password_arg = password.filter(|p| !p.is_empty());
    db::update_student(&conn, account.trim(), name.trim(), password_arg.as_deref(), power)
        .map_err(|e| format!("更新学生失败：{}", e))
}

/// Deletes a student by their account (student ID).
#[tauri::command]
pub fn delete_student(state: State<AppState>, account: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::delete_student(&conn, &account).map_err(|e| format!("删除学生失败：{}", e))
}

/// Returns the HTTPS server URL for the remote control page.
///
/// The format is `https://<local-ip>:<port>`.
#[tauri::command]
pub fn get_server_url() -> String {
    let ip = server::get_local_ip();
    format!("https://{}:{}", ip, server::SERVER_PORT)
}

/// Returns the HTTPS server URL for the exam page.
///
/// The format is `https://<local-ip>:<port>/exam`.
#[tauri::command]
pub fn get_exam_url() -> String {
    let ip = server::get_local_ip();
    format!("https://{}:{}/exam", ip, server::SERVER_PORT)
}

/// Sets the number of questions to include in each exam.
#[tauri::command]
pub fn set_question_count(state: State<AppState>, count: i32) -> Result<(), String> {
    if !(1..=50).contains(&count) {
        return Err("题目数量必须在 1-50 之间".to_string());
    }
    state.question_count.store(count, Ordering::SeqCst);
    Ok(())
}

/// Returns the current question count setting.
#[tauri::command]
pub fn get_question_count(state: State<AppState>) -> i32 {
    state.question_count.load(Ordering::SeqCst)
}

/// Gets the current question count from the AppState (for axum handlers).
pub fn get_question_count_from_state(state: &AppState) -> i32 {
    state.question_count.load(Ordering::SeqCst)
}
