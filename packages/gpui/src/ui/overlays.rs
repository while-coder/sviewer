use super::*;

pub(super) fn delete(v: &Viewer, panel: u32, cx: &Context<Viewer>) -> Div {
    let name = v
        .paths
        .get(v.index)
        .and_then(|p| p.file_name())
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    div()
        .absolute()
        .size_full()
        .occlude()
        .bg(rgba(0x070b168a))
        .flex()
        .justify_center()
        .items_center()
        .child(
            column()
                .p_5()
                .w(px(364.))
                .max_w_full()
                .gap_3()
                .rounded_xl()
                .shadow_lg()
                .border_1()
                .border_color(rgba(HAIR))
                .bg(rgb(panel))
                .child(
                    row()
                        .gap_3()
                        .child(
                            div()
                                .rounded_full()
                                .bg(rgba(0xf65c5c20))
                                .text_color(rgb(0xe85858))
                                .p_2()
                                .child(Glyph("delete")),
                        )
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("移到回收站？"),
                        ),
                )
                .child(div().truncate().child(name))
                .child(
                    div()
                        .opacity(0.66)
                        .text_size(px(13.))
                        .child("需要时可以从系统回收站恢复。"),
                )
                .child(
                    row()
                        .mt_2()
                        .justify_end()
                        .gap_3()
                        .child(button("close", "取消", cx).px_4())
                        .child(
                            button("trash", "移到回收站", cx)
                                .px_4()
                                .py_2()
                                .bg(rgb(0xc93743))
                                .text_color(rgb(0xffffff)),
                        ),
                ),
        )
}
pub(super) fn menu(v: &Viewer, window: &Window, panel: u32, cx: &Context<Viewer>) -> Stateful<Div> {
    let vp = window.viewport_size();
    let mut menu = column()
        .gap_0()
        .p_1()
        .w(px(224.))
        .bg(rgb(panel))
        .rounded_lg()
        .border_1()
        .border_color(rgba(HAIR));
    let mut height = 10.;
    let loaded = !v.paths.is_empty();
    for (id, label, key) in [
        ("open", "打开图片", "O"),
        ("batch", "批量转换", "B"),
        (
            "as",
            "另存为",
            if cfg!(target_os = "macos") {
                "⌘ S"
            } else {
                "Ctrl S"
            },
        ),
        ("edit", "编辑", "E"),
        ("reveal", "在文件夹中显示", ""),
        ("prev", "上一张", "←"),
        ("next", "下一张", "→"),
        ("fit", "适应窗口", "0"),
        ("actual", "实际大小", "1"),
        ("full", "全屏", "F11"),
        ("settings", "设置", ","),
        ("about", "关于速阅", ""),
    ] {
        if !loaded && !matches!(id, "open" | "batch" | "full" | "settings" | "about") {
            continue;
        }
        if matches!(id, "prev" | "settings") {
            menu = menu.child(div().h_px().my_1().mx_2().bg(rgba(HAIR)));
            height += 9.;
        }
        height += 32.;
        menu = menu.child(
            row()
                .id(id)
                .h(px(32.))
                .flex_none()
                .cursor_pointer()
                .rounded_md()
                .px_2()
                .gap_2()
                .hover(|s| s.bg(rgba(0x548aff33)))
                .child(Glyph(id))
                .child(label)
                .child(div().flex_1())
                .child(div().text_xs().opacity(0.6).child(key))
                .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx))),
        );
    }
    div()
        .id("popup")
        .absolute()
        .size_full()
        .occlude()
        .child(div().absolute().size_full().on_mouse_down(
            MouseButton::Left,
            cx.listener(|v, _, w, cx| v.action("close", w, cx)),
        ))
        .child(
            div()
                .id("options")
                .absolute()
                .occlude()
                .rounded_lg()
                .shadow_lg()
                .overflow_y_scroll()
                .max_h(vp.height)
                .left(v.work.menu.x.min(vp.width - px(228.)).max(px(0.)))
                .top(v.work.menu.y.min(vp.height - px(height + 6.)).max(px(0.)))
                .child(menu),
        )
}

pub(super) fn crop(w: &mut Window, bounds: Bounds<Pixels>, a: Point<Pixels>, b: Point<Pixels>) {
    let (l, r) = (a.x.min(b.x), a.x.max(b.x));
    let (t, d) = (a.y.min(b.y), a.y.max(b.y));
    let mut block = |x: Pixels, y: Pixels, right: Pixels, bottom: Pixels, color: u32| {
        if x < right && y < bottom {
            w.paint_quad(fill(
                Bounds::new(point(x, y), size(right - x, bottom - y)),
                rgba(color),
            ))
        }
    };
    let shade = 0x04071496;
    block(bounds.left(), bounds.top(), bounds.right(), t, shade);
    block(bounds.left(), d, bounds.right(), bounds.bottom(), shade);
    block(bounds.left(), t, l, d, shade);
    block(r, t, bounds.right(), d, shade);
    for part in 0..=3 {
        let f = part as f32 / 3.;
        let color = if part == 0 || part == 3 {
            0xffffffff
        } else {
            0xffffff70
        };
        let x = l + (r - l) * f;
        let y = t + (d - t) * f;
        block(x, t, x + px(1.), d, color);
        block(l, y, r, y + px(1.), color);
    }
    for x in [l, (l + r) / 2., r] {
        for y in [t, (t + d) / 2., d] {
            if x == l || x == r || y == t || y == d {
                block(x - px(4.), y - px(4.), x + px(4.), y + px(4.), 0x19366aa0);
                block(x - px(3.), y - px(3.), x + px(3.), y + px(3.), 0xffffffff);
            }
        }
    }
}
