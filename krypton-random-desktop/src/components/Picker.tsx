import { useState, useCallback, useRef, useEffect } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { StudentInfo } from "../types";
import { loadTtsSettings, buildTtsText } from "../utils/tts-store";

/** Duration of the "rolling" animation phase in milliseconds. */
const ROLL_DURATION_MS = 2000;

/** Interval between name switches during the rolling phase in milliseconds. */
const ROLL_INTERVAL_MS = 80;

/** Text displayed when no eligible students exist. */
const NO_STUDENTS_MESSAGE = "没有可抽取的学生";

/**
 * Speaks the given text aloud using the system Web Speech API.
 *
 * Settings (enabled, prefix, suffix, speed, volume) are read from localStorage
 * and applied immediately.
 */
function log(msg: string) {
  invoke("debug_log", { message: `[TTS] ${msg}` }).catch(() => {});
}

function speakStudentName(name: string): void {
  const tts = loadTtsSettings();
  log(`Settings: enabled=${tts.enabled} speed=${tts.speed} vol=${tts.volume}`);

  if (!tts.enabled) {
    log("Disabled, skipping.");
    return;
  }

  const text = buildTtsText(name, tts);
  log(`Speaking: "${text}"`);

  window.speechSynthesis.cancel();

  const utterance = new SpeechSynthesisUtterance(text);
  utterance.rate = tts.speed;
  utterance.volume = tts.volume;

  utterance.onstart = () => log("Playback started");
  utterance.onend = () => log("Playback finished");
  // "interrupted" is expected — it's caused by our own cancel() call
  // stopping the previous utterance before starting the new one.
  utterance.onerror = (e) => {
    if (e.error !== "interrupted") {
      log(`Playback error: ${e.error}`);
    }
  };

  const voices = window.speechSynthesis.getVoices();
  log(`Available voices: ${voices.length}`);

  for (const v of voices) {
    log(`  Voice: ${v.name} (${v.lang}) local=${v.localService} default=${v.default}`);
  }

  // Use the user-selected voice, or auto-select Chinese if not set.
  if (tts.voiceURI) {
    const selected = voices.find((v) => v.voiceURI === tts.voiceURI);
    if (selected) {
      utterance.voice = selected;
      log(`Selected: ${selected.name} (${selected.lang})`);
    }
  }
  if (!utterance.voice) {
    const chineseVoice = voices.find(
      (v) => v.lang.startsWith("zh") && v.localService
    );
    if (chineseVoice) {
      utterance.voice = chineseVoice;
      log(`Auto-selected: ${chineseVoice.name} (${chineseVoice.lang})`);
    } else {
      log("No Chinese voice found, using default");
    }
  }

  if (voices.length === 0) {
    // The voices list loads asynchronously. onvoiceschanged can fire
    // multiple times during initialization (once per voice package),
    // so we guard with a flag to avoid speaking the same utterance twice.
    log("Voices not loaded yet, waiting for onvoiceschanged...");
    let spoken = false;
    window.speechSynthesis.onvoiceschanged = () => {
      if (spoken) return;
      spoken = true;
      const updated = window.speechSynthesis.getVoices();
      log(`Voices loaded (delayed): ${updated.length}`);
      // Use user-selected voice or auto-select Chinese.
      if (tts.voiceURI) {
        const sel = updated.find((v) => v.voiceURI === tts.voiceURI);
        if (sel) utterance.voice = sel;
      }
      if (!utterance.voice) {
        const cn = updated.find((v) => v.lang.startsWith("zh") && v.localService);
        if (cn) utterance.voice = cn;
      }
      window.speechSynthesis.speak(utterance);
    };
    return;
  }

  window.speechSynthesis.speak(utterance);
}

/** Minimal data needed from a remote pick event. */
interface RemotePickPayload {
  account: string;
  name: string;
  power: number;
}

