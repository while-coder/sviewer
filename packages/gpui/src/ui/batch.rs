use super::*;

pub(super) fn toolbar(bar: Div, work: &Work, wide: bool, cx: &Context<Viewer>) -> Div {
    let count = work.files.len();
    let done = work.results.len();
    let progress = if count == 0 {
        0.
    } else {
        done as f32 / count as f32
    };
    bar.child(Glyph("batch"))
        .child(div().font_weight(FontWeight::SEMIBOLD).child("批量转换"))
        .child(div().flex_1())
        .when(count > 0, |d| {
            d.when(wide, |d| {
                d.child(
                    div()
                        .w(px(120.))
                        .h(px(5.))
                        .rounded_full()
                        .bg(rgba(HAIR))
                        .child(
                            div()
                                .h_full()
                                .rounded_full()
                                .bg(rgb(BLUE))
                                .w(relative(progress)),
                        ),
                )
            })
            .child(
                div()
                    .text_xs()
                    .opacity(0.7)
                    .mx_2()
                    .child(format!("{done} / {count}")),
            )
            .child(button("clear", "清空", cx))
        })
        .child(
            tool("add", "添加图片", true, cx)
                .bg(rgb(BLUE))
                .text_color(rgb(0xffffff)),
        )
}

pub(super) fn queue(v: &Viewer, window: &Window, cx: &Context<Viewer>) -> Stateful<Div> {
    let work = &v.work;
    let wide = window.viewport_size().width >= px(820.);
    let area = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .id("files")
        .overflow_y_scroll();
    if work.files.is_empty() {
        return area.child(
            column()
                .size_full()
                .items_center()
                .justify_center()
                .gap_3()
                .child(img(controls::art()).w(px(180.)).h(px(126.)))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("拖放多张图片到这里"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .opacity(0.62)
                        .child("选择输出格式和保存位置后开始转换"),
                )
                .child(
                    tool("add", "添加图片", true, cx)
                        .mt_2()
                        .bg(rgb(BLUE))
                        .text_color(rgb(0xffffff)),
                ),
        );
    }
    let failures = work.results.iter().filter(|r| r.is_err()).count();
    let mut list = column().p_4().gap_2().child(
        row()
            .mb_2()
            .justify_between()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("转换队列 · {} 张", work.files.len())),
            )
            .child(div().text_xs().opacity(0.67).child(if failures > 0 {
                format!("{failures} 张失败")
            } else {
                "可继续拖入图片".into()
            })),
    );
    for (i, path) in work.files.iter().enumerate() {
        let (state, detail, tint) = match work.results.get(i) {
            Some(Ok(message)) => ("已完成", message.clone(), 0x149a76),
            Some(Err(message)) => ("失败", message.clone(), 0xdb5454),
            None if work.busy && i == work.results.len() => {
                ("转换中", path.display().to_string(), BLUE)
            }
            _ => ("待转换", path.display().to_string(), 0x77849c),
        };
        let preview = div()
            .w(px(if wide { 72. } else { 44. }))
            .h(px(52.))
            .flex_none()
            .rounded_md()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(HAIR))
            .when_else(
                work.thumbnails.contains_key(path),
                |d| {
                    d.child(
                        img(work.thumbnails[path].clone())
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    )
                },
                |d| d.child(Glyph("photo")),
            );
        let summary = column()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(
                div().truncate().child(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                ),
            )
            .child(
                div()
                    .text_xs()
                    .opacity(0.65)
                    .when(state != "失败", |d| d.truncate())
                    .child(detail),
            );
        list = list.child(
            row()
                .p_3()
                .gap_3()
                .rounded_lg()
                .border_1()
                .border_color(rgba(HAIR))
                .bg(rgba(0x8796bd0f))
                .child(preview)
                .child(summary)
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .flex_none()
                        .rounded_md()
                        .text_xs()
                        .bg(rgba((tint << 8) | 0x23))
                        .child(state),
                )
                .child(
                    div()
                        .id(("remove", i))
                        .flex_none()
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(rgba(HAIR)))
                        .child(Glyph("close"))
                        .on_click(cx.listener(move |v, _, _, cx| {
                            if !v.work.busy {
                                let path = v.work.files.remove(i);
                                if let Some(img) = v.work.thumbnails.remove(&path) {
                                    cx.drop_image(img, None)
                                }
                                if v.work.results.len() > i {
                                    let _ = v.work.results.remove(i);
                                }
                                cx.notify();
                            }
                        })),
                ),
        );
    }
    area.child(list)
}
