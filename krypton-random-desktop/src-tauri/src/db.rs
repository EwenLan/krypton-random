use rusqlite::{params, Connection, Result as SqliteResult};
use serde::{Deserialize, Serialize};

/// Default bcrypt hashing cost factor.
const BCRYPT_COST: u32 = 12;

/// Represents a student record stored in the database.
///
/// `account` is the student ID and serves as the primary key.
/// `power` ranges from 0 to 100 and determines the weight in random selection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentInfo {
    pub account: String,
    pub name: String,
    pub password_hash: String,
    pub power: i32,
}

/// Represents a multiple-choice question in the exam question bank.
///
/// Each question has 4 options (A/B/C/D) and a single correct answer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: i64,
    pub stem: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    pub correct_answer: String,
}

/// Represents a completed exam result stored in the database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamResult {
    pub id: i64,
    pub student_account: String,
    pub total_questions: i32,
    pub correct_count: i32,
    pub score: f64,
    pub answers_json: String,
    pub ai_analysis: Option<String>,
    pub created_at: String,
}

/// A single answer submitted by a student during an exam.
///
/// Used for grading — not stored directly, serialized to JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentAnswer {
    pub question_id: i64,
    pub student_answer: String,
}

/// Initializes the database by creating all tables if they do not exist
/// and seeding sample data when tables are empty.
pub fn init_db(conn: &Connection) -> SqliteResult<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS students (
            account TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            password_hash TEXT NOT NULL,
            power INTEGER NOT NULL DEFAULT 0 CHECK(power >= 0 AND power <= 100)
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS questions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            stem TEXT NOT NULL,
            option_a TEXT NOT NULL,
            option_b TEXT NOT NULL,
            option_c TEXT NOT NULL,
            option_d TEXT NOT NULL,
            correct_answer TEXT NOT NULL CHECK(correct_answer IN ('A','B','C','D'))
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS exam_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_account TEXT NOT NULL,
            total_questions INTEGER NOT NULL,
            correct_count INTEGER NOT NULL,
            score REAL NOT NULL,
            answers_json TEXT NOT NULL,
            ai_analysis TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            FOREIGN KEY (student_account) REFERENCES students(account)
        )",
        [],
    )?;

    // Seed sample data on first launch when the table is empty.
    let student_count: i64 = conn.query_row("SELECT COUNT(*) FROM students", [], |row| row.get(0))?;
    if student_count == 0 {
        seed_sample_data(conn)?;
    }

    let question_count: i64 = conn.query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))?;
    if question_count == 0 {
        seed_sample_questions(conn)?;
    }

    Ok(())
}

/// Inserts a set of sample student records for demonstration purposes.
fn seed_sample_data(conn: &Connection) -> SqliteResult<()> {
    let sample_students = [
        ("2024001", "张三", "password123", 80),
        ("2024002", "李四", "password123", 60),
        ("2024003", "王五", "password123", 90),
        ("2024004", "赵六", "password123", 40),
        ("2024005", "陈七", "password123", 70),
        ("2024006", "周八", "password123", 0),
        ("2024007", "吴九", "password123", 50),
        ("2024008", "郑十", "password123", 100),
    ];

    for (account, name, password, power) in &sample_students {
        let password_hash = bcrypt::hash(password, BCRYPT_COST)
            .expect("Failed to hash sample password");
        conn.execute(
            "INSERT INTO students (account, name, password_hash, power) VALUES (?1, ?2, ?3, ?4)",
            params![account, name, password_hash, power],
        )?;
    }

    Ok(())
}

/// Retrieves all student records from the database, ordered by account.
pub fn get_all_students(conn: &Connection) -> SqliteResult<Vec<StudentInfo>> {
    let mut stmt = conn.prepare(
        "SELECT account, name, password_hash, power FROM students ORDER BY account"
    )?;

    let students = stmt
        .query_map([], |row| {
            Ok(StudentInfo {
                account: row.get(0)?,
                name: row.get(1)?,
                password_hash: row.get(2)?,
                power: row.get(3)?,
            })
        })?
        .collect::<SqliteResult<Vec<_>>>()?;

    Ok(students)
}

/// Retrieves a single student by their account (student ID).
pub fn get_student(conn: &Connection, account: &str) -> SqliteResult<Option<StudentInfo>> {
    let mut stmt = conn.prepare(
        "SELECT account, name, password_hash, power FROM students WHERE account = ?1"
    )?;

    let mut rows = stmt.query_map(params![account], |row| {
        Ok(StudentInfo {
            account: row.get(0)?,
            name: row.get(1)?,
            password_hash: row.get(2)?,
            power: row.get(3)?,
        })
    })?;

    match rows.next() {
        Some(result) => Ok(Some(result?)),
        None => Ok(None),
    }
}

