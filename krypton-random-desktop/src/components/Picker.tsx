import { useState, useCallback, useRef, useEffect } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { StudentInfo } from "../types";

/** Duration of the "rolling" animation phase in milliseconds. */
const ROLL_DURATION_MS = 2000;

/** Interval between name switches during the rolling phase in milliseconds. */
const ROLL_INTERVAL_MS = 80;

/** Text displayed when no eligible students exist. */
const NO_STUDENTS_MESSAGE = "没有可抽取的学生";

/**
 * Main picker component.
 *
 * Displays a prominent "Pick" button and an animated result area.
 * Clicking the button (or pressing Space) starts a slot-machine-style
 * rolling animation that picks a student using weighted random selection.
 */
export function Picker() {
  const [isRolling, setIsRolling] = useState(false);
  const [displayName, setDisplayName] = useState<string | null>(null);
  const [result, setResult] = useState<StudentInfo | null>(null);
  const rollTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);
  // Keep a ref to isRolling so the event listener always reads the latest value.
  const isRollingRef = useRef(isRolling);
  isRollingRef.current = isRolling;

  const clearRollTimer = useCallback(() => {
    if (rollTimerRef.current !== null) {
      clearInterval(rollTimerRef.current);
      rollTimerRef.current = null;
    }
  }, []);

  /**
   * Starts the pick sequence: rolling animation followed by revealing the result.
   */
  const handlePick = useCallback(() => {
    if (isRolling) {
      return;
    }

    setIsRolling(true);
    setResult(null);

    // Refresh student list for the rolling animation.
    invoke<StudentInfo[]>("get_students")
      .then((students) => {
        // Filter eligible names for the rolling display.
        const eligibleNames = students
          .filter((s) => s.power > 0)
          .map((s) => s.name);

        const namesToRoll =
          eligibleNames.length > 0 ? eligibleNames : [NO_STUDENTS_MESSAGE];

        let rollIndex = 0;
        const rollStart = Date.now();

        // Rapidly cycle through names for the rolling effect.
        rollTimerRef.current = setInterval(() => {
          rollIndex = (rollIndex + 1) % namesToRoll.length;
          setDisplayName(namesToRoll[rollIndex]);

          // Stop rolling after the configured duration.
          if (Date.now() - rollStart >= ROLL_DURATION_MS) {
            clearRollTimer();

            // Fetch the actual pick result from the backend.
            invoke<StudentInfo>("pick_student")
              .then((picked) => {
                setDisplayName(picked.name);
                setResult(picked);
                setIsRolling(false);
              })
              .catch((err: string) => {
                setDisplayName(err);
                setResult(null);
                setIsRolling(false);
              });
          }
        }, ROLL_INTERVAL_MS);
      })
      .catch(() => {
        setDisplayName("加载学生数据失败");
        setIsRolling(false);
      });
  }, [isRolling, clearRollTimer]);

  // Listen for remote pick events triggered by the remote control page.
  useEffect(() => {
    let unlistenFn: (() => void) | null = null;

    listen<StudentInfo | null>("pick-result", (event) => {
      // Guard: skip if already rolling (use ref for latest value).
      if (isRollingRef.current) {
        return;
      }

      const picked = event.payload;

      // Fetch students for the rolling animation.
      invoke<StudentInfo[]>("get_students").then((students) => {
        const eligibleNames = students
          .filter((s) => s.power > 0)
          .map((s) => s.name);
        const namesToRoll =
          eligibleNames.length > 0 ? eligibleNames : [NO_STUDENTS_MESSAGE];

        setIsRolling(true);
        setResult(null);

        let rollIndex = 0;
        const rollStart = Date.now();

        rollTimerRef.current = setInterval(() => {
          rollIndex = (rollIndex + 1) % namesToRoll.length;
          setDisplayName(namesToRoll[rollIndex]);

          if (Date.now() - rollStart >= ROLL_DURATION_MS) {
            clearRollTimer();

            if (picked) {
              setDisplayName(picked.name);
              setResult(picked);
            } else {
              setDisplayName(NO_STUDENTS_MESSAGE);
              setResult(null);
            }
            setIsRolling(false);
          }
        }, ROLL_INTERVAL_MS);
      }).catch(() => {
        setDisplayName("加载学生数据失败");
      });
    }).then((fn) => {
      unlistenFn = fn;
    });

    return () => {
      unlistenFn?.();
    };
  }, []); // Empty deps — uses ref for latest state, listener is registered once.

  // Allow Space key to trigger pick.
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === " " && !isRolling) {
        e.preventDefault();
        handlePick();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [handlePick, isRolling]);

  return (
    <div className="flex flex-col items-center justify-center h-full gap-8 no-select">
      {/* Result display area */}
      <div className="flex flex-col items-center gap-4">
        <AnimatePresence mode="wait">
          {displayName !== null && (
            <motion.div
              key={displayName + (result ? "-result" : "-rolling")}
              initial={{ opacity: 0, y: 20, scale: 0.8 }}
              animate={{ opacity: 1, y: 0, scale: 1 }}
              exit={{ opacity: 0, y: -20, scale: 0.8 }}
              transition={{ duration: 0.4, ease: "easeOut" }}
              className="text-center"
            >
              <motion.div
                className={`text-5xl font-bold tracking-wide ${
                  result
                    ? "bg-gradient-to-r from-amber-400 via-orange-400 to-red-400 bg-clip-text text-transparent"
                    : isRolling
                      ? "text-white/50"
                      : "text-white/70"
                }`}
                animate={
                  result
                    ? {
                        scale: [1, 1.15, 1],
                      }
                    : {}
                }
                transition={
                  result ? { duration: 0.6, ease: "easeOut" } : {}
                }
              >
                {displayName}
              </motion.div>

              {/* Show account info when result is revealed */}
              {result && (
                <motion.p
                  initial={{ opacity: 0 }}
                  animate={{ opacity: 1 }}
                  transition={{ delay: 0.3, duration: 0.5 }}
                  className="mt-3 text-lg text-white/50"
                >
                  {result.account}
                </motion.p>
              )}
            </motion.div>
          )}
        </AnimatePresence>

        {/* Initial prompt when nothing has been picked yet */}
        {displayName === null && (
          <motion.p
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            className="text-2xl text-white/30 font-medium"
          >
            点击按钮抽取学生
          </motion.p>
        )}
      </div>

      {/* Pick button */}
      <motion.button
        type="button"
        onClick={handlePick}
        disabled={isRolling}
        whileHover={{ scale: 1.05 }}
        whileTap={{ scale: 0.95 }}
        className={`w-28 h-28 rounded-full flex items-center justify-center text-lg font-bold shadow-2xl transition-all duration-300 cursor-pointer border-2 ${
          isRolling
            ? "bg-white/10 border-white/20 text-white/40 cursor-not-allowed"
            : "bg-gradient-to-br from-indigo-500 to-purple-600 border-indigo-400/50 text-white hover:shadow-indigo-500/25 hover:from-indigo-400 hover:to-purple-500"
        }`}
      >
        {isRolling ? "..." : "抽取"}
      </motion.button>

      <p className="text-xs text-white/20">按空格键也可以抽取</p>
    </div>
  );
}
