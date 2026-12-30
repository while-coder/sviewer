# SViewer 速阅

Rust + GPUI 桌面图片查看器。主窗口、编辑窗口和批量转换窗口共用原生解码、编辑和导出代码。项目入口在 [packages/gpui](packages/gpui)。

## 开发

使用当前稳定版 Rust 和对应平台的原生构建工具。Windows 使用 MSVC 和 Windows SDK，macOS 使用 Xcode。Linux 支持 X11 和 Wayland，构建依赖见 [发布工作流](.github/workflows/release.yml)。

在仓库根目录运行以下命令，最后的图片路径可省略。

```sh
cargo run --locked --manifest-path packages/gpui/Cargo.toml -- packages/gpui/icons/icon.png
cargo test --locked --manifest-path packages/gpui/Cargo.toml
cargo build --locked --release --manifest-path packages/gpui/Cargo.toml
```

VS Code 按 F5，Windows 选择 GPUI Debug · Windows，macOS 和 Linux 选择 GPUI Debug · macOS / Linux。调试器分别使用微软 C/C++ 扩展和 CodeLLDB。

## 操作

| 功能 | 操作 |
| --- | --- |
| 打开 | 拖入图片、按 O 或传入命令行路径 |
| 浏览 | 左右键切图，滚轮缩放，左键拖动 |
| 视图 | 0 适应窗口，1 原始大小，+ / - 缩放，F11 全屏 |
| 快速编辑 | R 顺时针旋转，M 镜像，Z 撤销，Y 重做 |
| 编辑 | E 打开独立窗口，支持裁剪、调整尺寸、画笔、矩形、椭圆和箭头 |
| 保存 | S 写回原图，Ctrl / Cmd + S 另存为 |
| 批量转换 | B 打开独立窗口，添加或拖入多张图片，选择输出目录、格式和 JPEG 质量 |
| 信息 | I 查看文件信息、EXIF 和 GPS |
| 删除 | Delete 或 Backspace 移入回收站 |
| 设置 | 逗号键打开设置，切换主题、透明背景、默认缩放、多开和删除确认 |

裁剪时先框选，拖动框内可移动，拖动边缘可改变大小。点击宽、高、X、Y 后输入数值，按 Enter 应用。编辑结果在保存后才会写入文件。

支持格式见 [formats.rs](packages/gpui/src/formats.rs)。HEIC 优先使用 Windows WIC 或 macOS Image I/O，系统无法解码时使用 heifer。GIF 和动画 WebP 可播放，另存为静态格式仅导出单帧。SVG 可查看和原样复制。未编辑时选择「保留原文件字节」可直接复制，批量转换遇到重名自动加数字后缀，单项失败继续执行。

## 设置与联网

设置保存在系统配置目录的 SViewer/settings.json。地图密钥保存在该本地文件中。默认关闭地名查询。启用后查看带 GPS 的照片信息会向所选地图服务发送坐标。点击地图链接会在默认浏览器打开对应坐标。

Windows 的「设置 → 格式关联」可注册当前程序，然后在系统默认应用中选择图片格式。多开设置下次启动生效。

## 发布

版本号由 [Cargo.toml](packages/gpui/Cargo.toml) 管理。推送匹配版本的 v 标签会触发三平台构建和发布。手动执行工作流仅构建并保存产物。打包入口位于 [packaging](packaging)，包括 Windows NSIS、macOS App / DMG 和 Linux deb / AppImage。

「关于速阅」通过 GitHub Releases 检查更新。工作流使用仓库密钥 SVIEWER_MINISIGN_KEY 签署各平台独立可执行文件，需配置与 [程序公钥](packages/gpui/src/system.rs) 配对的非交互式 Minisign 私钥。未配置时仅发布未签名产物，应用内安装会因缺少签名而停止。只读安装目录或系统包管理器安装的版本应通过原安装渠道升级。
