import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { StudentInfo } from "../types";
import { StudentForm } from "./StudentForm";

/**
 * Student management panel.
 *
 * Displays a table of all students with options to add, edit, or delete entries.
 */
export function StudentManager() {
  const [students, setStudents] = useState<StudentInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [showForm, setShowForm] = useState(false);
  const [editingStudent, setEditingStudent] = useState<StudentInfo | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<StudentInfo | null>(null);

  const fetchStudents = useCallback(() => {
    setLoading(true);
    invoke<StudentInfo[]>("get_students")
      .then(setStudents)
      .catch(() => setStudents([]))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    fetchStudents();
  }, [fetchStudents]);

  const handleAdd = () => {
    setEditingStudent(null);
    setShowForm(true);
  };

  const handleEdit = (student: StudentInfo) => {
    setEditingStudent(student);
    setShowForm(true);
  };

  const handleFormClose = () => {
    setShowForm(false);
    setEditingStudent(null);
  };

  const handleFormSaved = () => {
    handleFormClose();
    fetchStudents();
  };

  const handleDeleteConfirm = useCallback(() => {
    if (!deleteTarget) {
      return;
    }
    invoke("delete_student", { account: deleteTarget.account })
      .then(() => {
        setDeleteTarget(null);
        fetchStudents();
      })
      .catch(console.error);
  }, [deleteTarget, fetchStudents]);

  return (
    <div className="flex flex-col h-full p-6">
      {/* Header */}
      <div className="flex items-center justify-between mb-4 shrink-0">
        <h2 className="text-xl font-semibold">学生管理</h2>
        <button
          type="button"
          onClick={handleAdd}
          className="px-4 py-2 rounded-lg bg-indigo-500 hover:bg-indigo-400 text-white text-sm font-medium transition-colors cursor-pointer"
        >
          + 添加学生
        </button>
      </div>

      {/* Table */}
      <div className="flex-1 overflow-auto rounded-xl border border-white/10 bg-white/5 backdrop-blur-sm">
        {loading ? (
          <div className="flex items-center justify-center h-full text-white/40">
            加载中...
          </div>
        ) : students.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-white/40 gap-2">
            <p>暂无学生数据</p>
            <p className="text-sm">点击上方"添加学生"按钮开始</p>
          </div>
        ) : (
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-white/10 text-white/50">
                <th className="text-left px-4 py-3 font-medium">学号</th>
                <th className="text-left px-4 py-3 font-medium">姓名</th>
                <th className="text-left px-4 py-3 font-medium">权重</th>
                <th className="text-right px-4 py-3 font-medium">操作</th>
              </tr>
            </thead>
            <tbody>
              {students.map((student) => (
                <tr
                  key={student.account}
                  className="border-b border-white/5 hover:bg-white/5 transition-colors"
                >
                  <td className="px-4 py-3 text-white/70">{student.account}</td>
                  <td className="px-4 py-3">{student.name}</td>
                  <td className="px-4 py-3">
                    <div className="flex items-center gap-2">
                      <div className="w-24 h-1.5 rounded-full bg-white/10 overflow-hidden">
                        <div
                          className="h-full rounded-full bg-gradient-to-r from-indigo-400 to-purple-500 transition-all"
                          style={{ width: `${student.power}%` }}
                        />
                      </div>
                      <span className="text-white/50 text-xs">
                        {student.power}
                      </span>
                    </div>
                  </td>
                  <td className="px-4 py-3 text-right">
                    <button
                      type="button"
                      onClick={() => handleEdit(student)}
                      className="px-3 py-1 rounded-md text-xs font-medium text-indigo-300 hover:text-indigo-200 hover:bg-indigo-500/20 transition-colors cursor-pointer mr-1"
                    >
                      编辑
                    </button>
                    <button
                      type="button"
                      onClick={() => setDeleteTarget(student)}
                      className="px-3 py-1 rounded-md text-xs font-medium text-red-300 hover:text-red-200 hover:bg-red-500/20 transition-colors cursor-pointer"
                    >
                      删除
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {/* Student form modal */}
      {showForm && (
        <StudentForm
          student={editingStudent}
          onClose={handleFormClose}
          onSaved={handleFormSaved}
        />
      )}

      {/* Delete confirmation dialog */}
      {deleteTarget && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
          <div className="bg-slate-800 rounded-xl p-6 max-w-sm w-full mx-4 shadow-2xl border border-white/10">
            <h3 className="text-lg font-semibold mb-2">确认删除</h3>
            <p className="text-sm text-white/60 mb-6">
              确定要删除学生 <span className="text-white font-medium">{deleteTarget.name}</span>（{deleteTarget.account}）吗？此操作不可撤销。
            </p>
            <div className="flex justify-end gap-3">
              <button
                type="button"
                onClick={() => setDeleteTarget(null)}
                className="px-4 py-2 rounded-lg bg-white/10 hover:bg-white/20 text-sm transition-colors cursor-pointer"
              >
                取消
              </button>
              <button
                type="button"
                onClick={handleDeleteConfirm}
                className="px-4 py-2 rounded-lg bg-red-500 hover:bg-red-400 text-sm transition-colors cursor-pointer"
              >
                删除
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
