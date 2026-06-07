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

/// Initializes the database by creating the `students` table if it does not exist
/// and seeding sample data when the table is empty.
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

    // Seed sample data on first launch when the table is empty.
    let student_count: i64 = conn.query_row("SELECT COUNT(*) FROM students", [], |row| row.get(0))?;
    if student_count == 0 {
        seed_sample_data(conn)?;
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
}
