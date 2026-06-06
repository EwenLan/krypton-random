mod cert;
mod commands;
mod db;
mod exam;
mod llm;
mod picker;
mod server;

use std::sync::atomic::AtomicI32;
use std::sync::{Arc, Mutex};

use commands::AppState;
use tauri::Manager;

/// Resolves the path to the SQLite database file in the app's data directory.
fn resolve_db_path(app_handle: &tauri::AppHandle) -> std::path::PathBuf {
    let app_dir = app_handle
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."));

    std::fs::create_dir_all(&app_dir).expect("Failed to create app data directory");

    app_dir.join("krypton.db")
}

/// Resolves the path to the remote web app's static dist directory.
fn resolve_remote_dist_path(app_handle: &tauri::AppHandle) -> String {
    // Try the development path first (relative to src-tauri).
    let dev_path = std::path::PathBuf::from("remote-dist");
    if dev_path.exists() {
        return dev_path.to_string_lossy().to_string();
    }

    // Try next to the executable (portable distribution).
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let portable_path = exe_dir.join("remote-dist");
            if portable_path.exists() {
                return portable_path.to_string_lossy().to_string();
            }
        }
    }

    // Fall back to the app resource directory (bundled install).
    app_handle
        .path()
        .resource_dir()
        .map(|p| p.join("remote-dist").to_string_lossy().to_string())
        .unwrap_or_else(|_| "remote-dist".to_string())
}

/// Resolves the path to the exam web app's static dist directory.
///
/// Follows the same lookup strategy as resolve_remote_dist_path.
fn resolve_exam_dist_path(app_handle: &tauri::AppHandle) -> String {
    let dev_path = std::path::PathBuf::from("exam-dist");
    if dev_path.exists() {
        return dev_path.to_string_lossy().to_string();
    }

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let portable_path = exe_dir.join("exam-dist");
            if portable_path.exists() {
                return portable_path.to_string_lossy().to_string();
            }
        }
    }

    app_handle
        .path()
        .resource_dir()
        .map(|p| p.join("exam-dist").to_string_lossy().to_string())
        .unwrap_or_else(|_| "exam-dist".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db_path = resolve_db_path(&app.handle());

            let conn = rusqlite::Connection::open(&db_path)
                .expect("Failed to open SQLite database");

            db::init_db(&conn).expect("Failed to initialize database");

            let db_arc = Arc::new(Mutex::new(conn));

            // Shared question count (default 10).
            let question_count = Arc::new(AtomicI32::new(10));

            // Generate or load TLS certificates for the HTTPS server.
            let cert_dir = db_path.parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
            let cert_paths = cert::ensure_certificates(&cert_dir);

            // Start the HTTPS + WebSocket server in a background task.
            let remote_dist_path = resolve_remote_dist_path(&app.handle());
            let exam_dist_path = resolve_exam_dist_path(&app.handle());
            server::start_server(
                Arc::clone(&db_arc),
                app.handle().clone(),
                Arc::clone(&question_count),
                cert_paths.cert_path,
                cert_paths.key_path,
                remote_dist_path,
                exam_dist_path,
            );

            let app_state = AppState {
                db: Arc::clone(&db_arc),
                question_count: Arc::clone(&question_count),
            };

            app.manage(app_state);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::pick_student,
            commands::get_students,
            commands::add_student,
            commands::update_student,
            commands::delete_student,
            commands::get_server_url,
            commands::get_exam_url,
            commands::set_question_count,
            commands::get_question_count,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
