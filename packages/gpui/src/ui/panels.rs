use super::*;

pub(super) fn primary(
    id: &'static str,
    label: &'static str,
    cx: &Context<Viewer>,
) -> Stateful<Div> {
    row()
        .id(id)
        .flex_none()
        .h(px(36.))
        .rounded_lg()
        .px_3()
        .justify_center()
        .gap_2()
        .cursor_pointer()
        .bg(rgb(BLUE))
        .text_color(rgb(0xffffff))
        .hover(|s| s.bg(rgb(0x365ed8)))
        .active(|s| s.bg(rgb(0x2f52ba)))
        .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
        .child(Glyph(id))
        .child(label)
}
fn muted(text: impl Into<SharedString>) -> Div {
    div().text_xs().opacity(0.63).child(text.into())
}
fn group(title: &'static str) -> Div {
    column()
        .gap_2()
        .mt_2()
        .pt_3()
        .border_t_1()
        .border_color(rgba(HAIR))
        .child(muted(title))
}
fn card() -> Div {
    column()
        .rounded_lg()
        .border_1()
        .border_color(rgba(HAIR))
        .bg(rgba(0x8296c311))
        .p_3()
}
fn pair(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Div {
    row()
        .items_start()
        .py_1()
        .gap_3()
        .child(muted(label).w(px(80.)).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_right()
                .text_size(px(13.))
                .child(value.into()),
        )
}
fn tile(
    id: &'static str,
    label: &'static str,
    selected: bool,
    cx: &Context<Viewer>,
) -> Stateful<Div> {
    column()
        .id(id)
        .flex_1()
        .h(px(62.))
        .items_center()
        .justify_center()
        .gap_1()
        .rounded_lg()
        .border_1()
        .text_xs()
        .cursor_pointer()
        .when_else(
            selected,
            |d| d.bg(rgba(0x477afb32)).border_color(rgb(0x5683f9)),
            |d| {
                d.bg(rgba(0x8296c310))
                    .border_color(rgba(HAIR))
                    .hover(|s| s.bg(rgba(0x8296c32a)))
            },
        )
        .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
        .child(Glyph(id))
        .child(label)
}
fn stepper(minus: &'static str, plus: &'static str, value: String, cx: &Context<Viewer>) -> Div {
    row()
        .gap_0()
        .rounded_lg()
        .bg(rgba(0x8296c31c))
        .child(tool(minus, "减少", false, cx))
        .child(div().text_center().w(px(52.)).child(value))
        .child(tool(plus, "增加", false, cx))
}
fn editor(work: &Work, cx: &Context<Viewer>) -> Div {
    let tools = |items: [(&'static str, &'static str); 3]| {
        row().gap_2().children(items.into_iter().map(|(id, label)| {
            tile(
                id,
                label,
                work.tool == id || (id == "pan" && work.tool.is_empty()),
                cx,
            )
        }))
    };
    let colors = row()
        .justify_between()
        .children(COLORS.iter().enumerate().map(|(i, &color)| {
            div()
                .id(("swatch", i))
                .cursor_pointer()
                .rounded_full()
                .p(px(3.))
                .border_2()
                .border_color(if work.color == i {
                    rgba(0x578affff)
                } else {
                    rgba(0)
                })
                .hover(|s| s.bg(rgba(0x8296c345)))
                .on_click(cx.listener(move |v, _, _, cx| {
                    v.work.color = i;
                    cx.notify()
                }))
                .child(
                    div()
                        .size(px(21.))
                        .rounded_full()
                        .bg(rgb(color))
                        .border_1()
                        .border_color(rgba(0x909cb955))
                        .when(i == work.color, |d| {
                            d.flex()
                                .items_center()
                                .justify_center()
                                .child(glyph_check(i))
                        }),
                )
        }));
    column()
        .mt_2()
        .child(muted("图像变换"))
        .child(tools([
            ("rotate", "旋转"),
            ("flip", "镜像"),
            ("resize", "改尺寸"),
        ]))
        .child(
            group("移动与标记")
                .child(tools([("pan", "移动"), ("crop", "裁剪"), ("pen", "画笔")]))
                .child(tools([
                    ("rect", "矩形"),
                    ("ellipse", "椭圆"),
                    ("arrow", "箭头"),
                ])),
        )
        .child(group("笔触颜色").child(colors).child(
            row().mt_2().justify_between().child("线宽").child(stepper(
                "thinner",
                "thicker",
                format!("{} px", work.width),
                cx,
            )),
        ))
        .child(
            group("标记").child(
                row()
                    .justify_between()
                    .child(muted(format!(
                        "共 {} 个标记",
                        work.steps.iter().map(|s| s.marks.len()).sum::<usize>()
                    )))
                    .child(button("clear_marks", "清空标记", cx)),
            ),
        )
        .when(work.tool == "crop", |d| {
            d.child(muted("在画布上拖出裁剪区域，再调整边缘。"))
        })
}
fn glyph_check(i: usize) -> Div {
    div()
        .text_color(rgb(if i == 3 || i == 4 { 0x172039 } else { 0xffffff }))
        .child(Glyph("ok"))
}
fn dimensions(v: &Viewer, cx: &Context<Viewer>) -> Div {
    let work = &v.work;
    let crop = work.panel == Panel::Crop;
    let field = |i: usize, id: &'static str, name: &'static str| {
        column()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(muted(name))
            .child(
                row()
                    .id(id)
                    .h(px(40.))
                    .px_2()
                    .rounded_lg()
                    .border_1()
                    .bg(rgba(0x8296c312))
                    .border_color(if i == work.field {
                        rgba(0x5987ffff)
                    } else {
                        rgba(HAIR)
                    })
                    .cursor_text()
                    .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .child(work.size[i].clone())
                            .when(i == work.field && work.replace_field, |d| {
                                d.bg(rgba(0x5987ff50))
                            }),
                    )
                    .child(muted("px")),
            )
    };
    let mut d = column().gap_3().mt_1();
    if let Some(img) = v.current() {
        let s = img.size(0);
        d = d.child(
            card().child(
                row()
                    .justify_between()
                    .child(muted("当前尺寸"))
                    .child(format!("{} × {}", s.width.0, s.height.0)),
            ),
        )
    }
    d.child(
        row()
            .gap_2()
            .child(field(0, "width", "宽度"))
            .child(field(1, "height", "高度")),
    )
    .when_else(
        crop,
        |d| {
            d.child(
                row()
                    .gap_2()
                    .child(field(2, "left_edge", "起点 X"))
                    .child(field(3, "top_edge", "起点 Y")),
            )
            .child(muted("拖动选框移动位置，拖动边缘调整大小。"))
        },
        |d| d.child(controls::switch("lock", "锁定宽高比", work.locked, cx)),
    )
    .child(muted("Tab 切换输入框，Enter 应用"))
    .child(
        row()
            .gap_2()
            .mt_2()
            .child(button("cancel_edit", "取消", cx).px_3())
            .child(primary("apply", if crop { "应用裁剪" } else { "应用尺寸" }, cx).flex_1()),
    )
}
fn format_tile(id: &'static str, selected: bool, cx: &Context<Viewer>) -> Stateful<Div> {
    button(id, id.to_ascii_uppercase(), cx)
        .flex_1()
        .px_0()
        .h(px(33.))
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .border_1()
        .border_color(rgba(HAIR))
        .when_else(
            selected,
            |d| {
                d.bg(rgb(BLUE))
                    .border_color(rgb(BLUE))
                    .text_color(rgb(0xffffff))
            },
            |d| d.bg(rgba(0x8296c30d)),
        )
}
fn output(work: &Work, cx: &Context<Viewer>) -> Div {
    let original = !work.batch && work.original;
    let mut formats = column().gap_1().child(muted("输出格式").mb_1());
    if !work.batch && work.steps.is_empty() {
        formats = formats.child(
            row()
                .id("original")
                .cursor_pointer()
                .rounded_lg()
                .mb_1()
                .p_2()
                .gap_2()
                .border_1()
                .border_color(if original {
                    rgba(0x5987ffdd)
                } else {
                    rgba(HAIR)
                })
                .when(original, |d| d.bg(rgba(0x5987ff22)))
                .on_click(cx.listener(|v, _, w, cx| v.action("original", w, cx)))
                .child(Glyph("photo"))
                .child("原样复制")
                .child(div().flex_1())
                .when(original, |d| d.child(Glyph("ok"))),
        );
    }
    for chunk in pipeline::OUTPUTS.chunks(4) {
        let mut line = row();
        for &ext in chunk {
            line = line.child(format_tile(
                ext,
                !original && pipeline::OUTPUTS[work.format] == ext,
                cx,
            ))
        }
        for _ in chunk.len()..4 {
            line = line.child(div().flex_1())
        }
        formats = formats.child(line);
    }
    let mut d = column().mt_2().child(formats);
    if original {
        d = d.child(muted("保留原始文件内容，不重新编码。"))
    } else if pipeline::OUTPUTS[work.format] == "jpg" {
        d = d.child(
            group("JPEG 质量")
                .child(
                    row()
                        .justify_between()
                        .child(muted("1 – 100"))
                        .child(stepper("minus", "plus", work.quality.to_string(), cx)),
                )
                .child(
                    div()
                        .w_full()
                        .rounded_full()
                        .h(px(4.))
                        .bg(rgba(HAIR))
                        .child(
                            div()
                                .h_full()
                                .rounded_full()
                                .bg(rgb(BLUE))
                                .w(relative(work.quality as f32 / 100.)),
                        ),
                ),
        );
    }
    if work.batch {
        d = d.child(
            group("保存位置")
                .child(
                    row()
                        .id("dir")
                        .cursor_pointer()
                        .border_1()
                        .border_color(rgba(HAIR))
                        .rounded_lg()
                        .p_2()
                        .gap_2()
                        .hover(|s| s.bg(rgba(HAIR)))
                        .on_click(cx.listener(|v, _, w, cx| v.action("dir", w, cx)))
                        .child(Glyph("dir"))
                        .child(
                            div().flex_1().min_w_0().text_size(px(13.)).child(
                                work.output
                                    .as_ref()
                                    .map(|p| p.display().to_string())
                                    .unwrap_or_else(|| "原图所在目录".into()),
                            ),
                        )
                        .child(Glyph("next")),
                )
                .child(muted("同名文件自动添加数字后缀。")),
        );
    }
    d
}

