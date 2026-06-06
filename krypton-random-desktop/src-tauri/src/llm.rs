use crate::db::{ExamResult, Question};
use crate::exam::GradedAnswer;

/// Analyzes a student's exam results using the DeepSeek LLM API.
///
/// Sends all questions, student answers, and correct answers to the DeepSeek
/// chat completions endpoint and returns an AI-generated performance analysis
/// in markdown format.
///
/// # Arguments
/// * `api_key` — DeepSeek API key (sk-...)
/// * `student_name` — Display name of the student
/// * `questions` — All exam questions
/// * `graded_answers` — Student answers with correctness flags
/// * `exam_result` — Summary of the exam (score, counts)
pub fn analyze_exam(
    api_key: &str,
    student_name: &str,
    questions: &[Question],
    graded_answers: &[GradedAnswer],
    exam_result: &ExamResult,
) -> Result<String, String> {
    // Build a detailed prompt with all exam data.
    let mut exam_detail = String::new();
    for (i, ga) in graded_answers.iter().enumerate() {
        let question = questions.iter().find(|q| q.id == ga.question_id);
        let stem = question.map(|q| q.stem.as_str()).unwrap_or("(题目未找到)");
        exam_detail.push_str(&format!(
            "**第{}题** {}\n- 学生答案: {}\n- 正确答案: {}\n- 结果: {}\n\n",
            i + 1,
            stem,
            ga.student_answer,
            ga.correct_answer,
            if ga.is_correct { "✓ 正确" } else { "✗ 错误" },
        ));
    }

    let prompt = format!(
        "你是一位教育分析专家。请根据以下学生的考试情况，生成一份详细的分析报告。\n\n\
         **学生姓名**: {}\n\
         **考试成绩**: {:.0}/{} ({:.1}分)\n\n\
         **答题详情**:\n{}\n\
         请从以下几个方面进行分析（使用 Markdown 格式）：\n\
         1. 总体评价\n\
         2. 知识点掌握情况分析\n\
         3. 错误题目集中体现的问题\n\
         4. 针对性学习建议\n\
         5. 下一步提升计划",
        student_name,
        exam_result.correct_count,
        exam_result.total_questions,
        exam_result.score,
        exam_detail,
    );

    // Call DeepSeek API (OpenAI-compatible).
    let client = reqwest::blocking::Client::new();
    let request_body = serde_json::json!({
        "model": "deepseek-chat",
        "messages": [
            {
                "role": "system",
                "content": "你是一位专业的教育分析师，善于根据考试数据为学生提供个性化的学习建议。请使用中文回复，保持鼓励和建设性的语气。"
            },
            {
                "role": "user",
                "content": prompt
            }
        ],
        "temperature": 0.7,
        "max_tokens": 4096,
    });

    let response = client
        .post("https://api.deepseek.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .body(request_body.to_string())
        .send()
        .map_err(|e| format!("请求 DeepSeek API 失败: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().unwrap_or_default();
        return Err(format!("DeepSeek API 返回错误 ({}): {}", status, body));
    }

    let json: serde_json::Value = response
        .json()
        .map_err(|e| format!("解析 DeepSeek 响应失败: {}", e))?;

    let analysis = json["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("(API 返回了空的分析结果)")
        .to_string();

    Ok(analysis)
}
