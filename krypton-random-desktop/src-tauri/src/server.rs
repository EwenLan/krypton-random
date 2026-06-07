use std::sync::{Arc, Mutex};

use axum::{
    extract::{
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
        State,
    },
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tower_http::services::ServeDir;

use crate::db::{self};
use crate::picker;

/// Default port the HTTPS server listens on.
pub const SERVER_PORT: u16 = 8443;

/// Shared state accessible from all axum handlers.
pub struct ServerState {
    pub db: Arc<Mutex<Connection>>,
    pub app_handle: AppHandle,
}

/// Deserialized WebSocket message from a client.
#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
enum ClientMessage {
    #[serde(rename = "pick")]
    Pick,
    #[serde(rename = "get_students")]
    GetStudents,
    #[serde(rename = "add_student")]
    AddStudent { data: AddStudentData },
    #[serde(rename = "update_student")]
    UpdateStudent { data: UpdateStudentData },
    #[serde(rename = "delete_student")]
    DeleteStudent { data: DeleteStudentData },
}

#[derive(Debug, Deserialize)]
struct AddStudentData {
    account: String,
    name: String,
    power: i32,
}

#[derive(Debug, Deserialize)]
struct UpdateStudentData {
    account: String,
    name: String,
    power: i32,
}

#[derive(Debug, Deserialize)]
struct DeleteStudentData {
    account: String,
}

/// Serialized response sent to connected WebSocket clients.
#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type")]
enum ServerMessage {
    #[serde(rename = "pick_result")]
    PickResult {
        data: Option<PickResultData>,
    },
    #[serde(rename = "students_list")]
    StudentsList {
        data: Vec<StudentListEntry>,
    },
    #[serde(rename = "error")]
    Error { message: String },
}

#[derive(Debug, Serialize, Clone)]
struct PickResultData {
    account: String,
    name: String,
    power: i32,
}

#[derive(Debug, Serialize, Clone)]
struct StudentListEntry {
    account: String,
    name: String,
    power: i32,
}

/// Retrieves the local LAN IP address for display purposes.
pub fn get_local_ip() -> String {
    local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

/// Builds the axum router with REST API, WebSocket, and static file routes.
fn build_router(state: Arc<ServerState>, remote_dist_path: &str) -> Router {
    let serve_dir = ServeDir::new(remote_dist_path)
        .append_index_html_on_directories(true);
    let remote_index_path = format!("{}/index.html", remote_dist_path);

    Router::new()
        .route("/api/pick", post(api_pick))
        .route("/api/students", get(api_get_students))
        .route("/api/tts", post(api_tts))
        .route("/ws", get(ws_handler))
        .route_service("/", tower_http::services::ServeFile::new(remote_index_path))
        .fallback_service(serve_dir)
        .with_state(state)
}

/// REST handler: triggers a pick and returns the result as JSON.
async fn api_pick(
    State(state): State<Arc<ServerState>>,
) -> Json<serde_json::Value> {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(e) => {
            return Json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }));
        }
    };

    let picked = picker::pick_student(&conn);

    let event_data = picked.as_ref().map(|s| serde_json::json!({
        "account": s.account,
        "name": s.name,
        "power": s.power,
    }));
    let _ = state.app_handle.emit("pick-result", event_data);

    match picked {
        Some(s) => Json(serde_json::json!({
            "account": s.account,
            "name": s.name,
            "power": s.power,
        })),
        None => Json(serde_json::json!({
            "error": "没有可抽取的学生"
        })),
    }
}

/// REST handler: returns all students (without password hashes).
async fn api_get_students(
    State(state): State<Arc<ServerState>>,
) -> Json<serde_json::Value> {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(e) => {
            return Json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }));
        }
    };

    let students = db::get_all_students(&conn).unwrap_or_default();

    let list: Vec<serde_json::Value> = students
        .into_iter()
        .map(|s| {
            serde_json::json!({
                "account": s.account,
                "name": s.name,
                "power": s.power,
            })
        })
        .collect();

    Json(serde_json::json!({ "data": list }))
}

