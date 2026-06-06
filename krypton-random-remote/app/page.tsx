"use client";

import { useState, useCallback } from "react";

/** API response from POST /api/pick */
interface PickApiResponse {
  account?: string;
  name?: string;
  power?: number;
  error?: string;
}

/** Builds the base API URL using the current page's host. */
function getApiBase(): string {
  return `https://${window.location.host}`;
}

/**
 * Remote control page for Krypton Random.
 *
 * Uses REST API (POST /api/pick) to trigger random student picks
 * from a mobile device on the same LAN. REST works reliably even with
 * self-signed certificates, unlike WebSocket which mobile browsers
 * often block for wss:// connections.
 */
export default function Home() {
  const [result, setResult] = useState<{
    account: string;
    name: string;
    power: number;
  } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [isPicking, setIsPicking] = useState(false);
  const [serverOnline, setServerOnline] = useState<boolean | null>(null);

  /** Sends a pick request via REST API. */
  const handlePick = useCallback(async () => {
    if (isPicking) {
      return;
    }

    setIsPicking(true);
    setResult(null);
    setError(null);

    try {
      const response = await fetch(`${getApiBase()}/api/pick`, {
        method: "POST",
      });

      const data: PickApiResponse = await response.json();

      if (data.error) {
        setError(data.error);
        setServerOnline(true);
      } else if (data.name) {
        setResult({
          account: data.account ?? "",
          name: data.name,
          power: data.power ?? 0,
        });
        setServerOnline(true);
      }
    } catch (err) {
      setServerOnline(false);
      setError("无法连接到服务器，请确认电脑已启动并连接同一网络");
    } finally {
      setIsPicking(false);
    }
  }, [isPicking]);

  return (
    <div className="flex flex-col items-center justify-center min-h-screen bg-gradient-to-b from-slate-900 via-indigo-950 to-slate-900 text-white px-6 font-sans">
      {/* Header */}
      <div className="text-center mb-8">
        <h1 className="text-2xl font-bold tracking-tight">Krypton Random</h1>
        <p className="text-sm text-white/40 mt-1">课堂随机抽取 · 远程控制</p>
      </div>

      {/* Server status indicator */}
      <div className="mb-8 flex items-center gap-2">
        <span
          className={`w-2.5 h-2.5 rounded-full ${
            serverOnline === true
              ? "bg-green-400"
              : serverOnline === false
                ? "bg-red-400"
                : "bg-amber-400 animate-pulse"
          }`}
        />
        <span className="text-xs text-white/50">
          {serverOnline === true
            ? "已连接"
            : serverOnline === false
              ? "未连接"
              : "就绪"}
        </span>
      </div>

      {/* Result display */}
      <div className="mb-10 text-center min-h-[80px] flex flex-col items-center justify-center">
        {isPicking ? (
          <div className="text-3xl font-bold text-white/40 animate-pulse">
            抽取中...
          </div>
        ) : result ? (
          <div className="animate-fade-in">
            <div className="text-4xl font-bold bg-gradient-to-r from-amber-400 via-orange-400 to-red-400 bg-clip-text text-transparent">
              {result.name}
            </div>
            <p className="text-sm text-white/40 mt-2">{result.account}</p>
          </div>
        ) : error ? (
          <div className="text-base text-red-400/80 max-w-xs text-center">
            {error}
          </div>
        ) : (
          <div className="text-lg text-white/20">点击按钮开始抽取</div>
        )}
      </div>

      {/* Pick button */}
      <button
        type="button"
        onClick={handlePick}
        disabled={isPicking}
        className={`w-32 h-32 rounded-full flex items-center justify-center text-xl font-bold shadow-2xl transition-all duration-300 active:scale-95 ${
          isPicking
            ? "bg-white/10 text-white/30 cursor-not-allowed"
            : "bg-gradient-to-br from-indigo-500 to-purple-600 text-white active:from-indigo-400 active:to-purple-500 shadow-indigo-500/25 cursor-pointer"
        }`}
      >
        {isPicking ? "..." : "抽取"}
      </button>

      {/* Try-again hint when disconnected */}
      {serverOnline === false && (
        <p className="mt-6 text-xs text-white/30 max-w-xs text-center">
          提示：请确认手机与电脑连接同一Wi-Fi，且电脑端程序已启动
        </p>
      )}
    </div>
  );
}
