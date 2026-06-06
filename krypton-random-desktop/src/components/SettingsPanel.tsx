import { useState, useEffect, useCallback } from "react";
import { QRCodeSVG } from "qrcode.react";
import { invoke } from "@tauri-apps/api/core";

/**
 * Settings panel that displays the remote control URL and a QR code.
 *
 * Mobile devices on the same LAN can scan the QR code or enter the URL
 * to access the remote control page.
 */
export function SettingsPanel() {
  const [serverUrl, setServerUrl] = useState<string>("");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    invoke<string>("get_server_url")
      .then(setServerUrl)
      .catch(() => setServerUrl("服务器未启动"));
  }, []);

  const handleCopy = useCallback(() => {
    if (!serverUrl) {
      return;
    }
    navigator.clipboard.writeText(serverUrl).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    });
  }, [serverUrl]);

  return (
    <div className="flex flex-col items-center justify-center h-full gap-8 px-6">
      <div className="text-center">
        <h2 className="text-xl font-semibold mb-2">远程控制</h2>
        <p className="text-sm text-white/40 max-w-md">
          同一局域网内的设备可扫描二维码或输入地址访问远程控制页面
        </p>
      </div>

      {/* QR Code */}
      <div className="p-4 bg-white rounded-2xl shadow-2xl">
        {serverUrl ? (
          <QRCodeSVG
            value={serverUrl}
            size={200}
            level="M"
            className="rounded-lg"
          />
        ) : (
          <div className="w-[200px] h-[200px] flex items-center justify-center text-slate-400 text-sm">
            加载中...
          </div>
        )}
      </div>

      {/* URL display + copy button */}
      <div className="flex items-center gap-3 max-w-md w-full">
        <input
          type="text"
          readOnly
          value={serverUrl}
          className="flex-1 px-4 py-2.5 rounded-lg bg-white/10 border border-white/10 text-white/80 text-sm outline-none text-center"
        />
        <button
          type="button"
          onClick={handleCopy}
          disabled={!serverUrl}
          className={`px-4 py-2.5 rounded-lg text-sm font-medium transition-all cursor-pointer ${
            copied
              ? "bg-green-500/20 text-green-300 border border-green-500/30"
              : "bg-white/10 hover:bg-white/20 text-white/70 border border-white/10"
          }`}
        >
          {copied ? "已复制" : "复制"}
        </button>
      </div>

      <p className="text-xs text-white/20">
        注意：手机需要与电脑连接同一网络，并信任自签名证书
      </p>
    </div>
  );
}
