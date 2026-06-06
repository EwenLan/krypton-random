"use client";

import { useState, useEffect, useCallback, useRef } from "react";

/** WebSocket message types received from the desktop server. */
type ServerMessage =
  | { type: "pick_result"; data: { account: string; name: string; power: number } | null }
  | { type: "students_list"; data: { account: string; name: string; power: number }[] }
  | { type: "error"; message: string };

/** WebSocket message sent to the desktop server to trigger a pick. */
interface PickMessage {
  type: "pick";
}

/** Possible connection states for the WebSocket. */
type ConnectionState = "connecting" | "connected" | "disconnected";

/**
 * Builds the WebSocket URL using the current page's host.
 * The protocol is always wss (the desktop serves HTTPS).
 */
function getWsUrl(): string {
  return `wss://${window.location.host}/ws`;
}

/**
 * Remote control page for Krypton Random.
 *
 * Connects to the desktop app's WebSocket server and provides
 * a mobile-friendly interface to trigger random student picks.
 */
export default function Home() {
  const [connectionState, setConnectionState] = useState<ConnectionState>("connecting");
  const [result, setResult] = useState<{
    account: string;
    name: string;
    power: number;
  } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [isPicking, setIsPicking] = useState(false);
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  /** Connect to the WebSocket server with automatic reconnection. */
  const connect = useCallback(() => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      return;
    }

    setConnectionState("connecting");

    const url = getWsUrl();
    const ws = new WebSocket(url);
    wsRef.current = ws;

    ws.onopen = () => {
      setConnectionState("connected");
      setError(null);
    };

    ws.onmessage = (event: MessageEvent) => {
      try {
        const msg: ServerMessage = JSON.parse(event.data as string);
        handleServerMessage(msg);
      } catch {
        // Ignore malformed messages.
      }
    };

    ws.onclose = () => {
      setConnectionState("disconnected");
      wsRef.current = null;

      // Reconnect after a delay.
      if (reconnectTimerRef.current === null) {
        reconnectTimerRef.current = setTimeout(() => {
          reconnectTimerRef.current = null;
          connect();
        }, 3000);
      }
    };

    ws.onerror = () => {
      // The onclose handler will fire after this.
    };
  }, []);

  /** Initial connection on mount, cleanup on unmount. */
  useEffect(() => {
    connect();

    return () => {
      if (reconnectTimerRef.current !== null) {
        clearTimeout(reconnectTimerRef.current);
      }
      wsRef.current?.close();
    };
  }, [connect]);

  /** Processes incoming server messages. */
  const handleServerMessage = useCallback((msg: ServerMessage) => {
    switch (msg.type) {
      case "pick_result": {
        setIsPicking(false);
        if (msg.data) {
          setResult(msg.data);
          setError(null);
        } else {
          setError("没有可抽取的学生");
        }
        break;
      }
      case "error": {
        setIsPicking(false);
        setError(msg.message);
        break;
      }
      default:
        break;
    }
  }, []);

  /** Sends a pick command to the desktop server. */
  const handlePick = useCallback(() => {
    if (connectionState !== "connected" || isPicking) {
      return;
    }

    const ws = wsRef.current;
    if (!ws || ws.readyState !== WebSocket.OPEN) {
      setError("未连接到服务器");
      return;
    }

    setIsPicking(true);
    setResult(null);
    setError(null);

    const message: PickMessage = { type: "pick" };
    ws.send(JSON.stringify(message));
  }, [connectionState, isPicking]);

  return (
    <div className="flex flex-col items-center justify-center min-h-screen bg-gradient-to-b from-slate-900 via-indigo-950 to-slate-900 text-white px-6 font-sans">
      {/* Header */}
      <div className="text-center mb-8">
        <h1 className="text-2xl font-bold tracking-tight">Krypton Random</h1>
        <p className="text-sm text-white/40 mt-1">课堂随机抽取 · 远程控制</p>
      </div>

      {/* Connection status indicator */}
      <div className="mb-8 flex items-center gap-2">
        <span
          className={`w-2.5 h-2.5 rounded-full ${
            connectionState === "connected"
              ? "bg-green-400"
              : connectionState === "connecting"
                ? "bg-amber-400 animate-pulse"
                : "bg-red-400"
          }`}
        />
        <span className="text-xs text-white/50">
          {connectionState === "connected"
            ? "已连接"
            : connectionState === "connecting"
              ? "连接中..."
              : "未连接"}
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
          <div className="text-lg text-red-400/80">{error}</div>
        ) : (
          <div className="text-lg text-white/20">点击按钮开始抽取</div>
        )}
      </div>

      {/* Pick button */}
      <button
        type="button"
        onClick={handlePick}
        disabled={connectionState !== "connected" || isPicking}
        className={`w-32 h-32 rounded-full flex items-center justify-center text-xl font-bold shadow-2xl transition-all duration-300 active:scale-95 ${
          connectionState !== "connected" || isPicking
            ? "bg-white/10 text-white/30 cursor-not-allowed"
            : "bg-gradient-to-br from-indigo-500 to-purple-600 text-white active:from-indigo-400 active:to-purple-500 shadow-indigo-500/25 cursor-pointer"
        }`}
      >
        {isPicking ? "..." : "抽取"}
      </button>

      {/* Reconnect button (shown when disconnected) */}
      {connectionState === "disconnected" && (
        <button
          type="button"
          onClick={connect}
          className="mt-4 px-4 py-2 rounded-lg bg-white/10 hover:bg-white/20 text-sm text-white/70 transition-colors cursor-pointer"
        >
          重新连接
        </button>
      )}
    </div>
  );
}