/// Adds a new student to the database.
///
/// The password is hashed with bcrypt before storage.
/// Returns an error if a student with the same account already exists.
pub fn add_student(
    conn: &Connection,
    account: &str,
    name: &str,
    password: &str,
    power: i32,
) -> SqliteResult<()> {
    let password_hash = bcrypt::hash(password, BCRYPT_COST)
        .map_err(|err| rusqlite::Error::ToSqlConversionFailure(Box::new(err)))?;

    conn.execute(
        "INSERT INTO students (account, name, password_hash, power) VALUES (?1, ?2, ?3, ?4)",
        params![account, name, password_hash, power],
    )?;

    Ok(())
}

/// Updates an existing student's information.
///
/// `password` is optional — when `None`, the password is left unchanged.
/// When `Some`, the new password is hashed before storage.
pub fn update_student(
    conn: &Connection,
    account: &str,
    name: &str,
    password: Option<&str>,
    power: i32,
) -> SqliteResult<()> {
    if let Some(plain_password) = password {
        let password_hash = bcrypt::hash(plain_password, BCRYPT_COST)
            .map_err(|err| rusqlite::Error::ToSqlConversionFailure(Box::new(err)))?;

        conn.execute(
            "UPDATE students SET name = ?1, password_hash = ?2, power = ?3 WHERE account = ?4",
            params![name, password_hash, power, account],
        )?;
    } else {
        conn.execute(
            "UPDATE students SET name = ?1, power = ?2 WHERE account = ?3",
            params![name, power, account],
        )?;
    }

    Ok(())
}

/// Deletes a student from the database by their account.
pub fn delete_student(conn: &Connection, account: &str) -> SqliteResult<()> {
    conn.execute("DELETE FROM students WHERE account = ?1", params![account])?;
    Ok(())
}

/// Verifies a student's login credentials.
///
/// Returns `Ok(StudentInfo)` if the account exists and the password matches.
/// Returns `Err(...)` on invalid credentials or missing account.
pub fn verify_student_login(
    conn: &Connection,
    account: &str,
    password: &str,
) -> Result<StudentInfo, String> {
    let student = get_student(conn, account)
        .map_err(|e| format!("Database error: {}", e))?
        .ok_or_else(|| "学号不存在".to_string())?;

    bcrypt::verify(password, &student.password_hash)
        .map_err(|_| "密码验证失败".to_string())?
        .then_some(())
        .ok_or_else(|| "密码错误".to_string())?;

    Ok(student)
}

// ── Question bank CRUD ──────────────────────────────────────

/// Seeds 20 sample multiple-choice questions into the question bank.
fn seed_sample_questions(conn: &Connection) -> SqliteResult<()> {
    let questions = [
        ("HTTP协议的默认端口号是？", "21", "80", "443", "8080", "B"),
        ("在二进制中，1010 + 0110 的结果是？", "10000", "1111", "1100", "10110", "A"),
        ("以下哪种数据结构是先进后出（LIFO）的？", "队列", "栈", "链表", "二叉树", "B"),
        ("CPU的中文名称是？", "内存", "硬盘", "中央处理器", "图形处理器", "C"),
        ("Java中，哪个关键字用于实现接口？", "extends", "implements", "abstract", "interface", "B"),
        ("数据库的ACID特性中，I代表什么？", "完整性", "隔离性", "独立性", "继承性", "B"),
        ("HTML中，哪个标签用于定义表格行？", "<td>", "<table>", "<tr>", "<th>", "C"),
        ("以下哪个排序算法的平均时间复杂度是O(nlogn)？", "冒泡排序", "快速排序", "插入排序", "选择排序", "B"),
        ("Python中，list(map(str, [1,2,3]))的结果是？", "[1,2,3]", "['1','2','3']", "123", "报错", "B"),
        ("Git中，将修改提交到本地仓库的命令是？", "git push", "git add", "git commit", "git merge", "C"),
        ("TCP/IP协议栈中，传输层使用的主要协议是？", "IP和ICMP", "TCP和UDP", "HTTP和FTP", "ARP和RARP", "B"),
        ("以下哪个不是关系型数据库？", "MySQL", "PostgreSQL", "MongoDB", "SQLite", "C"),
        ("面向对象编程的三大特性不包括？", "封装", "继承", "多态", "抽象", "D"),
        ("Linux中，修改文件权限的命令是？", "chown", "chmod", "chgrp", "ls", "B"),
        ("CSS中，哪个属性用于设置背景颜色？", "color", "bgcolor", "background-color", "bg-color", "C"),
        ("RESTful API中，GET请求通常用于？", "创建资源", "更新资源", "删除资源", "获取资源", "D"),
        ("IPv4地址由多少位二进制组成？", "16位", "24位", "32位", "64位", "C"),
        ("Docker中，用于构建镜像的命令是？", "docker run", "docker build", "docker pull", "docker start", "B"),
        ("React中，用于管理组件状态的Hook是？", "useEffect", "useState", "useContext", "useRef", "B"),
        ("设计模式中，单例模式保证一个类有多少个实例？", "0个", "1个", "2个", "无限个", "B"),
    ];

    for (stem, a, b, c, d, answer) in &questions {
        conn.execute(
            "INSERT INTO questions (stem, option_a, option_b, option_c, option_d, correct_answer)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![stem, a, b, c, d, answer],
        )?;
    }

    Ok(())
}