/**
 * Main picker component.
 *
 * Displays a prominent "Pick" button and an animated result area.
 * Supports local picks (button click / Space key) and remote picks
 * (triggered by the remote control page via Tauri events).
 */
export function Picker() {
  const [isRolling, setIsRolling] = useState(false);
  const [displayName, setDisplayName] = useState<string | null>(null);
  const [result, setResult] = useState<StudentInfo | null>(null);

  // Refs for synchronous access across closures — avoids stale closure bugs.
  const isRollingRef = useRef(false);
  const rollTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);
  // Cached student names for the rolling display, updated on each fetch.
  const studentNamesRef = useRef<string[]>([NO_STUDENTS_MESSAGE]);

  /** Safely stops the rolling interval and updates the rolling state. */
  const stopRolling = useCallback(() => {
    if (rollTimerRef.current !== null) {
      clearInterval(rollTimerRef.current);
      rollTimerRef.current = null;
    }
    isRollingRef.current = false;
    setIsRolling(false);
  }, []);

  /**
   * Runs the slot-machine rolling animation, then shows the final result.
   *
   * Accepts an optional pre-determined result (from remote picks).
   * When `preResult` is `null`, a pick is done after the rolling animation.
   * When `preResult` is provided (remote pick), it's shown after rolling.
   */
  const startRolling = useCallback(
    (preResult: StudentInfo | null) => {
      if (isRollingRef.current) {
        return;
      }

      // Mark rolling synchronously so concurrent events are blocked.
      isRollingRef.current = true;
      setIsRolling(true);
      setResult(null);

      // Use cached names if available, otherwise fetch fresh.
      const doRoll = (names: string[]) => {
        const namesToRoll = names.length > 0 ? names : [NO_STUDENTS_MESSAGE];

        let rollIndex = 0;
        const rollStart = Date.now();

        rollTimerRef.current = setInterval(() => {
          // Guard: clearInterval does not cancel already-queued callbacks.
          // If stopRolling() already ran (e.g., from a concurrent event),
          // skip this tick to avoid double-finalizing.
          if (rollTimerRef.current === null) return;

          rollIndex = (rollIndex + 1) % namesToRoll.length;
          setDisplayName(namesToRoll[rollIndex]);

          if (Date.now() - rollStart >= ROLL_DURATION_MS) {
            stopRolling();

            if (preResult) {
              setDisplayName(preResult.name);
              setResult(preResult);
              speakStudentName(preResult.name);
            } else {
              invoke<StudentInfo>("pick_student")
                .then((picked) => {
                  setDisplayName(picked.name);
                  setResult(picked);
                  speakStudentName(picked.name);
                })
                .catch((err: string) => {
                  setDisplayName(err);
                });
            }
          }
        }, ROLL_INTERVAL_MS);
      };

      // Fetch student list for the rolling animation.
      invoke<StudentInfo[]>("get_students")
        .then((students) => {
          const names = students
            .filter((s) => s.power > 0)
            .map((s) => s.name);
          studentNamesRef.current = names;
          doRoll(names);
        })
        .catch(() => {
          doRoll(studentNamesRef.current);
        });
    },
    [stopRolling],
  );

  /** Handles the local pick button (or Space key). */
  const handlePick = useCallback(() => {
    startRolling(null);
  }, [startRolling]);

  // ── Remote pick event listener (registered once) ──────────────
  useEffect(() => {
    let unlistenFn: (() => void) | null = null;

    listen<RemotePickPayload | null>("pick-result", (event) => {
      const payload = event.payload;
      if (payload) {
        startRolling({
          account: payload.account,
          name: payload.name,
          power: payload.power,
        });
      }
    }).then((fn) => {
      unlistenFn = fn;
    });

    return () => {
      unlistenFn?.();
    };
  }, [startRolling]);

  // ── Space key shortcut ────────────────────────────────────────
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

  // ── Render ────────────────────────────────────────────────────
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
