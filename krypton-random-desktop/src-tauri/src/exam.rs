use rand::seq::SliceRandom;
use rusqlite::Connection;

use crate::db::{self, Question, StudentAnswer};

/// Selects `count` random questions from the question bank.
///
/// Returns fewer questions than requested if the bank has fewer total questions.
pub fn get_random_questions(conn: &Connection, count: i32) -> Result<Vec<Question>, String> {
    let all = db::get_all_questions(conn).map_err(|e| format!("获取题库失败: {}", e))?;

    if all.is_empty() {
        return Err("题库中没有题目".to_string());
    }

    let num = (count as usize).min(all.len());
    let mut rng = rand::thread_rng();
    let selected: Vec<Question> = all
        .choose_multiple(&mut rng, num)
        .cloned()
        .collect();

    Ok(selected)
}

/// Grades a set of student answers against the question bank's correct answers.
///
/// Returns a grading result containing: correct count, score (0-100), and per-question
/// results with the correct answer and correctness flag for each answer.
pub fn grade_answers(
    conn: &Connection,
    answers: &[StudentAnswer],
) -> Result<GradingResult, String> {
    let mut correct_count: i32 = 0;
    let total = answers.len() as i32;
    let mut graded: Vec<GradedAnswer> = Vec::new();

    for answer in answers {
        let question = db::get_question(conn, answer.question_id)
            .map_err(|e| format!("查询题目失败: {}", e))?
            .ok_or_else(|| format!("题目 ID {} 不存在", answer.question_id))?;

        let is_correct = answer.student_answer.trim().to_uppercase()
            == question.correct_answer.trim().to_uppercase();

        if is_correct {
            correct_count += 1;
        }

        graded.push(GradedAnswer {
            question_id: answer.question_id,
            student_answer: answer.student_answer.clone(),
            correct_answer: question.correct_answer.clone(),
            is_correct,
        });
    }

    let score = if total > 0 {
        (correct_count as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    Ok(GradingResult {
        correct_count,
        total_questions: total,
        score,
        graded_answers: graded,
    })
}

/// Represents the result of grading a set of student answers.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradingResult {
    pub correct_count: i32,
    pub total_questions: i32,
    pub score: f64,
    pub graded_answers: Vec<GradedAnswer>,
}

/// A single graded answer with correctness information.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradedAnswer {
    pub question_id: i64,
    pub student_answer: String,
    pub correct_answer: String,
    pub is_correct: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::init_db(&conn).unwrap();
        conn
    }

    #[test]
    fn test_get_random_questions_returns_correct_count() {
        let conn = setup();
        let questions = get_random_questions(&conn, 5).unwrap();
        assert_eq!(questions.len(), 5);
    }

    #[test]
    fn test_get_random_questions_clamped_to_bank_size() {
        let conn = setup();
        // Bank has 20 questions, requesting 100 should return 20.
        let questions = get_random_questions(&conn, 100).unwrap();
        assert_eq!(questions.len(), 20);
    }

    #[test]
    fn test_grade_all_correct() {
        let conn = setup();
        let questions = db::get_all_questions(&conn).unwrap().into_iter().take(5).collect::<Vec<_>>();

        let answers: Vec<StudentAnswer> = questions
            .iter()
            .map(|q| StudentAnswer {
                question_id: q.id,
                student_answer: q.correct_answer.clone(),
            })
            .collect();

        let result = grade_answers(&conn, &answers).unwrap();
        assert_eq!(result.correct_count, 5);
        assert_eq!(result.score, 100.0);
    }

    #[test]
    fn test_grade_all_wrong() {
        let conn = setup();
        let questions = db::get_all_questions(&conn).unwrap().into_iter().take(3).collect::<Vec<_>>();

        // Answer all with 'X' which is never correct.
        let answers: Vec<StudentAnswer> = questions
            .iter()
            .map(|q| StudentAnswer {
                question_id: q.id,
                student_answer: "X".to_string(),
            })
            .collect();

        let result = grade_answers(&conn, &answers).unwrap();
        assert_eq!(result.correct_count, 0);
        assert_eq!(result.score, 0.0);
    }
}
