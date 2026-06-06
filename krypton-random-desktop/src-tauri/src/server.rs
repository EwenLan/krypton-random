use std::sync::atomic::{AtomicI32, Ordering};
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

use crate::db::{self, StudentAnswer};
use crate::exam;
use crate::picker;

/// Default port the HTTPS server listens on.
pub const SERVER_PORT: u16 = 8443;

/// Shared state accessible from all axum handlers.
pub struct ServerState {
    pub db: Arc<Mutex<Connection>>,
    pub app_handle: AppHandle,
    pub question_count: Arc<AtomicI32>,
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
    password: String,
    power: i32,
}

#[derive(Debug, Deserialize)]
struct UpdateStudentData {
    account: String,
    name: String,
    #[serde(default)]
    password: Option<String>,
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
fn build_router(state: Arc<ServerState>, remote_dist_path: &str, exam_dist_path: &str) -> Router {
    let serve_dir = ServeDir::new(remote_dist_path)
        .append_index_html_on_directories(true);
    let exam_serve_dir = ServeDir::new(exam_dist_path)
        .append_index_html_on_directories(true);

    // Sub-router for the exam web app at /exam/.
    // ServeDir doesn't serve index.html for the root path ("/"),
    // so we add an explicit route for it.
    let remote_index_path = format!("{}/index.html", remote_dist_path);
    let exam_index_path = format!("{}/index.html", exam_dist_path);
    let exam_router = Router::new()
        .route_service("/", tower_http::services::ServeFile::new(exam_index_path))
        .fallback_service(exam_serve_dir);

    Router::new()
        // Existing routes (remote control).
        .route("/api/pick", post(api_pick))
        .route("/api/students", get(api_get_students))
        // Exam routes.
        .route("/api/login", post(api_login))
        .route("/api/exam/questions", get(api_exam_questions))
        .route("/api/exam/submit", post(api_exam_submit))
        .route("/api/exam/analysis", post(api_exam_analysis))
        // WebSocket endpoint for real-time push.
        .route("/ws", get(ws_handler))
        // Exam web app served at /exam (must be before fallback).
        .route("/exam", get(|| async {
            axum::response::Redirect::permanent("/exam/")
        }))
        .nest_service("/exam/", exam_router)
        // Remote web app at / (explicit root index + fallback).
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

    // Notify the desktop UI via Tauri event.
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

// ── Exam API handlers ───────────────────────────────────────

/// REST handler: authenticates a student for the exam.
///
/// Verifies account + password against the students table (bcrypt).
/// Returns student info (without password hash) on success.
async fn api_login(
    State(state): State<Arc<ServerState>>,
    Json(body): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let account = body.get("account").and_then(|v| v.as_str()).unwrap_or("");
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("");

    if account.is_empty() || password.is_empty() {
        return Json(serde_json::json!({
            "error": "学号和密码不能为空"
        }));
    }

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(e) => {
            return Json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }));
        }
    };

    match db::verify_student_login(&conn, account, password) {
        Ok(student) => Json(serde_json::json!({
            "account": student.account,
            "name": student.name,
            "power": student.power,
        })),
        Err(e) => Json(serde_json::json!({
            "error": e
        })),
    }
}

/// REST handler: returns N random exam questions.
///
/// Query params: `count` (default 10). Questions are returned WITHOUT correct answers.
async fn api_exam_questions(
    State(state): State<Arc<ServerState>>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Json<serde_json::Value> {
    let default_count = state.question_count.load(Ordering::SeqCst);
    let count: i32 = params
        .get("count")
        .and_then(|c| c.parse().ok())
        .unwrap_or(default_count)
        .clamp(1, 50);

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(e) => {
            return Json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }));
        }
    };

    match exam::get_random_questions(&conn, count) {
        Ok(questions) => {
            // Strip correct_answer from the response for security.
            let list: Vec<serde_json::Value> = questions
                .into_iter()
                .map(|q| {
                    serde_json::json!({
                        "id": q.id,
                        "stem": q.stem,
                        "option_a": q.option_a,
                        "option_b": q.option_b,
                        "option_c": q.option_c,
                        "option_d": q.option_d,
                    })
                })
                .collect();

            Json(serde_json::json!({ "questions": list }))
        }
        Err(e) => Json(serde_json::json!({ "error": e })),
    }
}