/// Returns the total number of questions in the question bank.
pub fn get_question_count(conn: &Connection) -> SqliteResult<i64> {
    conn.query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))
}

/// Retrieves a question by its ID.
pub fn get_question(conn: &Connection, id: i64) -> SqliteResult<Option<Question>> {
    let mut stmt = conn.prepare(
        "SELECT id, stem, option_a, option_b, option_c, option_d, correct_answer FROM questions WHERE id = ?1"
    )?;

    let mut rows = stmt.query_map(params![id], |row| {
        Ok(Question {
            id: row.get(0)?,
            stem: row.get(1)?,
            option_a: row.get(2)?,
            option_b: row.get(3)?,
            option_c: row.get(4)?,
            option_d: row.get(5)?,
            correct_answer: row.get(6)?,
        })
    })?;

    match rows.next() {
        Some(result) => Ok(Some(result?)),
        None => Ok(None),
    }
}

/// Retrieves all questions from the question bank.
pub fn get_all_questions(conn: &Connection) -> SqliteResult<Vec<Question>> {
    let mut stmt = conn.prepare(
        "SELECT id, stem, option_a, option_b, option_c, option_d, correct_answer FROM questions ORDER BY id"
    )?;

    let questions = stmt
        .query_map([], |row| {
            Ok(Question {
                id: row.get(0)?,
                stem: row.get(1)?,
                option_a: row.get(2)?,
                option_b: row.get(3)?,
                option_c: row.get(4)?,
                option_d: row.get(5)?,
                correct_answer: row.get(6)?,
            })
        })?
        .collect::<SqliteResult<Vec<_>>>()?;

    Ok(questions)
}

// ── Exam results CRUD ───────────────────────────────────────

/// Saves an exam result to the database.
pub fn save_exam_result(
    conn: &Connection,
    student_account: &str,
    total_questions: i32,
    correct_count: i32,
    score: f64,
    answers_json: &str,
) -> SqliteResult<i64> {
    conn.execute(
        "INSERT INTO exam_results (student_account, total_questions, correct_count, score, answers_json)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![student_account, total_questions, correct_count, score, answers_json],
    )?;

    Ok(conn.last_insert_rowid())
}

/// Updates the AI analysis field for an exam result.
pub fn update_exam_analysis(conn: &Connection, result_id: i64, analysis: &str) -> SqliteResult<()> {
    conn.execute(
        "UPDATE exam_results SET ai_analysis = ?1 WHERE id = ?2",
        params![analysis, result_id],
    )?;
    Ok(())
}