/// REST handler: proxies a TTS request to Microsoft Edge TTS (free, no API key).
///
/// Receives SSML in the request body and returns audio/mpeg bytes.
/// This avoids CORS issues when calling Edge TTS directly from the browser.
async fn api_tts(
    Json(body): Json<serde_json::Value>,
) -> Result<impl IntoResponse, (axum::http::StatusCode, String)> {
    let ssml: String = body
        .get("ssml")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| {
            (
                axum::http::StatusCode::BAD_REQUEST,
                "Missing ssml field".to_string(),
            )
        })?;

    // Call Edge TTS in a blocking task to avoid holding up the async runtime.
    let audio_bytes = tokio::task::spawn_blocking(move || {
        let client = reqwest::blocking::Client::new();
        let response = client
            .post("https://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1?TrustedClientToken=6A5AA1D4EAFF4E9FB37E23D68491D6F4")
            .header("Content-Type", "application/ssml+xml")
            .header("X-Microsoft-OutputFormat", "audio-24khz-48kbitrate-mono-mp3")
            .header("User-Agent", "Mozilla/5.0")
            .body(ssml)
            .send()
            .map_err(|e| format!("Edge TTS request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Edge TTS returned {}", response.status()));
        }

        response
            .bytes()
            .map(|b| b.to_vec())
            .map_err(|e| format!("Failed to read response: {}", e))
    })
    .await
    .map_err(|e| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            format!("TTS task failed: {}", e),
        )
    })?
    .map_err(|e| (axum::http::StatusCode::BAD_GATEWAY, e))?;

    Ok((
        [(axum::http::header::CONTENT_TYPE, "audio/mpeg")],
        audio_bytes,
    ))
}

/// WebSocket upgrade handler.
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<ServerState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_connection(socket, state))
}

async fn handle_ws_connection(mut socket: WebSocket, state: Arc<ServerState>) {
    send_students_list(&state, &mut socket).await;

    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(WsMessage::Text(text)) => {
                let response = handle_client_message(&text, &state).await;
                if let Some(ref resp) = response {
                    let json = serde_json::to_string(resp).unwrap_or_default();
                    let _ = socket.send(WsMessage::Text(json.into())).await;
                }
            }
            Ok(WsMessage::Close(_)) => break,
            Err(_) => break,
            _ => {}
        }
    }
}

async fn handle_client_message(
    text: &str,
    state: &Arc<ServerState>,
) -> Option<ServerMessage> {
    let msg: ClientMessage = match serde_json::from_str(text) {
        Ok(m) => m,
        Err(e) => {
            return Some(ServerMessage::Error {
                message: format!("无效的消息格式: {}", e),
            });
        }
    };

    match msg {
        ClientMessage::Pick => handle_pick(state),
        ClientMessage::GetStudents => Some(build_students_list(state)),
        ClientMessage::AddStudent { data } => handle_add_student(state, data),
        ClientMessage::UpdateStudent { data } => handle_update_student(state, data),
        ClientMessage::DeleteStudent { data } => handle_delete_student(state, data),
    }
}

fn handle_pick(state: &Arc<ServerState>) -> Option<ServerMessage> {
    let conn = state.db.lock().ok()?;
    let picked = picker::pick_student(&conn);

    let event_data = picked.as_ref().map(|s| serde_json::json!({
        "account": s.account,
        "name": s.name,
        "power": s.power,
    }));
    let _ = state.app_handle.emit("pick-result", event_data);

    Some(ServerMessage::PickResult {
        data: picked.map(|s| PickResultData {
            account: s.account,
            name: s.name,
            power: s.power,
        }),
    })
}

fn handle_add_student(
    state: &Arc<ServerState>,
    data: AddStudentData,
) -> Option<ServerMessage> {
    if data.account.trim().is_empty() || data.name.trim().is_empty() {
        return Some(ServerMessage::Error {
            message: "学号和姓名不能为空".to_string(),
        });
    }
    if !(0..=100).contains(&data.power) {
        return Some(ServerMessage::Error {
            message: "权重必须在 0-100 之间".to_string(),
        });
    }

    let conn = state.db.lock().ok()?;
    match db::add_student(&conn, data.account.trim(), data.name.trim(), data.power) {
        Ok(()) => Some(build_students_list(state)),
        Err(e) => Some(ServerMessage::Error {
            message: format!("添加学生失败: {}", e),
        }),
    }
}

fn handle_update_student(
    state: &Arc<ServerState>,
    data: UpdateStudentData,
) -> Option<ServerMessage> {
    if data.name.trim().is_empty() {
        return Some(ServerMessage::Error {
            message: "姓名不能为空".to_string(),
        });
    }
    if !(0..=100).contains(&data.power) {
        return Some(ServerMessage::Error {
            message: "权重必须在 0-100 之间".to_string(),
        });
    }

    let conn = state.db.lock().ok()?;
    match db::update_student(&conn, data.account.trim(), data.name.trim(), data.power) {
        Ok(()) => Some(build_students_list(state)),
        Err(e) => Some(ServerMessage::Error {
            message: format!("更新学生失败: {}", e),
        }),
    }
}

