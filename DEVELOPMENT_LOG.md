# Krypton Random — 开发全过程记录

## 项目概述

**krypton-random** 是一个课堂随机抽取学生工具，由 Tauri v2 + React 19 桌面端和 Next.js 16 移动端远程控制页面组成。

- **仓库**: `https://github.com/EwenLan/krypton-random.git`
- **技术栈**: TypeScript + Rust (Tauri v2) + React 19 + Next.js 16 + Tailwind CSS 4
- **数据库**: SQLite (rusqlite)

---

## 项目结构

```
krypton-random/
├── krypton-random-desktop/     # Tauri 桌面程序
│   ├── src-tauri/src/
│   │   ├── main.rs             # 入口（含 rustls crypto provider 初始化）
│   │   ├── lib.rs              # Tauri app 配置 + HTTPS 服务器启动
│   │   ├── db.rs               # SQLite 数据库（students 表 CRUD）
│   │   ├── picker.rs           # 加权随机抽取算法
│   │   ├── commands.rs         # Tauri 命令（对接前端 invoke）
│   │   ├── server.rs           # Axum HTTPS + WebSocket 服务器
│   │   └── cert.rs             # 自签名证书生成
│   └── src/
│       ├── App.tsx             # 主布局（顶部导航 + 视图路由）
│       ├── types/index.ts      # TypeScript 类型定义
│       └── components/
│           ├── Picker.tsx       # 抽取页面（含老虎机动画）
│           ├── ContextMenu.tsx  # 右键菜单
│           ├── StudentManager.tsx # 学生管理表格
│           ├── StudentForm.tsx  # 添加/编辑学生表单
│           └── SettingsPanel.tsx # 远程控制 URL + 二维码
├── krypton-random-remote/      # Next.js 远程控制页面
│   └── app/
│       ├── layout.tsx
│       ├── page.tsx            # 单页远程控制（REST API）
│       └── globals.css
├── publish.ps1                 # 构建打包脚本
├── Requirement.md              # 需求文档
└── CLAUDE.md                   # 项目规范
```

---

## 第一阶段开发过程

### 需求分析

1. 桌面端：加权随机抽取学生（权重 0-100，0 不参与），美观 UI + 动画
2. SQLite 数据库存储学生信息（学号、姓名、密码、权重）
3. 学生管理：增删改查
4. HTTPS 服务器（自签名证书）+ 局域网远程控制 + 二维码显示
5. 远程端：移动端页面控制抽取并同步显示结果

### 实施步骤 (9 步)

| 步骤 | 内容 | 关键文件 |
|------|------|---------|
| 1 | SQLite 数据库层（students 表 + bcrypt 密码哈希 + CRUD） | `db.rs` |
| 2 | 加权随机抽取引擎（power=0 排除，power 越高概率越大） | `picker.rs` |
| 3 | 前端基础（Tailwind CSS 配置、类型定义、App 视图路由） | `App.tsx`, `types/index.ts` |
| 4 | 抽取页面 UI（framer-motion 老虎机动画 + 右键菜单） | `Picker.tsx`, `ContextMenu.tsx` |
| 5 | 学生管理 UI（表格 + 增删改表单 + 确认对话框） | `StudentManager.tsx`, `StudentForm.tsx` |
| 6 | HTTPS + WebSocket 服务器（axum + rustls + 自签名证书） | `server.rs`, `cert.rs` |
| 7 | 远程控制页面（Next.js 静态导出、REST API 调用） | `krypton-random-remote/app/page.tsx` |
| 8 | 二维码 + URL 显示 | `SettingsPanel.tsx` |
| 9 | 构建脚本 + 单元测试 | `publish.ps1` |

---

## 第二阶段开发过程（考试系统 — 已移除）

### 需求分析

1. 考试页面：显示考试网站地址和二维码
2. HTTPS 服务器托管考试页面 + 鉴权登录
3. 随机从题库抽题，通过 AJAX 返回
4. 自动评分（对比答案）
5. DeepSeek API AI 分析报告

### 实施内容

| 模块 | 新增内容 |
|------|---------|
| 数据库 | `questions` 表（20 道种子题）、`exam_results` 表 |
| Rust | `exam.rs`（随机抽题 + 阅卷）、`llm.rs`（DeepSeek API） |
| API | `/api/login`、`/api/exam/questions`、`/api/exam/submit`、`/api/exam/analysis` |
| 前端 | `ExamPanel.tsx`（考试二维码 + 题目数量）、`krypton-random-exam/` 项目 |

### 移除原因

静态文件服务（`nest_service` 路由 + `ServeDir`）在 axum 0.7 中存在兼容性问题，考试页面持续 500/404，最终决定完整移除考试功能。

---

## Bug 修复记录

### Bug 1: tokio runtime 不存在

**现象**: `thread 'main' panicked: there is no reactor running`

**原因**: `tokio::spawn` 需要 tokio runtime，但 Tauri 主线程没有。

**修复**: 改用 `std::thread::spawn` + 内部创建 tokio runtime：
```rust
std::thread::spawn(move || {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async move { /* server code */ });
});
```

### Bug 2: 远程页面无样式、按钮不工作

**现象**: 远程控制页面 CSS/JS 加载失败（404），页面无样式且按钮无反应。

**原因**: PowerShell `Copy-Item` 丢失了以 `_` 开头的目录（`_next/`、`_not-found/`），导致 Next.js 静态资源路径不匹配。

**修复**: 
1. 使用 Node.js `fs.cpSync` 或 `robocopy` 复制构建产物
2. 更新 `publish.ps1` 使用 robocopy：
```powershell
$robocopyArgs = @($RemoteOutDir, $RemoteDistDir, "/E", "/NFL", "/NDL", "/NJH", "/NJS")
```

