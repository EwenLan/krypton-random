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

/// Calls Microsoft Edge TTS via PowerShell and returns the audio as a base64 data URL.
///
/// Uses PowerShell's Invoke-WebRequest (Windows built-in TLS) to avoid all
/// Rust HTTP client TLS configuration issues.
#[tauri::command]
pub fn tts_speak(ssml: String) -> Result<String, String> {
    eprintln!("[TTS] Requesting Edge TTS via PowerShell...");

    // Write SSML to a temp file (avoids PowerShell escaping nightmares).
    let tmp_dir = std::env::temp_dir();
    let ssml_path = tmp_dir.join("krypton-tts-ssml.xml");
    let mp3_path = tmp_dir.join("krypton-tts-audio.mp3");

    std::fs::write(&ssml_path, &ssml)
        .map_err(|e| format!("Failed to write SSML temp file: {}", e))?;

    // Build the PowerShell command.
    let ps_script = format!(
        r#"$body = Get-Content -Path "{}" -Raw -Encoding UTF8; $r = Invoke-WebRequest -Uri "https://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1?TrustedClientToken=6A5AA1D4EAFF4E9FB37E23D68491D6F4" -Method Post -ContentType "application/ssml+xml" -Headers @{{"X-Microsoft-OutputFormat"="audio-24khz-48kbitrate-mono-mp3";"User-Agent"="Mozilla/5.0"}} -Body $body; [IO.File]::WriteAllBytes("{}", $r.Content)"#,
        ssml_path.display(), mp3_path.display()
    );

    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
        .output()
        .map_err(|e| format!("Failed to run PowerShell: {}", e))?;

    // Clean up SSML temp file.
    let _ = std::fs::remove_file(&ssml_path);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("[TTS] PowerShell error: {}", stderr);
        return Err(format!("PowerShell failed: {}", stderr.trim()));
    }

    // Read the MP3 file.
    let bytes = std::fs::read(&mp3_path)
        .map_err(|e| format!("Failed to read MP3 temp file: {}", e))?;

    // Clean up MP3 temp file.
    let _ = std::fs::remove_file(&mp3_path);

    if bytes.is_empty() {
        return Err("Edge TTS returned empty response".to_string());
    }

    let len = bytes.len();
    eprintln!("[TTS] Success — {} bytes of audio", len);

    Ok(format!(
        "data:audio/mpeg;base64,{}",
        base64_encode(&bytes)
    ))
}

/// Simple base64 encoder using the standard alphabet.
fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        result.push(if chunk.len() > 1 {
            CHARS[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        result.push(if chunk.len() > 2 {
            CHARS[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    result
}
