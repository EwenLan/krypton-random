import { useState, useCallback, type FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { StudentInfo } from "../types";

/** Props for the StudentForm component. */
interface StudentFormProps {
  /** Existing student when editing, null when adding. */
  student: StudentInfo | null;
  onClose: () => void;
  onSaved: () => void;
}

/**
 * Modal form for adding or editing a student.
 *
 * Handles validation and submits to the appropriate Tauri command
 * (`add_student` or `update_student`).
 */
export function StudentForm({ student, onClose, onSaved }: StudentFormProps) {
  const isEdit = student !== null;

  const [account, setAccount] = useState(student?.account ?? "");
  const [name, setName] = useState(student?.name ?? "");
  const [password, setPassword] = useState("");
  const [power, setPower] = useState(student?.power ?? 50);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const handleSubmit = useCallback(
    async (e: FormEvent) => {
      e.preventDefault();
      setError(null);

      // Client-side validation.
      if (!account.trim()) {
        setError("学号不能为空");
        return;
      }
      if (!name.trim()) {
        setError("姓名不能为空");
        return;
      }
      if (!isEdit && !password) {
        setError("密码不能为空");
        return;
      }
      if (power < 0 || power > 100) {
        setError("权重必须在 0-100 之间");
        return;
      }

      setSaving(true);

      try {
        if (isEdit) {
          await invoke("update_student", {
            account: account.trim(),
            name: name.trim(),
            password: password || null,
            power,
          });
        } else {
          await invoke("add_student", {
            account: account.trim(),
            name: name.trim(),
            password,
            power,
          });
        }
        onSaved();
      } catch (err) {
        setError(String(err));
      } finally {
        setSaving(false);
      }
    },
    [account, name, password, power, isEdit, onSaved],
  );

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
      <div className="bg-slate-800 rounded-xl p-6 max-w-md w-full mx-4 shadow-2xl border border-white/10">
        <h3 className="text-lg font-semibold mb-4">
          {isEdit ? "编辑学生" : "添加学生"}
        </h3>

        <form onSubmit={handleSubmit} className="flex flex-col gap-4">
          {/* Account field */}
          <div>
            <label className="block text-xs text-white/50 mb-1">学号</label>
            <input
              type="text"
              value={account}
              onChange={(e) => setAccount(e.target.value)}
              disabled={isEdit}
              className="w-full px-3 py-2 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors disabled:opacity-40 disabled:cursor-not-allowed"
              placeholder="输入学号"
            />
          </div>

          {/* Name field */}
          <div>
            <label className="block text-xs text-white/50 mb-1">姓名</label>
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="w-full px-3 py-2 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
              placeholder="输入姓名"
            />
          </div>

          {/* Password field */}
          <div>
            <label className="block text-xs text-white/50 mb-1">
              {isEdit ? "新密码（留空则不修改）" : "密码"}
            </label>
            <input
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="w-full px-3 py-2 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
              placeholder={isEdit ? "留空不修改" : "输入密码"}
            />
          </div>

          {/* Power slider */}
          <div>
            <label className="block text-xs text-white/50 mb-1">
              权重：<span className="text-white font-medium">{power}</span>
            </label>
            <input
              type="range"
              min={0}
              max={100}
              value={power}
              onChange={(e) => setPower(Number(e.target.value))}
              className="w-full h-2 rounded-full appearance-none bg-white/10 outline-none [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-4 [&::-webkit-slider-thumb]:h-4 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-indigo-400 [&::-webkit-slider-thumb]:cursor-pointer"
            />
            <div className="flex justify-between text-xs text-white/30 mt-1">
              <span>0 (不参与)</span>
              <span>100 (最高)</span>
            </div>
          </div>

          {/* Error message */}
          {error && (
            <p className="text-red-400 text-sm bg-red-500/10 rounded-lg px-3 py-2">
              {error}
            </p>
          )}

          {/* Buttons */}
          <div className="flex justify-end gap-3 mt-2">
            <button
              type="button"
              onClick={onClose}
              disabled={saving}
              className="px-4 py-2 rounded-lg bg-white/10 hover:bg-white/20 text-sm transition-colors cursor-pointer"
            >
              取消
            </button>
            <button
              type="submit"
              disabled={saving}
              className="px-4 py-2 rounded-lg bg-indigo-500 hover:bg-indigo-400 text-sm font-medium transition-colors cursor-pointer disabled:opacity-50"
            >
              {saving ? "保存中..." : "保存"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
