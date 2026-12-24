# Arke Notes · 文件夹备注版

基于 [Koimsurai/Arke v0.14.1](https://github.com/Koimsurai/Arke/tree/v0.14.1) 的 Windows x64 非官方定制版。由 shaojiuli 于 2026-12-22 至 2026-12-24 修改，按 AGPL-3.0-only 发布。

**[下载 Windows x64 压缩包](https://github.com/shaojiuli/Arke/releases/download/notes-0.14.1-2/Arke-Notes-0.14.1-2-windows-x64.zip)** · [发布说明和校验文件](https://github.com/shaojiuli/Arke/releases/tag/notes-0.14.1-2)

## 0.14.1-2 启动修复

上一版在启动时需要从编译电脑读取着色器文件，换电脑后可能只有进程而没有窗口。新版将着色器预编译到程序中。升级时先彻底退出旧版，备份 data，再替换原目录中的 arke.exe。若没有可见窗口，可在旧目录的 PowerShell 中执行 `.\arke.exe --quit` 退出旧进程。

## 开始使用

1. 从系统托盘退出其他 Arke 实例。将压缩包完整解压到有写入权限的固定目录，保留同级的 `data` 文件夹，双击 `arke.exe`。本版为未签名的 Release 构建，已内嵌 DirectX 着色器，无需源码目录。
2. 切换到「详细信息」，右键单击列标题，勾选「备注」。备注列默认隐藏。开启「记住每个文件夹的视图」后，各目录分别记住显示状态。
3. 单击文件夹旁的「＋」或已有备注。按 Enter 保存，Esc 取消，清空再按 Enter 删除。普通文件不提供备注编辑。
4. 单击「备注」列头，有备注的文件夹按备注文字升序置顶，采用 Windows 的名称排序规则。相同备注和空白项目各自保留原顺序。再点一次恢复原来的排序。

## 其他改动

- 详细信息列表使用接近 Windows 资源管理器的字体和字号。浅色模式下文件名为纯黑，列表背景保持原样。侧边栏的字体和间距与列表协调。
- 选择「紧凑」密度后，文件列表右键菜单、顶部横向标签和标题栏占用更少空间。导航按钮与标签居中对齐。
- 将配置和备注保存在程序旁的 `data` 中。包内的 `data/windows-integration.enabled` 允许在「设置 → 集成」中按需开启 Windows 集成。文件夹接管、Win+E 等选项需要自行开启。

## 数据与更新

备注以明文存放在 `data/folder-notes.json`，按完整路径匹配，移动或重命名文件夹后不会自动跟随。首次保存时才创建该文件。请勿把私人数据目录发给别人。

更新前退出程序并备份整个 `data`。升级定制版时保留旧数据，不要用上游的可执行文件覆盖定制版。移动或删除程序前请先关闭已开启的系统集成。若只需要便携模式，关闭集成并退出后，移除 `data/windows-integration.enabled`，保留 `data` 目录。

## 源码与构建

[本版源码](https://github.com/shaojiuli/Arke/tree/notes-0.14.1-2) · [与上游基线的差异](https://github.com/shaojiuli/Arke/compare/0b1fadc8b8a0b0a384ff869d59c36f956847e65c...notes-0.14.1-2)

使用 Rust 1.100.0、Visual Studio 2022 C++ 构建工具和 Windows SDK，在 x64 开发者 PowerShell 中执行以下命令。

```powershell
git clone --branch notes-0.14.1-2 https://github.com/shaojiuli/Arke.git
Set-Location Arke
pwsh -NoProfile -File .\package-notes.ps1
```

脚本需要 Windows SDK 中的 fxc.exe。生成的 ZIP 和校验文件位于 `target/packages`。请勿分发 `target/debug` 中的程序。许可与归属见 LICENSE、NOTICE、THIRD_PARTY_LICENSES.md。