/// Retrieves all exam results for a specific student.
pub fn get_exam_results_for_student(
    conn: &Connection,
    student_account: &str,
) -> SqliteResult<Vec<ExamResult>> {
    let mut stmt = conn.prepare(
        "SELECT id, student_account, total_questions, correct_count, score, answers_json, ai_analysis, created_at
         FROM exam_results WHERE student_account = ?1 ORDER BY created_at DESC"
    )?;

    let results = stmt
        .query_map(params![student_account], |row| {
            Ok(ExamResult {
                id: row.get(0)?,
                student_account: row.get(1)?,
                total_questions: row.get(2)?,
                correct_count: row.get(3)?,
                score: row.get(4)?,
                answers_json: row.get(5)?,
                ai_analysis: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?
        .collect::<SqliteResult<Vec<_>>>()?;

    Ok(results)
}

/// Retrieves a single exam result by ID.
pub fn get_exam_result_by_id(conn: &Connection, id: i64) -> SqliteResult<Option<ExamResult>> {
    let mut stmt = conn.prepare(
        "SELECT id, student_account, total_questions, correct_count, score, answers_json, ai_analysis, created_at
         FROM exam_results WHERE id = ?1"
    )?;

    let mut rows = stmt.query_map(params![id], |row| {
        Ok(ExamResult {
            id: row.get(0)?,
            student_account: row.get(1)?,
            total_questions: row.get(2)?,
            correct_count: row.get(3)?,
            score: row.get(4)?,
            answers_json: row.get(5)?,
            ai_analysis: row.get(6)?,
            created_at: row.get(7)?,
        })
    })?;

    match rows.next() {
        Some(result) => Ok(Some(result?)),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates an in-memory database with the students table for testing.
    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().expect("Failed to create in-memory DB");
        init_db(&conn).expect("Failed to init test DB");
        // Remove seeded data for controlled test environment.
        conn.execute("DELETE FROM students", []).unwrap();
        conn
    }

    #[test]
    fn test_add_and_get_student() {
        let conn = setup_test_db();

        add_student(&conn, "001", "Test Student", "testpass", 50)
            .expect("Failed to add student");

        let student = get_student(&conn, "001")
            .expect("Failed to get student")
            .expect("Student not found");

        assert_eq!(student.account, "001");
        assert_eq!(student.name, "Test Student");
        assert_eq!(student.power, 50);
        // Password should be hashed, not stored in plaintext.
        assert_ne!(student.password_hash, "testpass");
        assert!(bcrypt::verify("testpass", &student.password_hash).unwrap());
    }

    #[test]
    fn test_update_student() {
        let conn = setup_test_db();

        add_student(&conn, "001", "Original", "pass1", 30).unwrap();
        update_student(&conn, "001", "Updated", Some("newpass"), 80).unwrap();

        let student = get_student(&conn, "001").unwrap().unwrap();
        assert_eq!(student.name, "Updated");
        assert_eq!(student.power, 80);
        assert!(bcrypt::verify("newpass", &student.password_hash).unwrap());
    }

    #[test]
    fn test_update_student_without_password_change() {
        let conn = setup_test_db();

        add_student(&conn, "001", "Original", "pass1", 30).unwrap();
        update_student(&conn, "001", "Updated", None, 80).unwrap();

        let student = get_student(&conn, "001").unwrap().unwrap();
        assert_eq!(student.name, "Updated");
        // Original password should still work.
        assert!(bcrypt::verify("pass1", &student.password_hash).unwrap());
    }

    #[test]
    fn test_delete_student() {
        let conn = setup_test_db();

        add_student(&conn, "001", "Student", "pass", 50).unwrap();
        delete_student(&conn, "001").unwrap();

        let result = get_student(&conn, "001").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_get_all_students() {
        let conn = setup_test_db();

        add_student(&conn, "001", "Alice", "pass", 50).unwrap();
        add_student(&conn, "002", "Bob", "pass", 70).unwrap();

        let students = get_all_students(&conn).unwrap();
        assert_eq!(students.len(), 2);
    }

    #[test]
    fn test_seed_data_on_first_launch() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let students = get_all_students(&conn).unwrap();
        assert_eq!(students.len(), 8);
    }

    #[test]
    fn test_seed_questions() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let questions = get_all_questions(&conn).unwrap();
        assert_eq!(questions.len(), 20);
    }

    #[test]
    fn test_verify_student_login_success() {
        let conn = setup_test_db();
        add_student(&conn, "001", "Alice", "secret123", 50).unwrap();

        let result = verify_student_login(&conn, "001", "secret123");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "Alice");
    }

    #[test]
    fn test_verify_student_login_wrong_password() {
        let conn = setup_test_db();
        add_student(&conn, "001", "Alice", "secret123", 50).unwrap();

        let result = verify_student_login(&conn, "001", "wrongpass");
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_student_login_no_such_account() {
        let conn = setup_test_db();

        let result = verify_student_login(&conn, "nonexistent", "pass");
        assert!(result.is_err());
    }

    #[test]
    fn test_save_and_get_exam_result() {
        let conn = setup_test_db();
        add_student(&conn, "001", "Alice", "pass", 50).unwrap();

        let result_id = save_exam_result(
            &conn, "001", 10, 7, 70.0,
            r#"[{"question_id":1,"student_answer":"A"}]"#,
        )
        .unwrap();

        let result = get_exam_result_by_id(&conn, result_id).unwrap().unwrap();
        assert_eq!(result.total_questions, 10);
        assert_eq!(result.correct_count, 7);
        assert_eq!(result.score, 70.0);

        // Test updating analysis.
        update_exam_analysis(&conn, result_id, "Excellent work!").unwrap();
        let updated = get_exam_result_by_id(&conn, result_id).unwrap().unwrap();
        assert_eq!(updated.ai_analysis, Some("Excellent work!".to_string()));
    }
}
