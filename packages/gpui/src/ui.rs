mod batch;
mod controls;
mod overlays;
mod panels;
use super::*;
use crate::actions::COLORS;
use controls::{BLUE, Glyph, HAIR, tool};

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
        .hover(|s| s.opacity(0.8))
        .active(|s| s.opacity(0.6))
        .on_click(cx.listener(move |v, _, w, cx| v.action(id, w, cx)))
        .child(text.into())
}
impl Viewer {
    pub fn sidebar(&self, window: &Window) -> f32 {
        match self.work.panel {
            Panel::None | Panel::Menu | Panel::Delete => 0.,
            _ => (f32::from(window.viewport_size().width) * 0.44).clamp(254., SIDE),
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
                (v.width - px(self.sidebar(w) + s.width.0 as f32 * scale)) / 2.,
                px(TOP) + (v.height - px(BAR + s.height.0 as f32 * scale)) / 2.,
            )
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
                    move |bounds, _, w, _| {
                        let a = points[0];
                        let b = points[1];
                        if tool == "crop" {
                            overlays::crop(w, bounds, a, b);
                            return;
                        }
                        let mut path = PathBuilder::stroke(px(width.max(1.)));
                        match tool {
                            "rect" => {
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
            middle = middle.child(batch::queue(self, window, cx))
        } else {
            middle = middle.child(self.surface(window, cx))
        }
        if self.sidebar(window) > 0. {
            middle = middle.child(
                div()
                    .flex()
                    .flex_col()
                    .border_l_1()
                    .border_color(rgba(0x8996b327))
                    .h_full()
                    .w(px(self.sidebar(window)))
                    .flex_none()
                    .bg(rgb(panel))
                    .child(
                        div()
                            .id(("panel", self.work.panel as usize))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(panels::panel(self, cx)),
                    )
                    .when(matches!(self.work.panel, Panel::Save | Panel::Batch), |d| {
                        d.child(panels::output_actions(&self.work, cx))
                    }),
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
        match self.work.panel {
            Panel::Menu => root = root.child(overlays::menu(self, window, panel, cx)),
            Panel::Delete => root = root.child(overlays::delete(self, panel, cx)),
            _ => {}
        }
        root
    }
}
