# Mister Download Manager macOS 版

[English](README.en.md) · [下载 Apple 芯片版](https://github.com/wxyanwu/misterdownloadmanager/releases/latest) · [更新记录](CHANGELOG.md)

这是 [Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager) 的 macOS 分支。它重新排版了 Mac 界面，补充了简体中文翻译，并通过本分支的 GitHub Release 提供独立的签名更新。你可以用它管理网页和浏览器下载、磁力链接、种子以及定时下载队列。

![0.5.4 的简体中文 Mac 主窗口，左侧显示分类，右侧显示演示下载任务](docs/images/macos-fork/main.webp)

## 此分支的改动

- **macOS 界面。** 主窗口采用紧凑工具栏和分类侧边栏。连接、代理、种子设置和计划任务等页面按用途分组，常用操作集中在各自的区域。
- **简体中文。** 补齐并统一了菜单、设置、下载对话框和提示文案。可在「查看 → 语言」切换。
- **独立更新。** macOS 应用从 `wxyanwu/misterdownloadmanager` 检查更新，安装前验证本分支签名的校验清单。
- **下载修复。** 0.5.4 合入六项上游修复，涉及移文件时的界面响应、进度刷新、慢盘写入及重连、MediaFire 和浏览器表单下载恢复。详见 [0.5.4 版本说明](https://github.com/wxyanwu/misterdownloadmanager/releases/tag/0.5.4)。

## 安装与升级

1. 在 [本分支最新发行页](https://github.com/wxyanwu/misterdownloadmanager/releases/latest) 下载文件名以 `macos-arm64-experimental.dmg` 结尾的安装包，适用于搭载 Apple 芯片的 Mac。
2. 打开 DMG，将 **Mister Download Manager** 拖入「应用程序」。
3. 已安装本分支的用户可进入「帮助 → 检查更新」，看到新版后点击「立即更新」。

已在 Apple 芯片 Mac 上实测通过应用内更新从 0.5.3 升到 0.5.4，原有下载记录和设置均保留。应用包使用 ad hoc 签名，更新器另行验证 Release 的 OpenPGP 签名和 SHA‑256 校验值。

## 开始使用

- **添加下载。** 在工具栏点击「添加 URL」，粘贴链接并选择保存位置。也可将链接拖入主窗口。
- **接收浏览器下载。** 在「设置 → 浏览器集成」查看支持的浏览器并测试集成。扩展安装方法见 [浏览器集成指南](docs/browser-integration.md)。
- **管理任务。** 在左侧按类别或状态筛选。可暂停、续传任务，或将任务加入队列并在「计划任务」中设定运行时间。
- **添加种子。** 使用工具栏的「添加种子」打开磁力链接或 `.torrent` 文件。在「种子设置」管理做种、网络和 Tracker 选项。

## macOS 界面截图

以下截图来自 0.5.4 的演示资料。

| 连接设置 | 代理设置 |
| --- | --- |
| ![连接设置按连接数、下载限制、DNS 和站点规则分组](docs/images/macos-fork/connection.webp) | ![代理设置按代理模式、诊断和网络适配器分组](docs/images/macos-fork/proxy.webp) |
| **种子设置** | **计划任务** |
| ![种子设置窗口，含做种、网络及 Tracker 与过滤标签页](docs/images/macos-fork/torrents.webp) | ![计划任务窗口，左侧为队列，右侧可设启动时间和完成操作](docs/images/macos-fork/scheduler.webp) |

## 文档与许可

- [上游项目介绍（英文）](UPSTREAM.md)
- [操作手册（英文）](docs/README.md) · [下载与连接设置](docs/connections-and-speed.md) · [队列与计划任务](docs/queues-and-scheduler.md)
- [macOS 构建脚本](tools/installer/build-macos.sh) · [更新记录](CHANGELOG.md)
- 原项目由 Ahmed Nefzaoui 和开源贡献者维护。本分支沿用 [GPL-3.0 或更新版本](LICENSE)，第三方素材与组件署名见 [ATTRIBUTION.md](ATTRIBUTION.md)。
