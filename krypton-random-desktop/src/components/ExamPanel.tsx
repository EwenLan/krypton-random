import { useState, useEffect, useCallback } from "react";
import { QRCodeSVG } from "qrcode.react";
import { invoke } from "@tauri-apps/api/core";

/**
 * Exam panel for the teacher.
 *
 * Displays the exam web app URL + QR code for students to scan,
 * and allows the teacher to configure the number of exam questions.
 */
export function ExamPanel() {
  const [examUrl, setExamUrl] = useState<string>("");
  const [questionCount, setQuestionCount] = useState(10);
  const [copied, setCopied] = useState(false);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    invoke<string>("get_exam_url")
      .then(setExamUrl)
      .catch(() => setExamUrl("服务器未启动"));

    invoke<number>("get_question_count")
      .then(setQuestionCount)
      .catch(() => setQuestionCount(10));
  }, []);

  const handleSaveCount = useCallback(async () => {
    setSaving(true);
    try {
      await invoke("set_question_count", { count: questionCount });
    } catch {
      // Ignore errors from the command.
    } finally {
      setSaving(false);
    }
  }, [questionCount]);

  const handleCopy = useCallback(() => {
    if (!examUrl) {
      return;
    }
    navigator.clipboard.writeText(examUrl).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    });
  }, [examUrl]);

  return (
    <div className="flex flex-col items-center justify-center h-full gap-6 px-6">
      <div className="text-center">
        <h2 className="text-xl font-semibold mb-2">在线考试</h2>
        <p className="text-sm text-white/40 max-w-md">
          学生在同一局域网内扫描二维码或输入地址即可参加考试
        </p>
      </div>

      {/* QR Code */}
      <div className="p-4 bg-white rounded-2xl shadow-2xl">
        {examUrl ? (
          <QRCodeSVG
            value={examUrl}
            size={200}
            level="M"
            className="rounded-lg"
          />
        ) : (
          <div className="w-[200px] h-[200px] flex items-center justify-center text-slate-400 text-sm">
            加载中...
          </div>
        )}
      </div>

      {/* URL + copy */}
      <div className="flex items-center gap-3 max-w-md w-full">
        <input
          type="text"
          readOnly
          value={examUrl}
          className="flex-1 px-4 py-2.5 rounded-lg bg-white/10 border border-white/10 text-white/80 text-sm outline-none text-center"
        />
        <button
          type="button"
          onClick={handleCopy}
          disabled={!examUrl}
          className={`px-4 py-2.5 rounded-lg text-sm font-medium transition-all cursor-pointer ${
            copied
              ? "bg-green-500/20 text-green-300 border border-green-500/30"
              : "bg-white/10 hover:bg-white/20 text-white/70 border border-white/10"
          }`}
        >
          {copied ? "已复制" : "复制"}
        </button>
      </div>

      {/* Question count control */}
      <div className="flex flex-col items-center gap-3 p-4 rounded-xl bg-white/5 border border-white/10 max-w-md w-full">
        <label className="text-sm text-white/60">考试题目数量</label>
        <div className="flex items-center gap-3">
          <input
            type="range"
            min={1}
            max={50}
            value={questionCount}
            onChange={(e) => setQuestionCount(Number(e.target.value))}
            className="w-32 h-2 rounded-full appearance-none bg-white/10 outline-none [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-4 [&::-webkit-slider-thumb]:h-4 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-indigo-400 [&::-webkit-slider-thumb]:cursor-pointer"
          />
          <span className="text-white font-bold text-lg min-w-[2ch] text-center">
            {questionCount}
          </span>
        </div>
        <button
          type="button"
          onClick={handleSaveCount}
          disabled={saving}
          className="px-4 py-1.5 rounded-lg bg-indigo-500 hover:bg-indigo-400 text-xs font-medium transition-colors cursor-pointer disabled:opacity-50"
        >
          {saving ? "保存中..." : "应用"}
        </button>
      </div>

      <p className="text-xs text-white/20 max-w-xs text-center">
        注意：学生需要使用自己的学号和密码登录考试系统
      </p>
    </div>
  );
}
