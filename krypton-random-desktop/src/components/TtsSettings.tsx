import { useState, useEffect, useCallback } from "react";
import {
  type TtsSettings,
  loadTtsSettings,
  saveTtsSettings,
} from "../utils/tts-store";

/**
 * Settings panel for TTS (Text-to-Speech) configuration.
 *
 * Allows the teacher to:
 * - Enable/disable TTS voice announcement
 * - Set prefix and suffix text around the student name
 * - Adjust speech speed and volume
 */
/** Describes an available speech synthesis voice. */
interface VoiceOption {
  uri: string;
  name: string;
  lang: string;
}

export function TtsSettings() {
  const [settings, setSettings] = useState<TtsSettings>(loadTtsSettings);
  const [voices, setVoices] = useState<VoiceOption[]>([]);
  const [saved, setSaved] = useState(false);

  // Load settings + available voices on mount.
  useEffect(() => {
    setSettings(loadTtsSettings());

    const loadVoices = () => {
      const available = window.speechSynthesis.getVoices();
      if (available.length > 0) {
        setVoices(
          available.map((v) => ({
            uri: v.voiceURI,
            name: v.name,
            lang: v.lang,
          }))
        );
      }
    };

    loadVoices();
    window.speechSynthesis.onvoiceschanged = loadVoices;
    return () => {
      window.speechSynthesis.onvoiceschanged = null;
    };
  }, []);

  const update = useCallback(
    (partial: Partial<TtsSettings>) => {
      const next = { ...settings, ...partial };
      setSettings(next);
      saveTtsSettings(next);
      setSaved(true);
      setTimeout(() => setSaved(false), 1500);
    },
    [settings],
  );

  return (
    <div className="flex flex-col items-center h-full overflow-y-auto px-6 py-8">
      <div className="max-w-md w-full space-y-6">
        {/* Header */}
        <div className="text-center mb-4">
          <h2 className="text-xl font-semibold">语音播报设置</h2>
          <p className="text-sm text-white/40 mt-1">
            抽取学生后通过语音朗读姓名
          </p>
        </div>

        {/* ── Enable / Disable ───────────────────────────── */}
        <div className="bg-white/5 rounded-xl p-5 border border-white/10">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-sm font-medium">启用语音播报</p>
              <p className="text-xs text-white/40 mt-0.5">
                关闭后抽取学生不再朗读
              </p>
            </div>
            <button
              type="button"
              onClick={() => update({ enabled: !settings.enabled })}
              className={`relative w-12 h-7 rounded-full transition-colors cursor-pointer ${
                settings.enabled ? "bg-indigo-500" : "bg-white/20"
              }`}
            >
              <span
                className={`absolute top-0.5 left-0.5 w-6 h-6 rounded-full bg-white transition-transform ${
                  settings.enabled ? "translate-x-5" : "translate-x-0"
                }`}
              />
            </button>
          </div>
        </div>

        {/* ── Voice selection ─────────────────────────────── */}
        <div className="bg-white/5 rounded-xl p-5 border border-white/10">
          <p className="text-sm font-medium mb-3">播报音色</p>
          {voices.length === 0 ? (
            <p className="text-xs text-white/30">正在加载语音列表...</p>
          ) : (
            <select
              value={settings.voiceURI}
              onChange={(e) => update({ voiceURI: e.target.value })}
              className="w-full px-3 py-2.5 rounded-lg bg-slate-700 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors cursor-pointer"
            >
              <option value="" className="bg-slate-700 text-white">
                自动选择（优先中文）
              </option>
              {voices.map((v) => (
                <option
                  key={v.uri}
                  value={v.uri}
                  className="bg-slate-700 text-white"
                >
                  {v.name} ({v.lang})
                </option>
              ))}
            </select>
          )}
          <p className="text-xs text-white/30 mt-2">
            选择"自动"时将优先使用系统中文语音
          </p>
        </div>

        {/* ── Prefix / Suffix ────────────────────────────── */}
        <div className="bg-white/5 rounded-xl p-5 border border-white/10 space-y-4">
          <p className="text-sm font-medium">播报前缀与后缀</p>
          <p className="text-xs text-white/40 -mt-3">
            最终播报内容 = 前缀 + 姓名 + 后缀
          </p>

          <div>
            <label className="block text-xs text-white/50 mb-1">前缀</label>
            <input
              type="text"
              value={settings.prefix}
              onChange={(e) => update({ prefix: e.target.value })}
              placeholder="例如：本次抽中"
              className="w-full px-3 py-2 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
            />
          </div>

          <div>
            <label className="block text-xs text-white/50 mb-1">后缀</label>
            <input
              type="text"
              value={settings.suffix}
              onChange={(e) => update({ suffix: e.target.value })}
              placeholder="例如：同学，请回答问题"
              className="w-full px-3 py-2 rounded-lg bg-white/10 border border-white/10 text-white text-sm outline-none focus:border-indigo-400 transition-colors"
            />
          </div>

          {/* Preview */}
          <div className="bg-indigo-500/10 rounded-lg px-3 py-2 border border-indigo-500/20">
            <p className="text-xs text-white/40">预览</p>
            <p className="text-sm text-white/80">
              {settings.prefix || "(前缀)"}
              <span className="text-indigo-300 font-medium">[姓名]</span>
              {settings.suffix || "(后缀)"}
            </p>
          </div>
        </div>

        {/* ── Speed ──────────────────────────────────────── */}
        <div className="bg-white/5 rounded-xl p-5 border border-white/10">
          <div className="flex items-center justify-between mb-2">
            <p className="text-sm font-medium">语速</p>
            <span className="text-xs text-white/50 font-mono">
              {settings.speed.toFixed(1)}×
            </span>
          </div>
          <input
            type="range"
            min={0.5}
            max={2.0}
            step={0.1}
            value={settings.speed}
            onChange={(e) => update({ speed: Number(e.target.value) })}
            className="w-full h-2 rounded-full appearance-none bg-white/10 outline-none [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-4 [&::-webkit-slider-thumb]:h-4 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-indigo-400 [&::-webkit-slider-thumb]:cursor-pointer"
          />
          <div className="flex justify-between text-xs text-white/30 mt-1">
            <span>0.5× (慢)</span>
            <span>2.0× (快)</span>
          </div>
        </div>

        {/* ── Volume ─────────────────────────────────────── */}
        <div className="bg-white/5 rounded-xl p-5 border border-white/10">
          <div className="flex items-center justify-between mb-2">
            <p className="text-sm font-medium">音量</p>
            <span className="text-xs text-white/50 font-mono">
              {Math.round(settings.volume * 100)}%
            </span>
          </div>
          <input
            type="range"
            min={0}
            max={1}
            step={0.05}
            value={settings.volume}
            onChange={(e) => update({ volume: Number(e.target.value) })}
            className="w-full h-2 rounded-full appearance-none bg-white/10 outline-none [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-4 [&::-webkit-slider-thumb]:h-4 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-indigo-400 [&::-webkit-slider-thumb]:cursor-pointer"
          />
          <div className="flex justify-between text-xs text-white/30 mt-1">
            <span>0% (静音)</span>
            <span>100% (最大)</span>
          </div>
        </div>

        {/* Save indicator */}
        <p
          className={`text-center text-xs transition-opacity duration-300 ${
            saved ? "text-green-400 opacity-100" : "opacity-0"
          }`}
        >
          设置已保存
        </p>
      </div>
    </div>
  );
}
