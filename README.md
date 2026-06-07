# Krypton Random

课堂随机抽取学生工具。桌面端用于教室大屏展示，手机端扫码即可远程控制。

## 功能

- **加权随机抽取** — 老虎机动画，权重越高抽中概率越大（权重为 0 不参与）
- **学生管理** — 增删改查，学号 / 姓名 / 权重
- **TTS 语音播报** — 抽中后朗读学生姓名，可配置前缀后缀、语速、音量、音色
- **远程控制** — 手机扫码即可控制抽取，同一局域网内使用
- **自动 HTTPS** — 自签名证书，局域网设备扫码即可访问

## 技术栈

| 组件 | 技术 |
|------|------|
| 桌面框架 | Tauri v2 |
| 前端 | React 19 + TypeScript + Tailwind CSS 4 |
| 动画 | Framer Motion |
| 后端 | Rust (axum, rusqlite, rustls) |
| 数据库 | SQLite |
| 远程页面 | Next.js 16 (静态导出) |
| TTS | Web Speech API |

## 项目结构

```
krypton-random/
├── krypton-random-desktop/          # 桌面程序
│   ├── src-tauri/src/
│   │   ├── main.rs                  # 入口
│   │   ├── lib.rs                   # 应用配置 + 服务器启动
│   │   ├── db.rs                    # 数据库 (SQLite)
│   │   ├── picker.rs                # 加权随机算法
│   │   ├── commands.rs              # Tauri 命令
│   │   ├── server.rs                # HTTPS + WebSocket 服务器
│   │   └── cert.rs                  # 自签名证书
│   └── src/
│       ├── components/              # React 组件
│       └── utils/                   # 工具函数
├── krypton-random-remote/           # 远程控制页面 (Next.js)
├── publish.ps1                      # 构建打包脚本
└── Requirement.md                   # 需求文档
```

## 快速开始

### 环境要求

- [Node.js](https://nodejs.org/) ≥ 20
- [Yarn](https://yarnpkg.com/)
- [Rust](https://www.rust-lang.org/) ≥ 1.70
- Windows 10+ / macOS 12+ / Linux

### 开发模式

```powershell
# 1. 构建远程控制页面
cd krypton-random-remote
yarn install
yarn build

# 2. 复制到桌面端
node -e "const fs=require('fs');fs.rmSync('../krypton-random-desktop/src-tauri/remote-dist',{recursive:true,force:true});fs.cpSync('out','../krypton-random-desktop/src-tauri/remote-dist',{recursive:true})"

# 3. 启动桌面端（开发模式）
cd ../krypton-random-desktop
yarn install
npx tauri dev
```

### 生产构建

```powershell
.\publish.ps1
```

产物：`publish\krypton-random-v0.1.0.zip`（约 6 MB）

解压后运行 `krypton-random-desktop.exe` 即可。

## 使用说明

### 桌面端

1. 启动程序后默认显示**课堂抽取**页面
2. 点击「抽取」按钮或按空格键随机抽取学生
3. 右键任意位置可打开导航菜单
4. **学生管理**页面可增删改学生信息
5. **设置**页面可配置 TTS 语音播报
6. **远程控制**页面显示二维码和地址

### 手机端

1. 手机与电脑连接同一 Wi-Fi
2. 扫描桌面端二维码，或输入 `https://电脑IP:8443`
3. 首次打开需接受自签名证书（点击「高级」→「继续访问」）
4. 点击「抽取」按钮即可远程控制

### 快捷键

| 按键 | 功能 |
|------|------|
| 空格 | 在抽取页面触发抽取 |
| 右键 | 打开导航菜单 |

### 数据库位置

```
C:\Users\<用户名>\AppData\Roaming\com.ewen.krypton-random-desktop\krypton.db
```

可用 [DB Browser for SQLite](https://sqlitebrowser.org/) 直接打开。

### 防火墙

程序启动时自动添加 Windows 防火墙规则（端口 8443）。如提示权限不足，需手动允许。

## TTS 语音设置

在设置页面可配置：

- **启用/关闭** — 语音播报总开关
- **前缀/后缀** — 播报内容 = 前缀 + 姓名 + 后缀（如"本次抽中张三同学"）
- **语速** — 0.5× ~ 2.0×
- **音量** — 0% ~ 100%
- **音色** — 从系统已安装的语音中选择

Windows 10/11 预装 Microsoft Huihui、Kangkang、Yaoyao 三款中文语音。

## 许可证

MIT
