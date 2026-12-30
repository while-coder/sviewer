use super::*;

pub(super) const BLUE: u32 = 0x416def;
pub(super) const HAIR: u32 = 0x8996b327;

#[derive(IntoElement)]
pub(super) struct Glyph(pub(super) &'static str);
impl RenderOnce for Glyph {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        glyph(self.0).text_color(window.text_style().color)
    }
}

fn glyph(id: &str) -> Svg {
    let d = match id {
        "open" | "choose" => {
            "M3 18V6a2 2 0 0 1 2-2h5l3 3h6a2 2 0 0 1 2 2 M3 18l3-7h16l-3 8a1 1 0 0 1-1 1H5q-2 0-2-2Z"
        }
        "pan" => "M12 2v20M2 12h20M9 5l3-3 3 3M9 19l3 3 3-3M5 9l-3 3 3 3M19 9l3 3-3 3",
        "crop" => "M6 2v16h16M2 6h16v16M9 15 21 3",
        "resize" => "M3 14v7h7M14 3h7v7M3 21l6-6m6-6 6-6",
        "pen" => "M9 15 18 3q2-2 3 1L11 17ZM10 16q-5-3-6 2l-2 3q11 1 8-5Z",
        "rect" => "M4 5H20V19H4Z",
        "ellipse" => "M21 12a9 7 0 1 1-18 0 9 7 0 1 1 18 0",
        "arrow" => "M4 20 20 4M8 4h12v12",
        "redo" => "M15 5l6 6-6 6M20 11h-10q-7 0-7 8",
        "reset" | "check" => "M20 9a8 8 0 1 0-2 9M21 3v7h-7",
        "reveal" | "dir" => "M3 7q0-2 2-2h5l2 2h7q2 0 2 2v9q0 2-2 2H5q-2 0-2-2z",
        "project" | "releases" => "M14 4h6v6m0-6L10 14M10 5H4v15h15v-6",
        "ok" | "apply" => "M4 12l5 5L20 6",
        "run" => "M6 3v18l15-9Z",
        "actual" => "M4 8l3-2v12m10-10 3-2v12M12 10h.1M12 15h.1",
        "photo" => {
            "M3 17V7q0-3 3-3h12q3 0 3 3v10q0 3-3 3H6q-3 0-3-3ZM3 16l5-5 5 5 3-3 5 5M16 9a1 1 0 1 1-2 0 1 1 0 1 1 2 0"
        }
        "about" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9 9a3 3 0 1 1 4 3q-1 0-1 2m0 3v.1",
        "prev" | "back" => "M15 5l-7 7 7 7",
        "next" => "M9 5l7 7-7 7",
        "edit" => "M4 16 16 4q2-2 4 0t0 4L8 20l-5 1ZM14 6l4 4M13 21h8",
        "batch" | "add" => "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 17h6m-3-3v6",
        "rotate" => "M4 10a8 8 0 1 1 1 7M3 4v6h6",
        "flip" => "M12 2v3m0 4v6m0 4v3M8 5v14H2ZM16 5v14h6Z",
        "undo" => "M9 5 3 11l6 6M4 11h10q7 0 7 8",
        "save" => "M4 3h12l5 5v12q0 1-1 1H4q-1 0-1-1V4q0-1 1-1M8 3v6h8V3M8 21v-7h8v7",
        "as" | "export" | "install" => "M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5",
        "delete" | "trash" => "M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15m-9 4v7m4-7v7",
        "info" => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5m0-9v.5",
        "settings" => {
            "M3 7h3m5 0h10M3 17h10m5 0h3M11 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0M18 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0"
        }
        "full" => "M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5",
        "fit" => "M9 4H3v5m12-5h6v5M9 20H3v-5m12 5h6v-5M7 9h10v6H7z",
        "zoom_in" | "thicker" | "plus" => "M5 12h14M12 5v14",
        "zoom_out" | "thinner" | "minus" => "M5 12h14",
        "close" | "cancel" => "M6 6l12 12M6 18 18 6",
        "dark" => "M20 14A9 9 0 0 1 10 4a9 9 0 1 0 10 10Z",
        "light" => {
            "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1"
        }
        "register" | "system" => "M3 4h18v13H3zM12 17v3m-4 0h8",
        _ => "M9 6l6 6-6 6",
    };
    svg().size(px(18.)).flex_none().data(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="{d}" stroke="black" stroke-width="1.8" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>"#).as_bytes())
}

struct Hint(&'static str);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .px_2()
            .py_1()
            .bg(rgb(0x303747))
            .text_color(rgb(0xffffff))
            .text_xs()
            .shadow_md()
            .child(self.0)
    }
}
pub(super) fn tool(
    id: &'static str,
    label: &'static str,
    caption: bool,
    cx: &Context<Viewer>,
) -> Stateful<Div> {
    row()
        .id(id)
        .h(px(34.))
        .flex_none()
        .justify_center()
        .rounded(px(8.))
        .cursor_pointer()
        .when_else(caption, |b| b.px_3().gap_2(), |b| b.w(px(34.)))
        .hover(move |s| {
            if matches!(id, "choose" | "add") {
                s.bg(rgb(0x325cd6))
            } else if id == "delete" {
                s.bg(rgba(0xff656523)).text_color(rgb(0xf26667))
            } else {
                s.bg(rgba(0x8296c327))
            }
        })
        .active(move |s| {
            if matches!(id, "choose" | "add") {
                s.bg(rgb(0x294db7))
            } else {
                s.bg(rgba(0x8296c344))
            }
        })
        .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
        .child(Glyph(id))
        .when_else(
            caption,
            |b| b.child(label),
            |b| b.tooltip(move |_, cx| cx.new(|_| Hint(label)).into()),
        )
}
fn divider() -> Div {
    div().w_px().h(px(20.)).mx_2().bg(rgba(HAIR)).flex_none()
}
pub(super) fn toolbar(viewer: &Viewer, window: &Window, cx: &Context<Viewer>) -> Div {
    let work = &viewer.work;
    let wide = window.viewport_size().width >= px(910.);
    let mut bar = row()
        .h(px(TOP))
        .px_4()
        .border_b_1()
        .border_color(rgba(HAIR))
        .flex_none();
    if work.batch {
        return batch::toolbar(bar, work, wide, cx);
    }
    if work.editor {
        return bar
            .child(
                tool("undo", "撤销  Z", false, cx).when(work.steps.is_empty(), |d| d.opacity(0.35)),
            )
            .child(
                tool("redo", "重做  Y", false, cx).when(work.redo.is_empty(), |d| d.opacity(0.35)),
            )
            .child(divider())
            .child(tool("reset", "重置", wide, cx))
            .child(div().flex_1())
            .child(
                div()
                    .text_xs()
                    .opacity(0.65)
                    .child(if work.steps.is_empty() {
                        "原图".to_owned()
                    } else {
                        format!("{} 项更改未保存", work.steps.len())
                    }),
            )
            .child(div().flex_1())
            .child(tool("as", "另存为", wide, cx))
            .child(
                panels::primary("save", "保存", cx).when(work.steps.is_empty(), |d| d.opacity(0.4)),
            )
            .child(divider())
            .child(tool("full", "全屏  F11", false, cx));
    }
    if !work.editor {
        bar = bar
            .child(tool("open", "打开", wide, cx))
            .child(tool("batch", "批量转换", wide, cx));
    }
    let loaded = !viewer.paths.is_empty();
    bar = bar.child(div().flex_1());
    if loaded {
        if !work.editor {
            bar = bar
                .child(tool("prev", "上一张  ←", false, cx))
                .child(tool("next", "下一张  →", false, cx))
                .child(divider())
                .child(tool("edit", "编辑", wide, cx));
        }
        bar = bar
            .child(tool("rotate", "旋转  R", false, cx))
            .child(tool("flip", "镜像  M", false, cx))
            .child(
                tool("undo", "撤销  Z", false, cx).when(work.steps.is_empty(), |b| b.opacity(0.38)),
            )
            .child(divider())
            .child(
                tool("save", "保存  S", false, cx).when(work.steps.is_empty(), |b| b.opacity(0.38)),
            )
            .child(tool("as", "另存为", wide, cx))
            .child(div().flex_1());
    }
    if !work.editor {
        if loaded {
            bar = bar
                .child(tool("delete", "移入回收站", false, cx))
                .child(divider())
                .child(
                    tool("info", "图片信息  I", false, cx)
                        .when(work.panel == Panel::Info, |b| b.bg(rgba(0x638cff38))),
                )
        }
        bar = bar.child(
            tool("settings", "设置", false, cx)
                .when(work.panel == Panel::Settings, |b| b.bg(rgba(0x638cff38))),
        );
    }
    bar.child(tool("full", "全屏  F11", false, cx))
}

