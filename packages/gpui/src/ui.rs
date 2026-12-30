mod controls;
use super::*;
use crate::actions::COLORS;

pub(super) const TOP: f32 = 56.;
const SIDE: f32 = 304.;
fn row() -> Div {
    div().flex().items_center().gap_1()
}
fn column() -> Div {
    div().flex().flex_col().gap_2()
}
fn button(id: &'static str, text: impl Into<SharedString>, cx: &Context<Viewer>) -> Stateful<Div> {
    div()
        .id(id)
        .cursor_pointer()
        .flex_none()
        .px_2()
        .py_1()
        .rounded_md()
        .hover(|s| s.bg(rgba(0x639afa35)))
        .active(|s| s.bg(rgba(0x639afa66)))
        .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
        .child(text.into())
}
fn primary(id: &'static str, text: &'static str, cx: &Context<Viewer>) -> Stateful<Div> {
    button(id, text, cx)
        .bg(rgb(0x245bcd))
        .text_color(rgb(0xffffff))
}
fn buttons(items: &[(&'static str, &'static str)], cx: &Context<Viewer>) -> Div {
    row()
        .flex_wrap()
        .children(items.iter().map(|&(id, t)| button(id, t, cx)))
}
fn toggle(label: &str, on: bool) -> String {
    format!("{label}    {}", if on { "开" } else { "关" })
}
impl Viewer {
    pub fn sidebar(&self) -> f32 {
        match self.work.panel {
            Panel::None | Panel::Menu => 0.,
            _ => SIDE,
        }
    }
    pub fn origin(&self, w: &Window) -> Point<Pixels> {
        let v = w.viewport_size();
        let scale = self.scale(w);
        let Some(img) = self.current() else {
            return Point::default();
        };
        let s = img.size(0);
        self.pan
            + point(
                (v.width - px(self.sidebar() + s.width.0 as f32 * scale)) / 2.,
                px(TOP) + (v.height - px(BAR + s.height.0 as f32 * scale)) / 2.,
            )
    }
    fn panel(&self, cx: &Context<Self>) -> Div {
        let work = &self.work;
        let s = &work.settings;
        let title = match work.panel {
            Panel::Edit => "编辑工具",
            Panel::Resize => "调整尺寸 · 像素",
            Panel::Crop => "裁剪 · 像素",
            Panel::Save => "另存为",
            Panel::Info => "图片信息",
            Panel::Settings => "设置",
            Panel::About => "关于速阅",
            Panel::Delete => "移入回收站",
            Panel::Batch => "输出选项",
            Panel::Formats => "格式关联",
            _ => "",
        };
        let mut body = column().w_full().px_5().py_4().child(
            row()
                .justify_between()
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .when(!matches!(work.panel, Panel::Edit | Panel::Batch), |r| {
                    r.child(controls::close(cx))
                }),
        );
        match work.panel {
            Panel::Edit => {
                body = body
                    .child(buttons(
                        &[("rotate", "旋转"), ("flip", "镜像"), ("resize", "调整尺寸")],
                        cx,
                    ))
                    .child(div().mt_3().child("在图片上拖动绘制"))
                    .child(
                        row().flex_wrap().children(
                            [
                                ("pan", "移动"),
                                ("crop", "裁剪"),
                                ("pen", "画笔"),
                                ("rect", "矩形"),
                                ("ellipse", "椭圆"),
                                ("arrow", "箭头"),
                            ]
                            .into_iter()
                            .map(|(id, t)| {
                                button(id, t, cx).when(
                                    id == work.tool || id == "pan" && work.tool.is_empty(),
                                    |b| b.bg(rgba(0x639afa55)),
                                )
                            }),
                        ),
                    )
                    .child(
                        row()
                            .child(
                                button("color", "● 颜色", cx).text_color(rgb(COLORS[work.color])),
                            )
                            .child(button("thinner", "−", cx))
                            .child(format!("{} px", work.width))
                            .child(button("thicker", "+", cx)),
                    )
                    .child(buttons(
                        &[
                            ("undo", "撤销"),
                            ("redo", "重做"),
                            ("clear_marks", "清空标记"),
                            ("reset", "重置"),
                        ],
                        cx,
                    ));
            }
            Panel::Resize | Panel::Crop => {
                body = body
                    .child("点击宽或高后输入数字，Tab 切换")
                    .child(
                        button("width", format!("宽   {}", work.size[0]), cx)
                            .when(work.field == 0, |b| b.bg(rgba(0x639afa44))),
                    )
                    .child(
                        button("height", format!("高   {}", work.size[1]), cx)
                            .when(work.field == 1, |b| b.bg(rgba(0x639afa44))),
                    )
                    .when(work.panel == Panel::Resize, |d| {
                        d.child(button("lock", toggle("锁定比例", work.locked), cx))
                    })
                    .when(work.panel == Panel::Crop, |d| {
                        d.child(button("left_edge", format!("X    {}", work.size[2]), cx))
                            .child(button("top_edge", format!("Y    {}", work.size[3]), cx))
                            .child("拖动选框内部移动，拖动边缘调整大小")
                    })
                    .child(primary("apply", "应用", cx));
            }
            Panel::Batch | Panel::Save => {
                if !work.batch && work.steps.is_empty() {
                    body = body.child(
                        button("original", "保留原文件字节", cx)
                            .when(work.original, |b| b.bg(rgba(0x639afa44))),
                    );
                }
                body =
                    body.child(row().flex_wrap().children(
                        pipeline::OUTPUTS.iter().enumerate().map(|(i, &ext)| {
                            button(ext, ext.to_uppercase(), cx)
                                .when((work.batch || !work.original) && work.format == i, |b| {
                                    b.bg(rgba(0x639afa55))
                                })
                        }),
                    ))
                    .child(
                        row()
                            .child("JPEG 质量")
                            .child(button("minus", "−", cx))
                            .child(work.quality.to_string())
                            .child(button("plus", "+", cx)),
                    );
                if work.batch {
                    body = body
                        .child(button("dir", "选择输出目录…", cx))
                        .child(
                            work.output
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or("原图所在目录".into()),
                        )
                        .child("同名文件自动添加数字后缀")
                        .child(primary("run", "开始转换", cx));
                } else {
                    body = body.child(primary("export", "选择保存位置…", cx))
                }
            }
            Panel::Info => {
                body = body.child(button("reveal", "在文件夹中显示", cx));
                if work.gps.is_some() {
                    body = body.child(buttons(
                        &[("map", "OSM"), ("amap", "高德"), ("baidu", "百度")],
                        cx,
                    ))
                }
                body = body.children(work.details.iter().map(|line| div().child(line.clone())));
            }
            Panel::Settings => return controls::settings(body, s, cx),
            Panel::Formats => {
                #[cfg(windows)]
                {
                    body = body
                        .child(primary("register", "注册并打开默认应用设置", cx))
                        .children(
                            assoc::status()
                                .into_iter()
                                .map(|a| div().child(format!("{}   {}", a.ext, a.app))),
                        );
                }
            }
            Panel::About => {
                body = body
                    .child(format!("SViewer   v{}", env!("CARGO_PKG_VERSION")))
                    .child("Rust  ·  GPUI")
                    .child(button("project", "GitHub 项目主页", cx))
                    .child(button("check", "检查更新", cx))
                    .when(work.update.is_some(), |d| {
                        d.child(primary("install", "下载并安装更新", cx))
                    });
            }
            Panel::Delete => {
                body = body
                    .child("将当前图片移入系统回收站？")
                    .child(buttons(&[("trash", "确认删除")], cx))
            }
            _ => {}
        }
        body
    }
    fn list(&self, cx: &Context<Self>) -> Stateful<Div> {
        let mut list = column().p_4().child("拖入图片或点击「添加图片」");
        for (i, path) in self.work.files.iter().enumerate() {
            let mut line = column()
                .p_2()
                .rounded_md()
                .bg(rgba(0x80808018))
                .child(path.display().to_string());
            if let Some(msg) = self.work.results.get(i) {
                line = line.child(msg.clone())
            }
            let mut entry = row();
            if let Some(image) = self.work.thumbnails.get(path) {
                entry = entry.child(
                    img(image.clone())
                        .w(px(88.))
                        .h(px(64.))
                        .object_fit(ObjectFit::Contain),
                )
            }
            list = list.child(
                entry.child(line.flex_1()).child(
                    div()
                        .id(("remove", i))
                        .cursor_pointer()
                        .p_2()
                        .child("移除")
                        .on_click(cx.listener(move |v, _, _, cx| {
                            if !v.work.busy {
                                let path = v.work.files.remove(i);
                                if let Some(img) = v.work.thumbnails.remove(&path) {
                                    cx.drop_image(img, None)
                                }
                                if v.work.results.len() > i {
                                    v.work.results.remove(i);
                                }
                                cx.notify();
                            }
                        })),
                ),
            )
        }
        div()
            .flex_1()
            .h_full()
            .id("files")
            .overflow_y_scroll()
            .child(list)
    }