### Bug 3: 桌面端不响应远程抽取

**现象**: 手机上点击抽取能看到结果，但桌面端 UI 不更新。

**原因**: `Picker.tsx` 缺少 Tauri 事件监听。服务器在远程抽取后发出 `pick-result` 事件，但前端没有监听。

**修复**: 添加 `listen("pick-result")` 事件监听器，使用 `useRef` 避免重新注册。

### Bug 4: 第二次远程抽取后桌面端卡住

**现象**: 第一次远程抽取正常，第二次桌面端不响应。

**原因**: `isRollingRef` 仅在 React 渲染时同步，`setIsRolling(false)` 是异步的。第二次事件在 React 重新渲染前到达时，ref 仍为 `true`，事件被跳过。

**修复**: 重写 Picker 组件为统一状态机 —— `stopRolling()` 中**同步**更新 `isRollingRef.current = false`。

### Bug 5: 其他设备无法访问 HTTPS 服务器

**现象**: 本机可访问 `https://localhost:8443`，局域网其他设备打不开。

**原因**: Windows Defender 防火墙拦截 8443 端口。

**修复**: 启动时自动添加防火墙规则（best-effort）：
```rust
netsh advfirewall firewall add rule name="Krypton Random HTTPS Server (8443)"
    dir=in action=allow protocol=TCP localport=8443 enable=yes
```

### Bug 6: 远程页面 WSS 连接被阻止

**现象**: 远程页面一直显示"连接中..."。

**原因**: 移动端浏览器阻止自签名证书的 `wss://` 连接。

**修复**: 远程页面改用 REST API（`POST /api/pick`）替代 WebSocket。REST 在自签名证书下工作可靠。

### Bug 7: rustls crypto provider panic

**现象**: `Could not automatically determine the process-level CryptoProvider`

**原因**: rustls 0.23 要求显式安装 crypto provider。`axum-server` 和 `reqwest` 都依赖 rustls。

**修复**: 在 `main.rs` 入口处安装：
```rust
rustls::crypto::aws_lc_rs::default_provider().install_default();
```

### Bug 8: ServeDir 不返回 index.html

**现象**: 访问 `/` 或 `/exam/` 返回 404。

**原因**: tower-http `ServeDir` 不自动为目录根路径返回 `index.html`。`append_index_html_on_directories` 只对子目录生效。`fallback(ServeFile::new(...))` 导致 500。

**修复**: 使用 `route_service("/", ServeFile::new("..."))` 显式注册根路径：
```rust
.route_service("/", tower_http::services::ServeFile::new(index_path))
.fallback_service(serve_dir)
```

### Bug 9: bundle identifier 含下划线

**现象**: `tauri build` 报错 `The bundle identifier string must contain only alphanumeric characters`

**原因**: `tauri.conf.json` 中 `identifier: "com.ewen_.krypton-random-desktop"` 包含下划线。

**修复**: 改为 `com.ewen.krypton-random-desktop`。

### Bug 10: 端口 1420 被占用

**现象**: `yarn tauri dev` 报 `Port 1420 is already in use`

**修复**: 终止残留进程 `Get-Process krypton-random-desktop | Stop-Process`。

---

## 密码字段移除

**决策**: 第二阶段考试系统需要密码鉴权功能，但移除考试功能后密码字段失去用途，且 Requirement.md 中虽定义了 password，但第一阶段实际未使用密码验证。最终决定删除。

**影响**:
- `students` 表移除 `password_hash` 列
- 删除 `bcrypt` 依赖
- `StudentForm` 移除密码输入框
- 测试从 10 个减为 9 个

---

## 最终项目状态

### 可用功能

1. **课堂抽取**: 加权随机选取，老虎机动画，空格快捷键
2. **学生管理**: 增删改查，权重 0-100 滑块
3. **远程控制**: HTTPS + 二维码，手机扫码即可控制
4. **右键菜单**: 全局右键导航

### 技术架构

```
HTTPS 服务器 (端口 8443)
├── GET  / → 远程控制页面 (static)
├── POST /api/pick → 触发抽取
├── GET  /api/students → 获取学生列表
└── WS   /ws → WebSocket (备用)
```

### 测试覆盖

| 模块 | 测试数 | 状态 |
|------|--------|------|
| db.rs | 5 | ✓ |
| picker.rs | 4 | ✓ |
| **总计** | **9** | **全部通过** |

### 构建产物

```
.\publish.ps1  →  publish\krypton-random-v0.1.0.zip (≈6 MB)
```

解压后包含：`krypton-random-desktop.exe` + `remote-dist/` + `README.txt`

---

## 关键设计决策

1. **不嵌入前端**: 使用 `cargo build --release` 而非 `tauri build`（无 MSI installer），通过 `frontendDist` 路径加载 Vite 构建产物
2. **静态文件服务**: `route_service` + `fallback_service(ServeDir)` 模式（避免 `nest_service` 的兼容性问题）
3. **远程通信**: REST API 为主（`/api/pick`），WebSocket 为备用（移动端自签名证书兼容性差）
4. **状态管理**: React useState + useRef（同步 ref 避免异步渲染导致的竞态条件）
5. **HTTPS 证书**: rcgen 自签名，首次生成后复用，存储在 app data 目录

---

## 已知限制

1. 自签名证书需用户在手机浏览器手动信任
2. 防火墙规则添加需管理员权限（否则需手动放行）
3. WebSocket 在部分移动浏览器上不可用（自签名证书限制）
4. 数据库文件在 app data 目录，卸载不会自动清理
