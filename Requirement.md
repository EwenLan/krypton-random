# 开发需求
krypton-random -- 一个课堂上用于抽取学生的工具，分为krypton-random-desktop用于在教室屏幕上展示程序抽取结果，krypton-random-remote提供远程控制功能。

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