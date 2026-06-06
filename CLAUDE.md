# 项目概览
krypton-random -- 一个课堂上用于抽取学生的工具

## 技术栈
- 语言：TypeScript, Rust
- 框架：Tauri + React

## 项目结构
├─krypton-random-desktop // 桌面端程序，用于在教室屏幕上显示
├─krypton-random-exam    // AI测评系统
└─krypton-random-remote  // 远端遥控页面，同一局域网内的手机访问页面可以遥控桌面端程序工作

## 代码风格与规范
- 类型：严格规范代码中定义的变量、结构体类型，避免强制转换、类型断言，TypeScript避免使用any类型，Rust代码避免自定义宏
- 导入顺序：标准库>第三方库>自定义库
- 注释：每个函数、方法在开头处简要描述功能，关键代码部分添加注释描述具体业务功能
- 规范：代码中避免出现魔鬼数字，避免注释代码，无效代码及时删除，完成每项小任务后及时在git提交代码并推送远端服务器

## 架构与设计约束
- 安全：涉及密码的部分遵循当前主流安全设计，禁止使用DES、MD5等不安全算法。服务端采用HTTPS链接，采用自签名证书
- 设计：这是一个演示项目，只需要实现必要的业务能力
- 架构：这是一个桌面程序，包括krypton-random-desktop桌面端程序，krypton-random-remote远端遥控页面，krypton-random-exam是AI测评系统