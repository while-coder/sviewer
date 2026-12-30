# SViewer

开发、运行和发布方式见[项目说明](../../README.md)。

- main.rs 管理应用、窗口、目录导航、后台解码和邻图预载。
- ui.rs 和 actions.rs 负责 GPUI 界面、事件和后台任务。
- decode.rs、decode/ 和 formats.rs 负责图片读取、显示像素和格式清单。
- edit/ 负责图像变换、标注绘制和编码保存。
- info.rs、labels.rs 和 geo.rs 负责 EXIF、GPS、中文标签及地名查询。
- system.rs 和 assoc.rs 负责设置、单实例、更新和 Windows 文件关联。

主窗口缓存最多三张图片，解码帧预算为 288 MB，单张主图可超出预算。预算不包含临时解码缓冲、编辑预览和显存。