/// REST handler: submits student answers and returns graded results.
///
/// Body: { "student_account": "...", "answers": [{"question_id": 1, "student_answer": "A"}, ...] }
async fn api_exam_submit(
    State(state): State<Arc<ServerState>>,
    Json(body): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let student_account = body.get("student_account").and_then(|v| v.as_str()).unwrap_or("");

    let answers: Vec<StudentAnswer> = match body.get("answers") {
        Some(arr) => {
            arr.as_array()
                .unwrap_or(&vec![])
                .iter()
                .filter_map(|a| {
                    Some(StudentAnswer {
                        question_id: a.get("question_id")?.as_i64()?,
                        student_answer: a.get("student_answer")?.as_str()?.to_string(),
                    })
                })
                .collect()
        }
        None => vec![],
    };

    if student_account.is_empty() || answers.is_empty() {
        return Json(serde_json::json!({
            "error": "参数不完整"
        }));
    }

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(e) => {
            return Json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }));
        }
    };

    match exam::grade_answers(&conn, &answers) {
        Ok(grading_result) => {
            // Persist the result.
            let answers_json = serde_json::to_string(&grading_result.graded_answers).unwrap_or_default();
            let result_id = db::save_exam_result(
                &conn,
                student_account,
                grading_result.total_questions,
                grading_result.correct_count,
                grading_result.score,
                &answers_json,
            );

            let mut response = serde_json::json!({
                "correct_count": grading_result.correct_count,
                "total_questions": grading_result.total_questions,
                "score": grading_result.score,
                "graded_answers": grading_result.graded_answers,
            });

            if let Ok(id) = result_id {
                response["result_id"] = serde_json::json!(id);
            }

            Json(response)
        }
        Err(e) => Json(serde_json::json!({ "error": e })),
    }
}

/// REST handler: requests LLM analysis for a completed exam.
///
/// Body: { "result_id": 123, "student_name": "...", "api_key": "sk-..." }
/// Questions and answers are looked up from the database.
async fn api_exam_analysis(
    State(state): State<Arc<ServerState>>,
    Json(body): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let result_id = body.get("result_id").and_then(|v| v.as_i64()).unwrap_or(0);
    let student_name = body.get("student_name").and_then(|v| v.as_str()).unwrap_or("未知");
    let api_key = body.get("api_key").and_then(|v| v.as_str()).unwrap_or("");

    if api_key.is_empty() {
        return Json(serde_json::json!({
            "error": "请提供 DeepSeek API Key"
        }));
    }

    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(e) => {
            return Json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }));
        }
    };

    // Load the exam result and associated questions.
    let exam_result = match db::get_exam_result_by_id(&conn, result_id) {
        Ok(Some(r)) => r,
        Ok(None) => return Json(serde_json::json!({ "error": "考试记录不存在" })),
        Err(e) => return Json(serde_json::json!({ "error": format!("查询失败: {}", e) })),
    };

    let graded_answers: Vec<exam::GradedAnswer> =
        serde_json::from_str(&exam_result.answers_json).unwrap_or_default();

    // Load questions for context.
    let questions: Vec<db::Question> = graded_answers
        .iter()
        .filter_map(|ga| db::get_question(&conn, ga.question_id).ok().flatten())
        .collect();

    // Call the LLM analysis module (created in Step 9).
    match crate::llm::analyze_exam(
        api_key,
        student_name,
        &questions,
        &graded_answers,
        &exam_result,
    ) {
        Ok(analysis) => {
            // Persist the analysis.
            let _ = db::update_exam_analysis(&conn, result_id, &analysis);
            Json(serde_json::json!({ "analysis": analysis }))
        }
        Err(e) => Json(serde_json::json!({ "error": e })),
    }
}

// ── WebSocket handler ───────────────────────────────────────

/// WebSocket upgrade handler — establishes a persistent WS connection.
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<ServerState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws_connection(socket, state))
}