pub(super) fn art() -> Arc<RenderImage> {
    static ART: std::sync::OnceLock<Arc<RenderImage>> = std::sync::OnceLock::new();
    let art = ART.get_or_init(|| {
        SvgRenderer::new(Arc::new(()))
            .render_single_frame(include_bytes!("../../icons/welcome.svg"), 1.)
            .expect("内置插图")
    });
    art.clone()
}
pub(super) fn welcome(cx: &Context<Viewer>) -> Div {
    column()
        .items_center()
        .gap_0()
        .pb_8()
        .child(img(art()).w(px(220.)).h(px(154.)))
        .child(
            div()
                .mt_3()
                .text_size(px(23.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("拖放图片到这里"),
        )
        .child(
            row()
                .mt_2()
                .gap_1()
                .text_size(px(13.))
                .opacity(0.7)
                .child("或按")
                .child(
                    div()
                        .rounded_md()
                        .border_1()
                        .border_color(rgba(0x8996b36a))
                        .px_1()
                        .text_xs()
                        .child("O"),
                )
                .child("从本地选择图片"),
        )
        .child(
            tool("choose", "打开图片", true, cx)
                .mt_6()
                .h(px(40.))
                .px_6()
                .bg(rgb(BLUE))
                .text_color(rgb(0xffffff))
                .shadow_md(),
        )
}

pub(super) fn close(cx: &Context<Viewer>) -> Stateful<Div> {
    tool("close", "关闭", false, cx)
}
fn section(title: &'static str) -> Div {
    column()
        .gap_0()
        .mt_3()
        .pt_2()
        .border_t_1()
        .border_color(rgba(HAIR))
        .child(div().text_xs().opacity(0.58).mb_1().child(title))
}
fn setting(id: &'static str, label: &'static str, cx: &Context<Viewer>) -> Stateful<Div> {
    row()
        .id(id)
        .h(px(36.))
        .flex_none()
        .justify_between()
        .cursor_pointer()
        .rounded_md()
        .hover(|s| s.bg(rgba(0x8796ad13)))
        .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
        .child(label)
}
pub(super) fn switch(
    id: &'static str,
    label: &'static str,
    on: bool,
    cx: &Context<Viewer>,
) -> Stateful<Div> {
    setting(id, label, cx).child(
        row()
            .w(px(33.))
            .h(px(19.))
            .px(px(3.))
            .rounded_full()
            .bg(if on { rgb(BLUE) } else { rgb(0x737f94) })
            .when(on, |d| d.justify_end())
            .child(div().size(px(13.)).rounded_full().bg(rgb(0xffffff))),
    )
}
fn choices(
    id: &'static str,
    options: &[&'static str],
    selected: usize,
    cx: &Context<Viewer>,
) -> Div {
    row()
        .rounded_lg()
        .p(px(3.))
        .bg(rgba(0x8592ab20))
        .gap_0()
        .children(options.iter().enumerate().map(|(i, &text)| {
            row()
                .id((id, i))
                .cursor_pointer()
                .justify_center()
                .flex_1()
                .h(px(30.))
                .rounded_md()
                .text_size(px(13.))
                .when_else(
                    i == selected,
                    |d| d.bg(rgb(BLUE)).text_color(rgb(0xffffff)).shadow_sm(),
                    |d| d.hover(|s| s.bg(rgba(0x8296c327))),
                )
                .when(id == "theme", |b| {
                    b.child(Glyph(["dark", "light", "system"][i]))
                })
                .on_click(cx.listener(move |v, _, _, cx| v.select_setting(id, i, cx)))
                .child(text)
        }))
}
pub(super) fn settings(body: Div, s: &Settings, cx: &Context<Viewer>) -> Div {
    body.gap_0()
        .child(div().mt_2().mb_2().text_xs().opacity(0.65).child("外观"))
        .child(choices("theme", &["深色", "浅色", "系统"], s.theme, cx))
        .child(
            section("默认视图")
                .child(
                    choices(
                        "actualDefault",
                        &["适应窗口", "原始大小"],
                        s.actual as usize,
                        cx,
                    )
                    .my_1(),
                )
                .child(switch("grid", "透明背景棋盘格", s.grid, cx))
                .child(switch("outline", "显示图片轮廓", s.outline, cx)),
        )
        .child(
            section("操作偏好")
                .child(switch("confirm", "删除前确认", s.confirm, cx))
                .child(switch("esc", "按 Esc 关闭窗口", s.close, cx))
                .child(switch("multi", "允许多开（重启生效）", s.multi, cx)),
        )
        .child(
            section("GPS 地名查询")
                .child(choices("provider", &["关闭", "OSM", "高德", "百度"], s.provider, cx).mt_2())
                .when(s.provider > 1, |d| {
                    d.child(button("paste", "从剪贴板粘贴地图密钥", cx))
                }),
        )
        .child(
            column()
                .gap_0()
                .mt_3()
                .pt_2()
                .border_t_1()
                .border_color(rgba(HAIR))
                .when(cfg!(windows), |d| {
                    d.child(setting("formats", "格式关联", cx).child(Glyph("next")))
                })
                .child(
                    setting("about", "关于速阅", cx).child(
                        row()
                            .opacity(0.58)
                            .child(env!("CARGO_PKG_VERSION"))
                            .child(Glyph("next")),
                    ),
                ),
        )
}

pub(super) fn footer(viewer: &Viewer, window: &Window, cx: &Context<Viewer>) -> Div {
    let mut bar = row()
        .h(px(BAR - TOP))
        .px_4()
        .gap_2()
        .flex_none()
        .border_t_1()
        .border_color(rgba(HAIR));
    if let Some(image) = viewer.current() {
        let size = image.size(0);
        bar = bar
            .child(div().text_xs().opacity(0.7).child(format!(
                "{} / {}     ·     {} × {}",
                viewer.index + 1,
                viewer.paths.len(),
                size.width.0,
                size.height.0
            )))
            .when(window.viewport_size().width > px(760.), |bar| {
                bar.child(divider()).child(
                    div().truncate().text_xs().opacity(0.72).child(
                        viewer.paths[viewer.index]
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    ),
                )
            })
            .child(div().flex_1())
            .child(tool("zoom_out", "缩小", false, cx))
            .child(div().w(px(62.)).text_center().child(format!(
                "{:.1}%",
                viewer.scale(window) * window.scale_factor() * 100.
            )))
            .child(tool("zoom_in", "放大", false, cx))
            .child(divider())
            .child(tool("fit", "适应窗口", false, cx))
            .child(button("actual", "1:1", cx));
    }
    if !viewer.work.notice.is_empty() {
        bar = bar.child(div().truncate().child(viewer.work.notice.clone()));
    }
    bar
}