fn handle_delete_student(
    state: &Arc<ServerState>,
    data: DeleteStudentData,
) -> Option<ServerMessage> {
    let conn = state.db.lock().ok()?;
    match db::delete_student(&conn, &data.account) {
        Ok(()) => Some(build_students_list(state)),
        Err(e) => Some(ServerMessage::Error {
            message: format!("删除学生失败: {}", e),
        }),
    }
}

fn build_students_list(state: &Arc<ServerState>) -> ServerMessage {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => {
            return ServerMessage::Error {
                message: "数据库访问失败".to_string(),
            };
        }
    };

    let students = db::get_all_students(&conn).unwrap_or_default();
    ServerMessage::StudentsList {
        data: students
            .into_iter()
            .map(|s| StudentListEntry {
                account: s.account,
                name: s.name,
                power: s.power,
            })
            .collect(),
    }
}

async fn send_students_list(state: &Arc<ServerState>, socket: &mut WebSocket) {
    let msg = build_students_list(state);
    let json = serde_json::to_string(&msg).unwrap_or_default();
    let _ = socket.send(WsMessage::Text(json.into())).await;
}

/// Adds a Windows Firewall inbound rule for the HTTPS server port.
#[cfg(target_os = "windows")]
fn add_firewall_rule() {
    let exe_path = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "krypton-random-desktop.exe".to_string());

    let rule_name = "Krypton Random HTTPS Server (8443)";

    let check = std::process::Command::new("netsh")
        .args([
            "advfirewall", "firewall", "show", "rule",
            &format!("name={}", rule_name),
        ])
        .output();

    if let Ok(output) = check {
        if output.status.success() && !output.stdout.is_empty() {
            return;
        }
    }

    let result = std::process::Command::new("netsh")
        .args([
            "advfirewall", "firewall", "add", "rule",
            &format!("name={}", rule_name),
            "dir=in",
            "action=allow",
            "protocol=TCP",
            &format!("localport={}", SERVER_PORT),
            &format!("program={}", exe_path),
            "enable=yes",
        ])
        .output();

    match result {
        Ok(output) if output.status.success() => {
            println!("Firewall rule added successfully for port {}", SERVER_PORT);
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            eprintln!("Failed to add firewall rule (may need admin privileges): {}", stderr);
            eprintln!("Other devices on LAN may not be able to access the remote page.");
            eprintln!("Please manually allow port {} in Windows Defender Firewall.", SERVER_PORT);
        }
        Err(e) => {
            eprintln!("Failed to run netsh for firewall rule: {}", e);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn add_firewall_rule() {
}

/// Starts the HTTPS server in a dedicated background thread with its own tokio runtime.
pub fn start_server(
    db: Arc<Mutex<Connection>>,
    app_handle: AppHandle,
    cert_path: String,
    key_path: String,
    remote_dist_path: String,
) {
    add_firewall_rule();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        rt.block_on(async move {
        let state = Arc::new(ServerState {
            db,
            app_handle,
        });

        let router = build_router(state, &remote_dist_path);

        let cert_pem = match std::fs::read_to_string(&cert_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to read certificate: {}", e);
                return;
            }
        };
        let key_pem = match std::fs::read_to_string(&key_path) {
            Ok(k) => k,
            Err(e) => {
                eprintln!("Failed to read key: {}", e);
                return;
            }
        };

        let certs = rustls_pemfile::certs(&mut cert_pem.as_bytes())
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_default();
        let key = rustls_pemfile::private_key(&mut key_pem.as_bytes())
            .ok()
            .flatten();

        let (Some(key), certs) = (key, certs) else {
            eprintln!("Failed to parse TLS credentials");
            return;
        };

        let rustls_config = match rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(certs, key)
        {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to build TLS config: {}", e);
                return;
            }
        };

        let tls_config = axum_server::tls_rustls::RustlsConfig::from_config(rustls_config.into());

        let addr = std::net::SocketAddr::from(([0, 0, 0, 0], SERVER_PORT));

        println!("HTTPS server starting on https://{}:{}", get_local_ip(), SERVER_PORT);

        let listener = match std::net::TcpListener::bind(addr) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Failed to bind to {}: {}", addr, e);
                return;
            }
        };

        if let Err(e) = axum_server::from_tcp_rustls(listener, tls_config)
            .serve(router.into_make_service())
            .await
        {
            eprintln!("HTTPS server error: {}", e);
        }
        });
    });
}