/// Manages a single WebSocket connection lifecycle.
///
/// On connect, sends the current students list.
/// On message, dispatches to the appropriate handler and broadcasts results.
async fn handle_ws_connection(mut socket: WebSocket, state: Arc<ServerState>) {
    // Send current student list on connect.
    send_students_list(&state, &mut socket).await;

    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(WsMessage::Text(text)) => {
                let response = handle_client_message(&text, &state).await;
                // Broadcast the response to this client.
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

/// Parses and processes an incoming WebSocket message from a client.
///
/// Returns an optional message to send back to the requesting client.
/// Pick results are additionally broadcast to all connected clients via Tauri events.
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

/// Executes a weighted random pick and returns the result.
///
/// Emits a `pick-result` Tauri event so the desktop UI updates simultaneously.
fn handle_pick(state: &Arc<ServerState>) -> Option<ServerMessage> {
    let conn = state.db.lock().ok()?;
    let picked = picker::pick_student(&conn);

    // Notify the desktop UI via Tauri event.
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

/// Adds a new student from remote request data.
fn handle_add_student(
    state: &Arc<ServerState>,
    data: AddStudentData,
) -> Option<ServerMessage> {
    if data.account.trim().is_empty() || data.name.trim().is_empty() || data.password.is_empty() {
        return Some(ServerMessage::Error {
            message: "学号、姓名和密码不能为空".to_string(),
        });
    }
    if !(0..=100).contains(&data.power) {
        return Some(ServerMessage::Error {
            message: "权重必须在 0-100 之间".to_string(),
        });
    }

    let conn = state.db.lock().ok()?;
    match db::add_student(&conn, data.account.trim(), data.name.trim(), &data.password, data.power) {
        Ok(()) => Some(build_students_list(state)),
        Err(e) => Some(ServerMessage::Error {
            message: format!("添加学生失败: {}", e),
        }),
    }
}

/// Updates an existing student from remote request data.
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
    let password_arg = data.password.filter(|p| !p.is_empty());
    match db::update_student(&conn, data.account.trim(), data.name.trim(), password_arg.as_deref(), data.power) {
        Ok(()) => Some(build_students_list(state)),
        Err(e) => Some(ServerMessage::Error {
            message: format!("更新学生失败: {}", e),
        }),
    }
}

/// Deletes a student from remote request data.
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

/// Builds the students list message from the current database state.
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

/// Sends the current student list to a specific WebSocket client.
async fn send_students_list(state: &Arc<ServerState>, socket: &mut WebSocket) {
    let msg = build_students_list(state);
    let json = serde_json::to_string(&msg).unwrap_or_default();
    let _ = socket.send(WsMessage::Text(json.into())).await;
}

/// Adds a Windows Firewall inbound rule for the HTTPS server port.
///
/// This is a best-effort operation — if it fails (e.g., due to missing admin
/// privileges), the server will still run but may be unreachable from other
/// devices on the LAN until the user manually allows the port.
#[cfg(target_os = "windows")]
fn add_firewall_rule() {
    let exe_path = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "krypton-random-desktop.exe".to_string());

    let rule_name = "Krypton Random HTTPS Server (8443)";

    // Check if the rule already exists — avoid duplicates.
    let check = std::process::Command::new("netsh")
        .args([
            "advfirewall", "firewall", "show", "rule",
            &format!("name={}", rule_name),
        ])
        .output();

    if let Ok(output) = check {
        if output.status.success() && !output.stdout.is_empty() {
            // Rule already exists.
            return;
        }
    }

    // Try to add the firewall rule.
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
    // No-op on non-Windows platforms.
}

/// Starts the HTTPS server in a dedicated background thread with its own tokio runtime.
///
/// The server listens on all interfaces on the configured port.
/// It serves the krypton-random-remote static files and WebSocket connections.
pub fn start_server(
    db: Arc<Mutex<Connection>>,
    app_handle: AppHandle,
    question_count: Arc<AtomicI32>,
    cert_path: String,
    key_path: String,
    remote_dist_path: String,
    exam_dist_path: String,
) {
    // Try to open the Windows Firewall port so LAN devices can connect.
    add_firewall_rule();

    std::thread::spawn(move || {
        // Create a dedicated tokio runtime for the axum server
        // because Tauri's main thread does not provide one.
        let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        rt.block_on(async move {
        let state = Arc::new(ServerState {
            db,
            app_handle,
            question_count,
        });

        let router = build_router(state, &remote_dist_path, &exam_dist_path);

        // Load TLS certificate and key.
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

        // Parse the certificate and key into rustls types.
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

        // Build the rustls server configuration.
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

        // Wrap in axum-server's RustlsConfig.
        let tls_config = axum_server::tls_rustls::RustlsConfig::from_config(rustls_config.into());

        let addr = std::net::SocketAddr::from(([0, 0, 0, 0], SERVER_PORT));

        println!("HTTPS server starting on https://{}:{}", get_local_ip(), SERVER_PORT);

        // Bind a standard TCP listener.
        let listener = match std::net::TcpListener::bind(addr) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("Failed to bind to {}: {}", addr, e);
                return;
            }
        };

        // Serve with TLS.
        if let Err(e) = axum_server::from_tcp_rustls(listener, tls_config)
            .serve(router.into_make_service())
            .await
        {
            eprintln!("HTTPS server error: {}", e);
        }
        });
    });
}