    fn surface(&self, window: &Window, cx: &Context<Self>) -> Div {
        let scale = self.scale(window);
        let mut area = div()
            .relative()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    if !v.work.editor {
                        v.work.panel = Panel::Menu;
                        v.work.menu = e.position;
                        cx.notify()
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, window, cx| {
                    if v.start_crop(e.position, window) {
                        return;
                    }
                    if v.work.panel == Panel::Menu {
                        v.work.panel = Panel::None;
                        cx.notify();
                        return;
                    }
                    if v.work.tool.is_empty() {
                        v.drag = Some(e.position)
                    } else if v.work.render_task.is_none() {
                        v.work.points = vec![e.position];
                    }
                }),
            )
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, window, cx| {
                if !e.dragging() {
                    v.work.crop_drag = None;
                    v.drag = None;
                    v.work.points.clear();
                    return;
                }
                if v.work.crop_drag.is_some() {
                    v.move_crop(e.position, window);
                    cx.notify();
                    return;
                }
                if let Some(p) = v.drag {
                    v.pan = v.pan + (e.position - p);
                    v.drag = Some(e.position);
                    cx.notify()
                } else if !v.work.points.is_empty() {
                    if v.work.tool != "pen" {
                        v.work.points.truncate(1)
                    }
                    v.work.points.push(e.position);
                    cx.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, w, cx| v.finish_draw(w, cx)),
            )
            .on_scroll(cx.listener(move |v, e: &ScrollEvent, w, cx| {
                let Some(img) = v.current() else { return };
                let size = img.size(0);
                let center = v.origin(w) - v.pan
                    + point(
                        px(size.width.0 as f32 * scale / 2.),
                        px(size.height.0 as f32 * scale / 2.),
                    );
                let delta = f32::from(e.delta.pixel_delta(px(32.)).y);
                let next = (scale * (delta * 0.005).exp()).clamp(0.001, 64.);
                let cursor = e.position - center;
                v.pan = cursor - (cursor - v.pan) * (next / scale);
                v.zoom = Some(next);
                cx.notify()
            }));
        let Some(image) = self.current() else {
            if self.paths.is_empty() {
                return area.child(controls::welcome(cx));
            }
            return area.child(self.error.clone().unwrap_or_else(|| "正在加载…".into()));
        };
        let pos = self.origin(window) - point(px(0.), px(TOP));
        let w = px(image.size(0).width.0 as f32 * scale);
        let h = px(image.size(0).height.0 as f32 * scale);
        if self.work.settings.grid {
            let viewport = window.viewport_size();
            area = area.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let cols = (f32::from(w.min(viewport.width)) / 16.).ceil() as usize + 1;
                        let rows = (f32::from(h.min(viewport.height)) / 16.).ceil() as usize + 1;
                        let start = point(bounds.left().max(px(0.)), bounds.top().max(px(TOP)));
                        for y in 0..rows {
                            for x in (y % 2..cols).step_by(2) {
                                let p = start + point(px(x as f32 * 16.), px(y as f32 * 16.));
                                let width = (bounds.right() - p.x).min(px(16.));
                                let height = (bounds.bottom() - p.y).min(px(16.));
                                if width > px(0.) && height > px(0.) {
                                    window.paint_quad(fill(
                                        Bounds::new(p, size(width, height)),
                                        rgba(0x88888830),
                                    ))
                                }
                            }
                        }
                    },
                )
                .absolute()
                .left(pos.x)
                .top(pos.y)
                .w(w)
                .h(h),
            );
        }
        area = area.child(
            img(image.clone())
                .id("photo")
                .absolute()
                .left(pos.x)
                .top(pos.y)
                .w(w)
                .h(h)
                .when(self.work.settings.outline, |i| {
                    i.border_1().border_color(rgb(0x909090))
                }),
        );
        if self.work.points.len() > 1 || self.work.panel == Panel::Crop {
            let points = if self.work.points.len() > 1 {
                self.work.points.clone()
            } else {
                self.crop_points(window)
            };
            let tool = self.work.tool;
            let color = if tool == "crop" {
                0x409aff
            } else {
                COLORS[self.work.color]
            };
            let width = if tool == "crop" {
                1.
            } else {
                self.work.width as f32 * scale
            };
            area = area.child(
                canvas(
                    |_, _, _| (),
                    move |_, _, w, _| {
                        let a = points[0];
                        let b = points[1];
                        let mut path = PathBuilder::stroke(px(width.max(1.)));
                        match tool {
                            "crop" | "rect" => {
                                path.add_polygon(&[a, point(b.x, a.y), b, point(a.x, b.y)], true)
                            }
                            "ellipse" => {
                                let ellipse: Vec<_> = (0..64)
                                    .map(|i| {
                                        let angle = i as f32 * std::f32::consts::TAU / 64.;
                                        point(
                                            (a.x + b.x + (a.x - b.x) * angle.cos()) / 2.,
                                            (a.y + b.y + (a.y - b.y) * angle.sin()) / 2.,
                                        )
                                    })
                                    .collect();
                                path.add_polygon(&ellipse, true);
                            }
                            _ => path.add_polygon(&points, false),
                        }
                        if let Ok(path) = path.build() {
                            w.paint_path(path, rgb(color))
                        }
                    },
                )
                .absolute()
                .size_full(),
            );
        }
        area
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let light = self.work.settings.theme == 1
            || self.work.settings.theme == 2
                && matches!(
                    window.appearance(),
                    WindowAppearance::Light | WindowAppearance::VibrantLight
                );
        let (base, panel, fg) = if light {
            (0xf3f5fa, 0xffffff, 0x20273a)
        } else {
            (0x111318, 0x1b1e26, 0xe5e9f2)
        };
        let name = self
            .paths
            .get(self.index)
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let title = if self.work.batch {
            "批量转换"
        } else if self.work.editor {
            "编辑"
        } else {
            "速阅"
        };
        window.set_window_title(&format!("{title}  {name}"));
        let mut middle = row().gap_0().flex_1().min_h_0().w_full().bg(rgb(base));
        if self.work.batch {
            middle = middle.child(self.list(cx))
        } else {
            middle = middle.child(self.surface(window, cx))
        }
        if self.sidebar() > 0. {
            middle = middle.child(
                div()
                    .id("panel")
                    .border_l_1()
                    .border_color(rgba(0x8996b327))
                    .h_full()
                    .w(px(SIDE))
                    .flex_none()
                    .bg(rgb(panel))
                    .overflow_y_scroll()
                    .child(self.panel(cx)),
            );
        }
        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .text_sm()
            .bg(rgb(panel))
            .text_color(rgb(fg))
            .track_focus(&self.focus)
            .on_action(cx.listener(|v, _: &OpenPhoto, w, cx| v.action("open", w, cx)))
            .on_action(cx.listener(|v, _: &ExportPhoto, w, cx| v.action("as", w, cx)))
            .on_action(cx.listener(|v, _: &BatchConvert, w, cx| v.action("batch", w, cx)))
            .on_action(cx.listener(|v, _: &FitPhoto, w, cx| v.action("fit", w, cx)))
            .on_action(cx.listener(|v, _: &ActualSize, w, cx| v.action("actual", w, cx)))
            .on_action(cx.listener(|v, _: &ShowInfo, w, cx| v.action("info", w, cx)))
            .on_action(cx.listener(|v, _: &Preferences, w, cx| v.action("settings", w, cx)))
            .on_action(cx.listener(|v, _: &AboutViewer, w, cx| v.action("about", w, cx)))
            .on_key_down(cx.listener(Self::key))
            .on_drop(cx.listener(|v, paths: &ExternalPaths, _, cx| {
                if v.work.busy {
                    return;
                }
                if v.work.batch {
                    v.add_files(paths.paths().to_vec(), cx)
                } else if !v.work.editor
                    && let Some(path) = paths.paths().first()
                {
                    v.open(path.clone(), cx)
                }
                cx.notify();
            }))
            .child(
                div()
                    .id("toolbar")
                    .flex_none()
                    .overflow_x_scroll()
                    .child(controls::toolbar(self, window, cx)),
            )
            .child(middle)
            .when(
                !self.paths.is_empty() || !self.work.notice.is_empty(),
                |d| d.child(controls::footer(self, window, cx)),
            );
        if self.work.panel == Panel::Menu {
            let viewport = window.viewport_size();
            let menu = column()
                .gap_0()
                .absolute()
                .occlude()
                .shadow_lg()
                .bg(rgb(panel))
                .rounded_lg()
                .p_2()
                .w(px(172.))
                .left(self.work.menu.x.min(viewport.width - px(180.)).max(px(0.)))
                .top(self.work.menu.y.min(viewport.height - px(430.)).max(px(0.)))
                .children(
                    [
                        ("open", "打开…"),
                        ("as", "另存为…"),
                        ("edit", "编辑…"),
                        ("batch", "批量转换…"),
                        ("prev", "上一张"),
                        ("next", "下一张"),
                        ("fit", "适应窗口"),
                        ("actual", "实际大小"),
                        ("full", "全屏"),
                        ("reveal", "在文件夹中显示"),
                        ("settings", "设置"),
                        ("about", "关于速阅"),
                    ]
                    .into_iter()
                    .map(|(id, t)| button(id, t, cx)),
                );
            root = root.child(div().id("popup").absolute().size_full().child(menu));
        }
        root
    }
}
