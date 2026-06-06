use rand::Rng;
use rusqlite::Connection;

use crate::db::{self, StudentInfo};

/// Picks a single student from the database using weighted random selection.
///
/// Students with `power == 0` are excluded from the pool.
/// Each student's probability of being selected is proportional to their `power` value.
///
/// Returns `None` when there are no eligible students (all have power 0 or the table is empty).
pub fn pick_student(conn: &Connection) -> Option<StudentInfo> {
    let students = db::get_all_students(conn).ok()?;

    // Filter out students with no selection weight.
    let eligible: Vec<&StudentInfo> = students.iter().filter(|s| s.power > 0).collect();

    if eligible.is_empty() {
        return None;
    }

    // Calculate the total weight across all eligible students.
    let total_weight: u64 = eligible.iter().map(|s| s.power as u64).sum();

    // Generate a random target in the range [0, total_weight).
    let mut rng = rand::thread_rng();
    let target: u64 = rng.gen_range(0..total_weight);

    // Walk through students, accumulating weight until we pass the target.
    let mut accumulated: u64 = 0;
    for student in &eligible {
        accumulated += student.power as u64;
        if accumulated > target {
            return Some((*student).clone());
        }
    }

    // Fallback — should never reach here if total_weight > 0.
    eligible.last().map(|s| (*s).clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    /// Creates an in-memory test database with a few students.
    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS students (
                account TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                password_hash TEXT NOT NULL,
                power INTEGER NOT NULL DEFAULT 0 CHECK(power >= 0 AND power <= 100)
            )",
            [],
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_pick_returns_none_when_no_students() {
        let conn = setup_test_db();
        let result = pick_student(&conn);
        assert!(result.is_none());
    }

    #[test]
    fn test_pick_returns_none_when_all_power_zero() {
        let conn = setup_test_db();
        db::add_student(&conn, "001", "Alice", "pass", 0).unwrap();
        db::add_student(&conn, "002", "Bob", "pass", 0).unwrap();

        let result = pick_student(&conn);
        assert!(result.is_none());
    }

    #[test]
    fn test_pick_excludes_zero_power_students() {
        let conn = setup_test_db();
        db::add_student(&conn, "001", "Zero", "pass", 0).unwrap();
        db::add_student(&conn, "002", "Hero", "pass", 1).unwrap();

        // Run multiple picks — should always return "Hero" since they're the only eligible.
        for _ in 0..10 {
            let result = pick_student(&conn).unwrap();
            assert_eq!(result.account, "002");
        }
    }

    #[test]
    fn test_pick_distribution_is_proportional() {
        let conn = setup_test_db();
        // Student A has 10x the weight of Student B.
        db::add_student(&conn, "A", "High", "pass", 100).unwrap();
        db::add_student(&conn, "B", "Low", "pass", 10).unwrap();

        let iterations: u32 = 10_000;
        let mut count_a = 0u32;
        let mut count_b = 0u32;

        for _ in 0..iterations {
            let result = pick_student(&conn).unwrap();
            match result.account.as_str() {
                "A" => count_a += 1,
                "B" => count_b += 1,
                _ => {}
            }
        }

        // Student A should be picked roughly 10x more than B (allow generous margin).
        let ratio = count_a as f64 / count_b.max(1) as f64;
        assert!(ratio > 5.0, "Expected A to be picked much more often than B, got ratio: {:.2}", ratio);
    }
}