pub(super) fn output_actions(work: &Work, cx: &Context<Viewer>) -> Div {
    let action = match work.panel {
        Panel::Batch if work.busy => primary(
            "cancel",
            if work.cancel {
                "正在停止…"
            } else {
                "停止转换"
            },
            cx,
        ),
        Panel::Batch => {
            primary("run", "开始转换", cx).when(work.files.is_empty(), |b| b.opacity(0.45))
        }
        _ => primary("export", "选择保存位置", cx),
    };
    column()
        .border_t_1()
        .border_color(rgba(HAIR))
        .flex_none()
        .p_3()
        .child(action)
}
fn information(v: &Viewer, cx: &Context<Viewer>) -> Div {
    let Some(meta) = &v.work.details else {
        return column().child(muted(if v.paths.is_empty() {
            "打开图片后查看详细信息"
        } else {
            "正在读取图片信息…"
        }));
    };
    let mut d = column()
        .mt_1()
        .child(
            card()
                .child(
                    row()
                        .gap_2()
                        .child(Glyph("photo"))
                        .child(div().flex_1().min_w_0().child(meta.file_name.clone())),
                )
                .child(muted(meta.path.clone()))
                .child(tool("reveal", "在文件夹中显示", true, cx).bg(rgba(HAIR))),
        )
        .child(
            group("基本信息")
                .child(pair("格式", meta.format.clone()))
                .child(pair("尺寸", format!("{} × {} px", meta.width, meta.height)))
                .child(pair(
                    "文件大小",
                    format!("{:.1} KB", meta.size as f64 / 1024.),
                )),
        );
    if let Some((lat, lon)) = v.work.gps {
        d = d.child(
            group("拍摄位置")
                .child(format!("{lat:.6}, {lon:.6}"))
                .when_some(v.work.address.clone(), |d, a| d.child(muted(a)))
                .child(
                    row().children(
                        [("map", "OSM"), ("amap", "高德"), ("baidu", "百度")]
                            .into_iter()
                            .map(|(id, t)| button(id, t, cx).bg(rgba(HAIR))),
                    ),
                ),
        );
    }
    d.child(
        group("EXIF")
            .when(meta.exif.is_empty(), |d| {
                d.child(muted("没有可用的 EXIF 信息"))
            })
            .children(
                meta.exif
                    .iter()
                    .map(|e| pair(labels::label(&e.tag).to_owned(), e.value.clone())),
            ),
    )
}
fn about(work: &Work, cx: &Context<Viewer>) -> Div {
    static LOGO: std::sync::OnceLock<Arc<RenderImage>> = std::sync::OnceLock::new();
    let logo = LOGO.get_or_init(|| {
        decode::render(
            image::load_from_memory(include_bytes!("../../icons/icon.png")).expect("内置应用图标"),
        )
    });
    column()
        .gap_3()
        .child(
            column()
                .my_5()
                .items_center()
                .gap_1()
                .child(img(logo.clone()).size(px(88.)))
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("速阅  SViewer"),
                )
                .child(muted(format!(
                    "版本 {}   ·   Rust + GPUI",
                    env!("CARGO_PKG_VERSION")
                ))),
        )
        .child(match &work.update {
            UpdateState::Idle => column().child(primary("check", "检查更新", cx)),
            UpdateState::Checking => column().child(muted("正在检查更新…")),
            UpdateState::Installing => column().child(muted("正在下载更新并验证签名…")),
            UpdateState::Available(version) => column()
                .child(card().child(format!("发现新版本 {version}")))
                .child(primary("install", "下载并安装", cx)),
            UpdateState::Current => column()
                .child(card().child(row().gap_2().child(Glyph("ok")).child("已是最新版本")))
                .child(tool("check", "重新检查", true, cx)),
            UpdateState::Installed => column().child(card().child("更新已安装，请重新启动速阅。")),
            UpdateState::Error(message) => column()
                .child(card().child("更新失败").child(muted(*message)))
                .child(primary("check", "重试", cx))
                .child(tool("releases", "查看发布页", true, cx)),
        })
        .child(tool("project", "GitHub 项目主页", true, cx).bg(rgba(HAIR)))
}
pub(super) fn panel(v: &Viewer, cx: &Context<Viewer>) -> Div {
    let work = &v.work;
    let title = match work.panel {
        Panel::Edit => "编辑工具",
        Panel::Resize => "调整尺寸",
        Panel::Crop => "裁剪",
        Panel::Save => "另存为",
        Panel::Info => "图片信息",
        Panel::Settings => "设置",
        Panel::About => "关于速阅",
        Panel::Batch => "输出选项",
        Panel::Formats => "格式关联",
        _ => "",
    };
    let body = column().w_full().px_4().py_4().child(
        row()
            .h(px(34.))
            .flex_none()
            .when(matches!(work.panel, Panel::About | Panel::Formats), |r| {
                r.child(tool("back", "返回设置", false, cx))
            })
            .child(
                div()
                    .flex_1()
                    .text_size(px(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .when(!matches!(work.panel, Panel::Edit | Panel::Batch), |r| {
                r.child(controls::close(cx))
            }),
    );
    match work.panel {
        Panel::Edit => body.child(editor(work, cx)),
        Panel::Crop | Panel::Resize => body.child(dimensions(v, cx)),
        Panel::Batch | Panel::Save => body.child(output(work, cx)),
        Panel::Info => body.child(information(v, cx)),
        Panel::Settings => controls::settings(body, &work.settings, cx),
        Panel::About => body.child(about(work, cx)),
        #[cfg(windows)]
        Panel::Formats => body
            .child(muted("注册速阅后，可在 Windows 默认应用中选择图片格式。"))
            .child(primary("register", "打开默认应用设置", cx))
            .child(
                group("当前打开方式").children(assoc::status().into_iter().map(|a| {
                    row()
                        .py_1()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(rgba(HAIR))
                                .child(a.ext.to_uppercase()),
                        )
                        .child(div().truncate().text_size(px(13.)).child(a.app))
                })),
            ),
        _ => body,
    }
}
