/** TTS settings persisted in localStorage. */
export interface TtsSettings {
  /** Whether TTS is enabled. */
  enabled: boolean;
  /** Text spoken before the student name. */
  prefix: string;
  /** Text spoken after the student name. */
  suffix: string;
  /** Speech rate: 0.5 (slow) to 2.0 (fast). Default 0.9. */
  speed: number;
  /** Speech volume: 0.0 (silent) to 1.0 (max). Default 1.0. */
  volume: number;
  /** URI of the preferred voice (empty = auto-select Chinese). */
  voiceURI: string;
}

const STORAGE_KEY = "krypton-tts-settings";

/** Default TTS settings. */
const DEFAULTS: TtsSettings = {
  enabled: true,
  prefix: "",
  suffix: "",
  speed: 0.9,
  volume: 1.0,
  voiceURI: "",
};

/** Reads TTS settings from localStorage, filling in defaults for missing keys. */
export function loadTtsSettings(): TtsSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return { ...DEFAULTS };
    const parsed = JSON.parse(raw) as Partial<TtsSettings>;
    return { ...DEFAULTS, ...parsed };
  } catch {
    return { ...DEFAULTS };
  }
}

/** Persists TTS settings to localStorage. */
export function saveTtsSettings(settings: TtsSettings): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
}

/** Builds the full spoken text from prefix + name + suffix. */
export function buildTtsText(name: string, settings: TtsSettings): string {
  const p = settings.prefix || "";
  const s = settings.suffix || "";
  return `${p}${name}${s}`;
}
