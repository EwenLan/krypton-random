import { useState, useCallback } from "react";
import type { AppView } from "./types";
import { ContextMenuProvider } from "./components/ContextMenu";
import { Picker } from "./components/Picker";
import { StudentManager } from "./components/StudentManager";
import { SettingsPanel } from "./components/SettingsPanel";
import { ExamPanel } from "./components/ExamPanel";
import "./App.css";

/** Icons used for top bar navigation. Inlined SVG to avoid extra deps. */
const NAV_ITEMS: { view: AppView; label: string; icon: string }[] = [
  {
    view: "picker",
    label: "课堂抽取",
    icon: "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-2 15l-5-5 1.41-1.41L10 14.17l7.59-7.59L19 8l-9 9z",
  },
  {
    view: "student-manager",
    label: "学生管理",
    icon: "M16 11c1.66 0 2.99-1.34 2.99-3S17.66 5 16 5c-1.66 0-3 1.34-3 3s1.34 3 3 3zm-8 0c1.66 0 2.99-1.34 2.99-3S9.66 5 8 5C6.34 5 5 6.34 5 8s1.34 3 3 3zm0 2c-2.33 0-7 1.17-7 3.5V19h14v-2.5c0-2.33-4.67-3.5-7-3.5zm8 0c-.29 0-.62.02-.97.05 1.16.84 1.97 1.97 1.97 3.45V19h6v-2.5c0-2.33-4.67-3.5-7-3.5z",
  },
  {
    view: "settings",
    label: "远程控制",
    icon: "M1 9l2 2c4.97-4.97 13.03-4.97 18 0l2-2C17.93 4.02 6.07 4.02 1 9zm8 8l3 3 3-3c-1.65-1.66-4.34-1.66-6 0zm-6-6l2 2c2.76-2.76 7.24-2.76 10 0l2-2C13.14 7.14 5.86 7.14 3 11z",
  },
  {
    view: "exam",
    label: "考试",
    icon: "M19 3H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm-7 14l-5-5 1.41-1.41L12 14.17l4.59-4.58L18 11l-6 6z",
  },
];

/**
 * Root application component.
 *
 * Manages view routing between the picker, student manager, and settings panels.
 * Uses a persistent top navigation bar and a context menu triggered by right-click.
 */
function App() {
  const [currentView, setCurrentView] = useState<AppView>("picker");

  const navigateTo = useCallback((view: AppView) => {
    setCurrentView(view);
  }, []);

  const renderView = (): React.ReactNode => {
    switch (currentView) {
      case "picker":
        return <Picker />;
      case "student-manager":
        return <StudentManager />;
      case "settings":
        return <SettingsPanel />;
      case "exam":
        return <ExamPanel />;
    }
  };

  return (
    <ContextMenuProvider onNavigate={navigateTo}>
      <div className="flex flex-col h-screen bg-gradient-to-br from-slate-900 via-indigo-950 to-slate-900 text-white">
        {/* Top navigation bar */}
        <nav className="flex items-center justify-center gap-1 px-4 py-2 bg-black/30 backdrop-blur-sm border-b border-white/10 shrink-0">
          {NAV_ITEMS.map((item) => (
            <button
              key={item.view}
              type="button"
              onClick={() => navigateTo(item.view)}
              className={`flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-all duration-200 cursor-pointer ${
                currentView === item.view
                  ? "bg-white/15 text-white shadow-inner"
                  : "text-white/60 hover:text-white hover:bg-white/10"
              }`}
            >
              <svg
                className="w-5 h-5"
                fill="currentColor"
                viewBox="0 0 24 24"
              >
                <path d={item.icon} />
              </svg>
              {item.label}
            </button>
          ))}
        </nav>

        {/* Main content area */}
        <main className="flex-1 overflow-hidden">
          {renderView()}
        </main>
      </div>
    </ContextMenuProvider>
  );
}

export default App;
