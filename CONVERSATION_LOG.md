# Krypton Random — 对话与提示词汇总

## 项目概述

课堂随机抽取学生工具。Tauri v2 + React 19 桌面端，Next.js 16 移动端远程控制。

---

## 第一阶段：核心功能开发

### 需求分析

> 请你阅读Requirement.md，制定第一阶段的开发计划

- 分析 Requirement.md 和现有脚手架代码
- 制定 9 步实施计划：数据库 → 抽取引擎 → 前端基础 → Picker UI → 学生管理 → HTTPS 服务器 → 远程页面 → 二维码 → 构建脚本

### 实施过程

| 步骤 | 内容 | 关键文件 |
|------|------|---------|
| 1 | SQLite 数据库（students 表 + CRUD + bcrypt 密码哈希 + 种子数据） | `db.rs` |
| 2 | 加权随机抽取（power=0 排除，power 越高概率越大） | `picker.rs` |
| 3 | Tailwind CSS + 类型定义 + App 视图路由 | `App.tsx`, `types/index.ts` |
| 4 | 老虎机动画（framer-motion）+ 右键菜单 | `Picker.tsx`, `ContextMenu.tsx` |
| 5 | 学生增删改查 UI | `StudentManager.tsx`, `StudentForm.tsx` |
| 6 | HTTPS + WebSocket 服务器（axum + rustls + 自签名证书） | `server.rs`, `cert.rs` |
| 7 | Next.js 远程控制页面（静态导出 + REST API） | `krypton-random-remote/` |
| 8 | 二维码 + URL 显示 | `SettingsPanel.tsx` |
| 9 | 构建脚本 `publish.ps1` + 单元测试 | |

### 遇到的 Bug 及修复

#### Bug 1: tokio runtime 不存在
- **现象**: `thread panicked: there is no reactor running`
- **根因**: Tauri 主线程无 tokio runtime，`tokio::spawn` 失败
- **修复**: 改用 `std::thread::spawn` + 内部创建 tokio runtime

#### Bug 2: 远程页面无样式、按钮不工作
- **现象**: 页面 CSS/JS 全部 404
- **根因**: PowerShell `Copy-Item` 丢失 `_next/` 等 `_` 开头的目录
- **修复**: 使用 `robocopy` 或 Node.js `fs.cpSync` 复制构建产物

#### Bug 3: 桌面端不响应远程抽取
- **现象**: 手机点击抽取后桌面 UI 不更新
- **根因**: `Picker.tsx` 缺少 `listen("pick-result")` 事件监听
- **修复**: 添加 Tauri 事件监听器，使用 `useRef` 避免重新注册

#### Bug 4: 第二次远程抽取后桌面端卡住
- **现象**: 第一次正常，第二次不响应
- **根因**: `isRollingRef` 仅在 React 渲染时同步，`setIsRolling(false)` 异步
- **修复**: 重写为统一状态机，`stopRolling()` 中同步更新 ref

#### Bug 5: 局域网其他设备无法访问
- **现象**: 本机正常，手机打不开
- **根因**: Windows Defender 防火墙拦截 8443 端口
- **修复**: 启动时自动执行 `netsh advfirewall` 添加规则

#### Bug 6: 远程页面 WSS 连接被阻止
- **现象**: 页面一直显示"连接中..."
- **根因**: 移动浏览器阻止自签名证书的 `wss://` 连接
- **修复**: 改用 REST API（`POST /api/pick`）替代 WebSocket

#### Bug 7: rustls crypto provider panic
- **现象**: `Could not automatically determine CryptoProvider`
- **根因**: rustls 0.23 要求显式安装 crypto provider
- **修复**: `main.rs` 添加 `rustls::crypto::aws_lc_rs::default_provider().install_default()`

#### Bug 8: ServeDir 不返回 index.html
- **现象**: 访问 `/` 或 `/exam/` 返回 404
- **根因**: tower-http `ServeDir` 不自动为根路径返回 `index.html`
- **修复**: `route_service("/", ServeFile::new(...))` 显式注册根路径

#### Bug 9: bundle identifier 含下划线
- **现象**: `tauri build` 报错
- **根因**: `identifier: "com.ewen_.krypton-random-desktop"` 含 `_`
- **修复**: 改为 `com.ewen.krypton-random-desktop`

#### Bug 10: 端口被占用
- **现象**: `Port 1420 is already in use`
- **修复**: 终止残留进程

---

## 第二阶段：考试系统（已移除）

### 需求

> 请你阅读Requirement.md，实现第二阶段的开发需求

- 考试页面（URL + 二维码）
- 学生鉴权登录
- 随机抽题
- 自动评分
- DeepSeek API AI 分析

### 实施后移除

因为 `nest_service` + `ServeDir` 在 axum 0.7 中的兼容性问题，考试页面持续 500/404。最终完整移除。

---

## 密码字段移除

> 删除数据库中的password字段

- `students` 表移除 `password_hash` 列
- 删除 `bcrypt` 依赖
- `StudentForm` 移除密码输入框
- 添加 DB 迁移逻辑（`migrate_students_table`）兼容旧数据库

---

## TTS 语音播报功能

### 迭代过程

> 请你创建一个git分支，在新分支中增加TTS功能，在抽取到同学后，通过扬声器朗读学生姓名

