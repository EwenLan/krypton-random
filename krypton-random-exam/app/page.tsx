"use client";

import { useState, useCallback } from "react";

// ── Types ───────────────────────────────────────────────────

type PageState = "login" | "quiz" | "result" | "analysis";

interface StudentInfo {
  account: string;
  name: string;
  power: number;
}

interface QuestionItem {
  id: number;
  stem: string;
  option_a: string;
  option_b: string;
  option_c: string;
  option_d: string;
}

interface GradedAnswerItem {
  question_id: number;
  student_answer: string;
  correct_answer: string;
  is_correct: boolean;
}

interface ExamResultData {
  correct_count: number;
  total_questions: number;
  score: number;
  graded_answers: GradedAnswerItem[];
  result_id: number;
}

// ── Helpers ─────────────────────────────────────────────────

function apiUrl(path: string): string {
  return `${window.location.origin}${path}`;
}

// ── Component ───────────────────────────────────────────────

export default function Home() {
  const [pageState, setPageState] = useState<PageState>("login");

  // Login state.
  const [account, setAccount] = useState("");
  const [password, setPassword] = useState("");
  const [loginError, setLoginError] = useState<string | null>(null);
  const [loggingIn, setLoggingIn] = useState(false);
  const [student, setStudent] = useState<StudentInfo | null>(null);

  // Quiz state.
  const [questions, setQuestions] = useState<QuestionItem[]>([]);
  const [selectedAnswers, setSelectedAnswers] = useState<Record<number, string>>({});
  const [submitting, setSubmitting] = useState(false);

  // Result state.
  const [examResult, setExamResult] = useState<ExamResultData | null>(null);

  // Analysis state.
  const [apiKey, setApiKey] = useState("");
  const [analysis, setAnalysis] = useState<string | null>(null);
  const [analyzing, setAnalyzing] = useState(false);
  const [analysisError, setAnalysisError] = useState<string | null>(null);

  // ── Login ─────────────────────────────────

  const handleLogin = useCallback(async () => {
    if (!account.trim() || !password.trim()) {
      setLoginError("请输入学号和密码");
      return;
    }
    setLoggingIn(true);
    setLoginError(null);

    try {
      const res = await fetch(apiUrl("/api/login"), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ account: account.trim(), password }),
      });
      const data = await res.json();
      if (data.error) {
        setLoginError(data.error);
      } else {
        setStudent(data);
        // Fetch exam questions.
        const qRes = await fetch(apiUrl("/api/exam/questions"), {
          headers: { "Content-Type": "application/json" },
        });
        const qData = await qRes.json();
        if (qData.error) {
          setLoginError(qData.error);
        } else {
          setQuestions(qData.questions);
          setSelectedAnswers({});
          setPageState("quiz");
        }
      }
    } catch {
      setLoginError("无法连接到考试服务器");
    } finally {
      setLoggingIn(false);
    }
  }, [account, password]);

  // ── Answer selection ──────────────────────

  const selectAnswer = useCallback((questionId: number, option: string) => {
    setSelectedAnswers((prev) => ({ ...prev, [questionId]: option }));
  }, []);

  // ── Submit exam ───────────────────────────

  const handleSubmit = useCallback(async () => {
    if (!student) return;
    setSubmitting(true);

    const answers = questions.map((q) => ({
      question_id: q.id,
      student_answer: selectedAnswers[q.id] ?? "",
    }));

    try {
      const res = await fetch(apiUrl("/api/exam/submit"), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          student_account: student.account,
          answers,
        }),
      });
      const data = await res.json();
      if (data.error) {
        setLoginError(data.error);
      } else {
        setExamResult(data);
        setPageState("result");
      }
    } catch {
      setLoginError("提交失败，请检查网络连接");
    } finally {
      setSubmitting(false);
    }
  }, [student, questions, selectedAnswers]);

  // ── AI Analysis ───────────────────────────

  const handleAnalyze = useCallback(async () => {
    if (!student || !examResult || !apiKey.trim()) {
      setAnalysisError("请输入 DeepSeek API Key");
      return;
    }
    setAnalyzing(true);
    setAnalysisError(null);

    try {
      const res = await fetch(apiUrl("/api/exam/analysis"), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          result_id: examResult.result_id,
          student_name: student.name,
          api_key: apiKey.trim(),
        }),
      });
      const data = await res.json();
      if (data.error) {
        setAnalysisError(data.error);
      } else {
        setAnalysis(data.analysis);
        setPageState("analysis");
      }
    } catch {
      setAnalysisError("AI 分析请求失败");
    } finally {
      setAnalyzing(false);
    }
  }, [student, examResult, apiKey]);

  // ── Render ────────────────────────────────

  const optionLabels = ["A", "B", "C", "D"];

  return (
    <div className="min-h-screen bg-gradient-to-b from-slate-900 via-indigo-950 to-slate-900 text-white">
      <div className="max-w-2xl mx-auto px-4 py-8">
        {/* Header */}
        <div className="text-center mb-8">
          <h1 className="text-2xl font-bold">Krypton Random</h1>
          <p className="text-sm text-white/40 mt-1">
            {pageState === "login" && "学生登录"}
            {pageState === "quiz" && `考试中 — ${student?.name}`}
            {pageState === "result" && "考试成绩"}
            {pageState === "analysis" && "AI 学习分析"}
          </p>
        </div>

        {/* ── Login Page ───────────────────── */}
        {pageState === "login" && (
          <div className="animate-fade-in max-w-sm mx-auto">
            <div className="bg-white/5 rounded-xl p-6 border border-white/10 space-y-4">
              <div>
                <label className="block text-xs text-white/50 mb-1">学号</label>
                <input
                  type="text"
                  value={account}
                  onChange={(e) => setAccount(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && handleLogin()}
                  className="w-full px-3 py-2.5 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
                  placeholder="输入学号"
                />
              </div>
              <div>
                <label className="block text-xs text-white/50 mb-1">密码</label>
                <input
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && handleLogin()}
                  className="w-full px-3 py-2.5 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
                  placeholder="输入密码"
                />
              </div>
              {loginError && (
                <p className="text-red-400 text-sm bg-red-500/10 rounded-lg px-3 py-2">
                  {loginError}
                </p>
              )}
              <button
                type="button"
                onClick={handleLogin}
                disabled={loggingIn}
                className="w-full py-2.5 rounded-lg bg-indigo-500 hover:bg-indigo-400 text-sm font-medium transition-colors disabled:opacity-50 cursor-pointer"
              >
                {loggingIn ? "登录中..." : "登录"}
              </button>
            </div>
          </div>
        )}

        {/* ── Quiz Page ────────────────────── */}
        {pageState === "quiz" && (
          <div className="animate-fade-in space-y-6">
            {questions.map((q, i) => (
              <div
                key={q.id}
                className="bg-white/5 rounded-xl p-5 border border-white/10"
              >
                <p className="text-sm font-medium mb-3">
                  {i + 1}. {q.stem}
                </p>
                <div className="space-y-2">
                  {optionLabels.map((label) => {
                    const key = `option_${label.toLowerCase()}` as keyof QuestionItem;
                    const text = q[key] as string;
                    const isSelected = selectedAnswers[q.id] === label;
                    return (
                      <button
                        key={label}
                        type="button"
                        onClick={() => selectAnswer(q.id, label)}
                        className={`w-full text-left px-4 py-2.5 rounded-lg text-sm transition-all cursor-pointer border ${
                          isSelected
                            ? "bg-indigo-500/20 border-indigo-400/50 text-white"
                            : "bg-white/5 border-white/10 text-white/70 hover:bg-white/10"
                        }`}
                      >
                        <span className="font-medium mr-2">{label}.</span>
                        {text}
                      </button>
                    );
                  })}
                </div>
              </div>
            ))}

            <button
              type="button"
              onClick={handleSubmit}
              disabled={submitting}
              className="w-full py-3 rounded-xl bg-gradient-to-r from-indigo-500 to-purple-600 hover:from-indigo-400 hover:to-purple-500 text-sm font-bold transition-all disabled:opacity-50 cursor-pointer"
            >
              {submitting ? "提交中..." : "提交答案"}
            </button>
          </div>
        )}

        {/* ── Result Page ──────────────────── */}
        {pageState === "result" && examResult && (
          <div className="animate-fade-in space-y-6">
            {/* Score card */}
            <div className="bg-white/5 rounded-xl p-6 border border-white/10 text-center">
              <p className="text-5xl font-bold bg-gradient-to-r from-amber-400 to-orange-400 bg-clip-text text-transparent">
                {examResult.score.toFixed(0)}
                <span className="text-2xl text-white/40">分</span>
              </p>
              <p className="text-white/50 mt-2">
                答对 {examResult.correct_count}/{examResult.total_questions} 题
              </p>
            </div>

            {/* Per-question details */}
            {questions.map((q, i) => {
              const ga = examResult.graded_answers.find(
                (a) => a.question_id === q.id
              );
              return (
                <div
                  key={q.id}
                  className={`rounded-xl p-5 border ${
                    ga?.is_correct
                      ? "bg-green-500/5 border-green-500/20"
                      : "bg-red-500/5 border-red-500/20"
                  }`}
                >
                  <div className="flex items-start gap-2">
                    <span className="text-lg mt-0.5">
                      {ga?.is_correct ? "✓" : "✗"}
                    </span>
                    <div className="flex-1">
                      <p className="text-sm font-medium mb-2">
                        {i + 1}. {q.stem}
                      </p>
                      <p className="text-xs text-white/50">
                        你的答案:{" "}
                        <span
                          className={
                            ga?.is_correct ? "text-green-400" : "text-red-400"
                          }
                        >
                          {ga?.student_answer || "未作答"}
                        </span>
                        {!ga?.is_correct && (
                          <span className="text-green-400 ml-3">
                            正确答案: {ga?.correct_answer}
                          </span>
                        )}
                      </p>
                    </div>
                  </div>
                </div>
              );
            })}

            {/* AI Analysis section */}
            <div className="bg-white/5 rounded-xl p-5 border border-white/10 space-y-3">
              <p className="text-sm font-medium">AI 智能分析</p>
              <input
                type="password"
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                placeholder="输入 DeepSeek API Key (sk-...)"
                className="w-full px-3 py-2.5 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
              />
              {analysisError && (
                <p className="text-red-400 text-sm">{analysisError}</p>
              )}
              <button
                type="button"
                onClick={handleAnalyze}
                disabled={analyzing}
                className="w-full py-2.5 rounded-lg bg-indigo-500 hover:bg-indigo-400 text-sm font-medium transition-colors disabled:opacity-50 cursor-pointer"
              >
                {analyzing ? "分析中..." : "开始 AI 分析"}
              </button>
            </div>

            {/* Retry */}
            <button
              type="button"
              onClick={() => {
                setPageState("login");
                setExamResult(null);
                setQuestions([]);
              }}
              className="w-full py-2.5 rounded-lg bg-white/10 hover:bg-white/20 text-sm transition-colors cursor-pointer"
            >
              重新考试
            </button>
          </div>
        )}

        {/* ── Analysis Page ────────────────── */}
        {pageState === "analysis" && analysis && (
          <div className="animate-fade-in space-y-6">
            <div className="bg-white/5 rounded-xl p-6 border border-white/10 prose prose-invert prose-sm max-w-none">
              <div
                dangerouslySetInnerHTML={{ __html: formatMarkdown(analysis) }}
              />
            </div>

            <button
              type="button"
              onClick={() => {
                setPageState("login");
                setExamResult(null);
                setQuestions([]);
                setAnalysis(null);
              }}
              className="w-full py-2.5 rounded-lg bg-white/10 hover:bg-white/20 text-sm transition-colors cursor-pointer"
            >
              重新考试
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

/** Simple markdown-to-HTML converter for the analysis text. */
function formatMarkdown(md: string): string {
  let html = md
    // Bold
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    // Italic
    .replace(/\*(.+?)\*/g, "<em>$1</em>")
    // Headers
    .replace(/^### (.+)$/gm, "<h3 class='text-lg font-semibold mt-4 mb-2'>$1</h3>")
    .replace(/^## (.+)$/gm, "<h2 class='text-xl font-bold mt-4 mb-2'>$1</h2>")
    .replace(/^# (.+)$/gm, "<h1 class='text-2xl font-bold mt-4 mb-2'>$1</h1>")
    // Line breaks
    .replace(/\n\n/g, "</p><p class='mb-2'>")
    .replace(/\n/g, "<br/>");

  html = "<p class='mb-2'>" + html + "</p>";
  return html;
}
