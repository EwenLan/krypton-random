import {
  createContext,
  useContext,
  useState,
  useCallback,
  useRef,
  useEffect,
  type ReactNode,
  type MouseEvent as ReactMouseEvent,
} from "react";
import type { AppView } from "../types";

/** Menu item definition for the context menu. */
interface MenuItem {
  view: AppView;
  label: string;
}

/** The context menu items displayed on right-click. */
const MENU_ITEMS: MenuItem[] = [
  { view: "picker", label: "🎯 课堂抽取" },
  { view: "student-manager", label: "👥 学生管理" },
  { view: "remote", label: "📱 远程控制" },
  { view: "app-settings", label: "⚙️ 设置" },
];

/** Context value exposed by ContextMenuProvider. */
interface ContextMenuContextValue {
  onNavigate: (view: AppView) => void;
}

const ContextMenuContext = createContext<ContextMenuContextValue>({
  onNavigate: () => {},
});

/** Hook to access the navigation callback from any descendant component. */
export function useNavigate(): (view: AppView) => void {
  return useContext(ContextMenuContext).onNavigate;
}

/** Props for the ContextMenuProvider. */
interface ContextMenuProviderProps {
  children: ReactNode;
  onNavigate: (view: AppView) => void;
}

/**
 * Wraps the application to provide right-click context menu functionality.
 *
 * Right-clicking anywhere in the app shows a custom context menu that allows
 * navigation between the picker, student manager, and settings views.
 */
export function ContextMenuProvider({
  children,
  onNavigate,
}: ContextMenuProviderProps) {
  const [menuVisible, setMenuVisible] = useState(false);
  const [menuPosition, setMenuPosition] = useState({ x: 0, y: 0 });
  const menuRef = useRef<HTMLDivElement>(null);

  const handleContextMenu = useCallback(
    (event: ReactMouseEvent) => {
      event.preventDefault();
      setMenuPosition({ x: event.clientX, y: event.clientY });
      setMenuVisible(true);
    },
    [],
  );

  const dismissMenu = useCallback(() => {
    setMenuVisible(false);
  }, []);

  // Dismiss the menu on any click outside.
  useEffect(() => {
    if (!menuVisible) {
      return;
    }

    const handleClick = () => {
      dismissMenu();
    };

    // Use a small delay so the right-click event itself does not dismiss the menu.
    const timer = setTimeout(() => {
      document.addEventListener("click", handleClick);
    }, 0);

    return () => {
      clearTimeout(timer);
      document.removeEventListener("click", handleClick);
    };
  }, [menuVisible, dismissMenu]);

  // Dismiss on Escape key.
  useEffect(() => {
    if (!menuVisible) {
      return;
    }

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        dismissMenu();
      }
    };

    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, [menuVisible, dismissMenu]);

  const handleMenuItemClick = useCallback(
    (view: AppView) => {
      dismissMenu();
      onNavigate(view);
    },
    [dismissMenu, onNavigate],
  );

  // Clamp the menu position so it stays within the viewport.
  const clampedPosition = {
    x: Math.min(menuPosition.x, window.innerWidth - 200),
    y: Math.min(menuPosition.y, window.innerHeight - MENU_ITEMS.length * 44),
  };

  return (
    <ContextMenuContext.Provider value={{ onNavigate }}>
      <div onContextMenu={handleContextMenu} className="h-full">
        {children}
      </div>

      {menuVisible && (
        <div
          ref={menuRef}
          className="fixed z-50 min-w-[180px] rounded-xl bg-white/95 backdrop-blur-md shadow-2xl border border-white/20 py-1 overflow-hidden animate-fade-in"
          style={{ left: clampedPosition.x, top: clampedPosition.y }}
          role="menu"
        >
          {MENU_ITEMS.map((item) => (
            <button
              key={item.view}
              type="button"
              className="w-full text-left px-4 py-2.5 text-sm text-slate-800 hover:bg-indigo-50 hover:text-indigo-700 transition-colors duration-150 cursor-pointer flex items-center gap-2"
              onClick={() => handleMenuItemClick(item.view)}
              role="menuitem"
            >
              {item.label}
            </button>
          ))}
        </div>
      )}
    </ContextMenuContext.Provider>
  );
}