#### 第1次：Web Speech API 基础实现
- `speakStudentName()` 使用 `SpeechSynthesisUtterance`
- 优先选择中文语音（`zh-*`）

#### 第2次：Edge TTS 升级尝试（失败）
> 我想优化TTS朗读的音色，是否有其他的实现方案 → 使用方案B（Edge TTS）

Edge TTS 尝试了 6 种方案，全部失败：

| 尝试 | 方式 | 失败原因 |
|------|------|---------|
| 1 | `fetch(Edge_TTS_URL)` 直接调用 | CORS 拦截 |
| 2 | `fetch(https://IP:8443/api/tts)` 代理 | 自签名证书 TLS 拒绝 |
| 3 | `reqwest` + `rustls-tls` | TLS provider 配置问题 |
| 4 | `reqwest` + `native-tls` (default features) | 同上 |
| 5 | `ureq` 3.x | API 不兼容（无 `send_string`） |
| 6 | PowerShell `Invoke-WebRequest` | **端点返回 404** |

**根本原因**：Edge TTS 端点已改用 WebSocket 协议，不再支持 HTTP POST。

#### 第3次：回退到 Web Speech API
- 删除所有 Edge TTS 代码
- 删除 `reqwest`/`ureq` 依赖
- Web Speech API 作为唯一 TTS 方案

### TTS 设置页面

> 请你在krypton-random-desktop增加设置页面，在设置中可以设置

新增 `"app-settings"` 视图：

| 设置项 | 说明 |
|--------|------|
| 启用语音播报 | 开关 |
| 前缀 | 姓名前文本 |
| 后缀 | 姓名后文本 |
| 语速 | 0.5× ~ 2.0× |
| 音量 | 0% ~ 100% |
| 音色选择 | 系统语音下拉列表 |

设置存储在 `localStorage`，即时生效，重启保留。

### TTS 相关 Bug

#### 第一次抽取播报两遍
- **现象**: 首次抽取播报两次，之后正常
- **根因**: `onvoiceschanged` 事件在初始化时触发多次（每加载一个语音包触发一次）
- **修复**: 添加 `spoken` 标志位，handler 只执行一次

#### 音色下拉列表看不清楚
- **现象**: 白色文字 + 白色背景
- **根因**: `<option>` 继承浏览器默认白色背景
- **修复**: 设置 `bg-slate-700 text-white`

#### interrupted 错误日志
- **现象**: 日志打印 `Playback error: interrupted`
- **根因**: `cancel()` 取消上一个语音时触发 `onerror("interrupted")`，是正常行为
- **修复**: 过滤掉 `interrupted` 错误，只记录真正的问题

---

## 老虎机动画卡住 Bug

> 当前老虎机动画有小概率会卡住，会停留在中间动画，不能显示最终的抽取结果

- **根因**: `clearInterval()` 只能取消未来的回调，已进入事件队列的回调仍执行
- **修复**: 在 interval 回调开头添加 `if (rollTimerRef.current === null) return;`

---

## 调试工具

> 请你告诉我如何打印程序的标准输出和标准错误输出

- Tauri v2 的 webview `console.log` 不会输出到终端
- 添加 `debug_log` Tauri 命令，前端通过 `invoke` 将日志转发到 Rust 终端（`eprintln!`）

---

## 构建

> 请你编写publish.ps1脚本，用于编译程序各个组件，并打包到一起，压缩为zip

- `publish.ps1`：构建远程页面 → 复制到 desktop → `tauri build --no-bundle` → 打包 zip
- 产物：`publish/krypton-random-v0.1.0.zip` (≈6.1 MB)

---

## 项目最终状态

### 代码结构

```
krypton-random/
├── krypton-random-desktop/         # Tauri 桌面程序
│   ├── src-tauri/src/
│   │   ├── main.rs, lib.rs         # 入口 + 配置
│   │   ├── db.rs                   # SQLite (students 表)
│   │   ├── picker.rs               # 加权随机抽取
│   │   ├── commands.rs             # Tauri 命令
│   │   ├── server.rs               # HTTPS 服务器
│   │   └── cert.rs                 # 自签名证书
│   └── src/
│       ├── App.tsx, types/index.ts
│       ├── components/
│       │   ├── Picker.tsx           # 抽取页面（含 TTS）
│       │   ├── ContextMenu.tsx      # 右键菜单
│       │   ├── StudentManager.tsx   # 学生管理
│       │   ├── StudentForm.tsx      # 学生表单
│       │   ├── SettingsPanel.tsx    # 远程控制 URL/二维码
│       │   └── TtsSettings.tsx      # TTS 设置
│       └── utils/
│           └── tts-store.ts         # TTS 设置存取
├── krypton-random-remote/          # Next.js 远程控制
├── publish.ps1                     # 构建脚本
├── DEVELOPMENT_LOG.md              # 开发日志
└── CONVERSATION_LOG.md             # 本文件
```

### 功能清单

1. 加权随机抽取 + 老虎机动画 + TTS 语音播报
2. 学生 CRUD 管理
3. HTTPS 服务器 + 自签名证书
4. 远程控制（移动端扫码）
5. TTS 设置（开关/前后缀/语速/音量/音色）
6. 右键菜单全局导航
7. 自动防火墙规则

### 测试覆盖

9 个 Rust 单元测试全部通过（db 5 + picker 4）
