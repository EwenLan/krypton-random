# 开发需求
krypton-random -- 一个课堂上用于抽取学生的工具，分为krypton-random-desktop用于在教室屏幕上展示程序抽取结果，krypton-random-remote提供远程控制功能。krypton-random-exam是AI测评系统。

## 第一阶段需求
krypton-remote-desktop需要实现以下能力：
1. 在屏幕进行抽取和展示抽取结果：这是一个演示程序，采用Tauri和React和其他主流、前沿的前端技术渲染，界面设计简洁、美观、有丰富的过渡动画。抽取功能是程序的首页，在右键菜单中进入程序的其他功能。抽取时，根据数据库中学生的权重抽取，当权重为0时不抽取该学生，权重分越高，被抽取的概率越大。
2. 连接SQLite数据库，数据库中是学生信息数据，数据表结构如下
```TypeScript:
interface StudentInfo {
    account: string,
    name: string,
    password: string,
    power: integer,
}
```
其中，`account`是学号，是学生数据的主键；`name`是学生姓名；`password`是密码；`power`是在抽取同学时的权重，取值为0-100。
3. 支持修改学生信息数据库，提供添加、删除学生信息、修改学生密码和权重的功能。
4. 支持HTTPS服务器，局域网的其他设备可以访问HTTPS服务器，进入krypton-random-remote提供的远程功能，krypton-random-desktop上展示远程控制页面的URL和二维码。

krypton-random-remote需要实现以下能力：
1. 支持远程控制抽取功能，在手机上可以控制krypton-remote-desktop的开始抽取，并且同步显示抽取结果。

## 第二阶段需求
krypton-random-desktop需要实现以下能力：
1. 新增考试功能，进入考试页面后显示考试网页的网站地址和二维码
2. 启动HTTPS服务器，显示krypton-random-exam提供的考试页面，并提供鉴权登录系统
3. 支持随机从题库中抽取选择题数量，通过AJAX返回到krypton-random-exam中作为考试题目
4. 支持考试结果评分，学生在krypton-random-exam完成作答后，将考试结果发送给krypton-random-desktop端，与题库中定义的答案对比后，将题目错误情况和评分返回给exam端
5. 支持调用LLM API分析学生答题情况，并生成学生考试结果报告。这里调用DeepSeek的API进行分析

krypton-random-exam需要实现以下能力：
1. 支持学生鉴权。页面打开后展示登录页面，学生输入学号和密码，发送给krypton-random-desktop提供的鉴权功能，如果鉴权通过进入考试页面
2. 支持考试页面。在鉴权通过后，展示考试内容，通过AJAX方式请求krypton-random-desktop返回指定数量的题目（考试题目都是四选一的选择题），学生可以在页面上作答并提交
3. 支持显示考试结果。提交答案后，krypton-random-desktop返回考试结果，在页面上展示作答情况
4. 支持显示AI分析结果。krypton-random-desktop调用LLM分析考试结果后，在界面上显示AI分析结果