use super::*;
use crate::edit::{marks::Mark, pipeline::CropRect};
pub const COLORS: [u32; 6] = [0xff4545, 0x2b94ff, 0x00be79, 0xffce38, 0xffffff, 0x111111];
pub const PROVIDERS: [&str; 4] = ["off", "osm", "amap", "baidu"];

impl Viewer {
    pub fn clear_edits(&mut self, cx: &mut Context<Self>) {
        self.work.steps.clear();
        self.work.redo.clear();
        self.work.crop_drag = None;
        self.work.points.clear();
        self.work.render_task = None;
        if let Some(old) = self.work.preview.take() {
            cx.drop_image(old, None)
        }
        self.work.notice.clear();
    }
    fn apply(&mut self, step: ImageEdits, cx: &mut Context<Self>) {
        self.work.steps.push(step);
        self.work.redo.clear();
        self.preview(cx);
    }
    pub fn preview(&mut self, cx: &mut Context<Self>) {
        let Some(src) = self.paths.get(self.index).cloned() else {
            return;
        };
        let steps = self.work.steps.clone();
        self.work.notice = "处理中…".into();
        self.work.render_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    if steps.is_empty() {
                        Ok(None)
                    } else {
                        pipeline::preview(&src.to_string_lossy(), &steps)
                            .map(decode::render)
                            .map(Some)
                    }
                })
                .await;
            let _ = this.update(cx, |v, cx| {
                v.work.render_task = None;
                match result {
                    Ok(img) => {
                        if let Some(old) = std::mem::replace(&mut v.work.preview, img) {
                            cx.drop_image(old, None)
                        }
                        v.work.notice.clear();
                    }
                    Err(e) => {
                        v.work.steps.pop();
                        v.work.notice = e;
                    }
                }
                cx.notify();
            });
        }));
    }
    pub fn finish_draw(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.work.crop_drag = None;
        self.drag = None;
        let points = std::mem::take(&mut self.work.points);
        if points.len() < 2 {
            return;
        }
        let Some(image) = self.current() else { return };
        let size = image.size(0);
        let scale = self.scale(window);
        let origin = self.origin(window);
        let pts: Vec<_> = points
            .into_iter()
            .map(|p| {
                let x = (f32::from(p.x - origin.x) / scale).clamp(0., size.width.0 as f32);
                let y = (f32::from(p.y - origin.y) / scale).clamp(0., size.height.0 as f32);
                (x as f64, y as f64)
            })
            .collect();
        let mut edits = ImageEdits::default();
        if self.work.tool == "crop" {
            let ((x, y), (a, b)) = (pts[0], pts[1]);
            let (w, h) = ((x - a).abs().round() as u32, (y - b).abs().round() as u32);
            if w == 0 || h == 0 {
                return;
            }
            self.work.size = [
                w.to_string(),
                h.to_string(),
                (x.min(a) as u32).to_string(),
                (y.min(b) as u32).to_string(),
            ];
            self.work.panel = Panel::Crop;
            self.work.field = 0;
            self.work.replace_field = true;
            cx.notify();
            return;
        } else {
            edits.marks.push(Mark {
                kind: self.work.tool.into(),
                color: format!("#{:06x}", COLORS[self.work.color]),
                width: self.work.width as f64,
                pts,
            });
        }
        self.apply(edits, cx);
        cx.notify();
    }
    pub fn details(&mut self, cx: &mut Context<Self>) {
        self.work.details.clear();
        self.work.gps = None;
        let Some(path) = self.paths.get(self.index).cloned() else {
            return;
        };
        let settings = self.work.settings.clone();
        self.work.info_task = Some(cx.spawn(async move |this, cx| {
            let (mut lines, gps) = cx
                .background_spawn(async move {
                    let gps = info::gps(&path);
                    let mut lines = vec![];
                    if let Ok(data) = info::read_image_info(path.to_string_lossy().into()) {
                        lines.push(data.file_name);
                        lines.push(format!(
                            "{}   {} × {}   {:.1} KB",
                            data.format,
                            data.width,
                            data.height,
                            data.size as f64 / 1024.
                        ));
                        if let Some((lat, lon)) = gps {
                            lines.push(format!("GPS  {lat:.6}, {lon:.6}"));
                        }
                        lines.extend(
                            data.exif
                                .into_iter()
                                .map(|e| format!("{}   {}", labels::label(&e.tag), e.value)),
                        );
                        lines.push(data.path);
                    }
                    (lines, gps)
                })
                .await;
            let _ = this.update(cx, |v, cx| {
                v.work.details = lines.clone();
                v.work.gps = gps;
                cx.notify()
            });
            if let Some((lat, lon)) = gps
                && settings.provider != 0
            {
                let address = cx
                    .background_spawn(async move {
                        geo::reverse_geocode(
                            lat,
                            lon,
                            PROVIDERS[settings.provider].into(),
                            Some(settings.amap),
                            Some(settings.baidu),
                        )
                    })
                    .await;
                let text = match address {
                    Ok(Some(s)) => s,
                    Ok(None) => return,
                    Err(e) => e,
                };
                lines.insert(0, text);
                let _ = this.update(cx, |v, cx| {
                    v.work.details = lines;
                    cx.notify()
                });
            }
        }));
    }
    fn save(&mut self, src: PathBuf, dest: PathBuf, cx: &mut Context<Self>) {
        let steps = self.work.steps.clone();
        let (quality, original) = (self.work.quality, self.work.original);
        self.work.busy = true;
        self.work.notice = "保存中…".into();
        cx.spawn(async move |this, cx| {
            let same = src == dest;
            let path = src.clone();
            let result = cx
                .background_spawn(async move {
                    pipeline::export(&src, &dest, &steps, quality, original)
                })
                .await;
            let _ = this.update(cx, |v, cx| {
                v.work.busy = false;
                match result {
                    Ok(bytes) => {
                        if same {
                            v.open(path.clone(), cx);
                            if let Some(parent) = &v.work.parent {
                                let _ = parent.update(cx, |main, cx| {
                                    if main.paths.get(main.index) == Some(&path) {
                                        main.open(path, cx)
                                    } else if let Some(i) =
                                        main.cache.iter().position(|(p, _)| p == &path)
                                    {
                                        let (_, img) = main.cache.remove(i).unwrap();
                                        cx.drop_image(img, None);
                                    }
                                });
                            }
                        }
                        v.dismiss();
                        v.work.notice = format!("已保存 · {:.1} KB", bytes as f64 / 1024.);
                    }
                    Err(e) => v.work.notice = e,
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn convert(&mut self, cx: &mut Context<Self>) {
        let files = self.work.files.clone();
        let out = self.work.output.clone();
        let ext = pipeline::OUTPUTS[self.work.format];
        let quality = self.work.quality;
        self.work.results.clear();
        self.work.cancel = false;
        self.work.busy = true;
        cx.spawn(async move |this, cx| {
            for src in files {
                if this.update(cx, |v, _| v.work.cancel).unwrap_or(true) {
                    break;
                }
                let dest = out
                    .clone()
                    .unwrap_or_else(|| src.parent().unwrap().into())
                    .join(src.file_name().unwrap())
                    .with_extension(ext);
                let msg = cx
                    .background_spawn(async move {
                        let path =
                            PathBuf::from(pipeline::unique_dest(dest.to_string_lossy().into()));
                        match pipeline::export(&src, &path, &[], quality, false) {
                            Ok(bytes) => format!(
                                "完成   {:.1} KB   {}",
                                bytes as f64 / 1024.,
                                path.display()
                            ),
                            Err(e) => format!("失败   {e}"),
                        }
                    })
                    .await;
                if this
                    .update(cx, |v, cx| {
                        v.work.results.push(msg);
                        cx.notify()
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = this.update(cx, |v, cx| {
                v.work.busy = false;
                if v.work.cancel {
                    v.work.notice = "已停止转换".into()
                }
                cx.notify()
            });
        })
        .detach();
    }
    fn check_update(&mut self, install: bool, cx: &mut Context<Self>) {
        let version = if install {
            self.work.update.take()
        } else {
            None
        };
        self.work.busy = true;
        self.work.notice = if install {
            "下载并验证签名…"
        } else {
            "正在检查更新…"
        }
        .into();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { system::update(version).map_err(|e| e.to_string()) })
                .await;
            let _ = this.update(cx, |v, cx| {
                v.work.busy = false;
                v.work.notice = match result {
                    Ok(Some(version)) => {
                        v.work.update = Some(version.clone());
                        format!("发现新版本 {version}")
                    }
                    Ok(None) if install => "更新已安装，请重新启动".into(),
                    Ok(None) => "已是最新版本".into(),
                    Err(e) => e,
                };
                cx.notify();
            });
        })
        .detach();
    }
    fn dismiss(&mut self) {
        self.work.panel = if self.work.editor {
            Panel::Edit
        } else if self.work.batch {
            Panel::Batch
        } else {
            Panel::None
        };
        self.work.tool = "";
        self.work.crop_drag = None;
        self.work.points.clear();
    }
    fn persist(&mut self) {
        if let Err(e) = self.work.settings.save() {
            self.work.notice = e.to_string()
        }
    }

    pub fn action(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if id == "cancel" {
            self.work.cancel = true;
            self.work.notice = "当前文件完成后停止".into();
            cx.notify();
            return;
        }
        if self.work.busy {
            return;
        }
        if self.work.batch
            && !matches!(
                id,
                "add" | "clear" | "run" | "dir" | "minus" | "plus" | "escape" | "close"
            )
            && !pipeline::OUTPUTS.contains(&id)
        {
            return;
        }
        if self.work.panel == Panel::Delete && !matches!(id, "trash" | "close" | "escape") {
            return;
        }
        if self.work.panel == Panel::Menu {
            self.dismiss()
        }
        self.work.notice.clear();
        let src = self.paths.get(self.index).cloned();
        let mut persist = false;
        match id {
            "open" | "choose" if !self.work.editor => self.choose(cx),
            "prev" if !self.work.editor => self.step(-1, cx),
            "next" if !self.work.editor => self.step(1, cx),
            "fit" => {
                self.reset();
                self.zoom = Some(self.fit(window));
            }
            "actual" => {
                self.reset();
                self.zoom = Some(1. / window.scale_factor())
            }
            "zoom_in" | "zoom_out" => {
                self.zoom = Some(
                    (self.scale(window) * if id == "zoom_in" { 1.2 } else { 1. / 1.2 })
                        .clamp(0.001, 64.),
                )
            }
            "clear_marks" => {
                self.work.steps.retain(|s| s.marks.is_empty());
                self.work.redo.clear();
                self.preview(cx)
            }
            "full" => window.toggle_fullscreen(),
            "reveal" => {
                if let Some(p) = src {
                    cx.reveal_path(&p)
                }
            }
            "info" => {
                let show = self.work.panel != Panel::Info;
                if show {
                    self.work.panel = Panel::Info;
                    self.details(cx)
                } else {
                    self.dismiss()
                }
                self.work.settings.info = show;
                persist = true;
            }
            "edit" if self.current().is_some() => {
                Self::launch(src, Panel::Edit, Some(cx.weak_entity()), cx)
            }
            "batch" => Self::launch(None, Panel::Batch, None, cx),
            "delete" if src.is_some() && self.work.settings.confirm => {
                self.work.panel = Panel::Delete
            }
            "delete" | "trash" => {
                if let Some(p) = src {
                    match info::delete_image(p.to_string_lossy().into()) {
                        Ok(()) => {
                            self.dismiss();
                            self.paths.remove(self.index);
                            self.index = self.index.min(self.paths.len().saturating_sub(1));
                            if let Some(next) = self.paths.get(self.index).cloned() {
                                self.open(next, cx)
                            } else {
                                self.loader = None;
                                self.clear_edits(cx);
                                self.error = None;
                                for (_, img) in self.cache.drain(..) {
                                    cx.drop_image(img, None)
                                }
                            }
                        }
                        Err(e) => self.work.notice = e,
                    }
                }
            }
            "rotate" | "flip" if self.current().is_some() => {
                self.reset();
                self.apply(
                    ImageEdits {
                        rotation: if id == "rotate" { 90 } else { 0 },
                        flip: id == "flip",
                        ..Default::default()
                    },
                    cx,
                )
            }
            "undo" => {
                if let Some(step) = self.work.steps.pop() {
                    self.work.redo.push(step);
                    self.preview(cx)
                }
            }
            "redo" => {
                if let Some(step) = self.work.redo.pop() {
                    self.work.steps.push(step);
                    self.preview(cx)
                }
            }
            "reset" => {
                self.clear_edits(cx);
                self.reset();
            }
            "crop" => self.work.tool = "crop",
            "pen" => self.work.tool = "pen",
            "arrow" => self.work.tool = "arrow",
            "rect" => self.work.tool = "rect",
            "ellipse" => self.work.tool = "ellipse",
            "pan" => self.work.tool = "",
            "color" => self.work.color = (self.work.color + 1) % COLORS.len(),
            "thicker" => self.work.width += 1,
            "thinner" => self.work.width = self.work.width.saturating_sub(1).max(1),
            "resize" => {
                if let Some(img) = self.current() {
                    let s = img.size(0);
                    self.work.size = [
                        s.width.0.to_string(),
                        s.height.0.to_string(),
                        String::new(),
                        String::new(),
                    ];
                    self.work.replace_field = true;
                    self.work.panel = Panel::Resize;
                    self.work.field = 0;
                }
            }
            "width" | "height" | "left_edge" | "top_edge" => {
                self.work.field = match id {
                    "width" => 0,
                    "height" => 1,
                    "left_edge" => 2,
                    _ => 3,
                };
                self.work.size[self.work.field].clear()
            }
            "lock" => self.work.locked = !self.work.locked,
            "apply" if self.work.panel == Panel::Crop => {
                let [w, h, x, y] = self.crop_values();
                if w > 0 && h > 0 {
                    self.apply(
                        ImageEdits {
                            crop: Some(CropRect { x, y, w, h }),
                            ..Default::default()
                        },
                        cx,
                    );
                    self.dismiss();
                    self.reset();
                }
            }
            "apply" => {
                if let (Ok(w), Ok(h)) = (self.work.size[0].parse(), self.work.size[1].parse()) {
                    self.apply(
                        ImageEdits {
                            resize: Some((w, h)),
                            ..Default::default()
                        },
                        cx,
                    );
                    self.dismiss();
                    self.reset();
                }
            }
            "save" if !self.work.steps.is_empty() => {
                if let Some(p) = src {
                    self.save(p.clone(), p, cx)
                }
            }
            "as" if src.is_some() => {
                self.work.panel = Panel::Save;
                self.work.original = self.work.steps.is_empty();
                self.work.format = if src.as_deref().is_some_and(|p| {
                    crate::formats::editable_ext_format(&decode::extension(p)) == Some("jpeg")
                }) {
                    0
                } else {
                    1
                };
            }
            "original" => self.work.original = true,
            "export" => {
                if let Some(p) = src {
                    let ext = if self.work.original {
                        decode::extension(&p)
                    } else {
                        pipeline::OUTPUTS[self.work.format].into()
                    };
                    let name = format!("{}-副本.{ext}", p.file_stem().unwrap().to_string_lossy());
                    if let Some(dest) = rfd::FileDialog::new()
                        .set_directory(p.parent().unwrap())
                        .set_file_name(name)
                        .add_filter(ext.to_uppercase(), &[&ext])
                        .save_file()
                    {
                        self.save(p, dest, cx);
                    }
                }
            }
            "minus" | "plus" => {
                self.work.format = 0;
                self.work.quality = (self.work.quality as i32 + if id == "plus" { 5 } else { -5 })
                    .clamp(1, 100) as u8;
                self.work.original = false;
            }
            "add" => {
                if let Some(paths) = rfd::FileDialog::new()
                    .add_filter("图片", formats::SUPPORTED_EXT)
                    .pick_files()
                {
                    self.add_files(paths, cx)
                }
            }
            "dir" => {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    self.work.output = Some(p)
                }
            }
            "clear" => {
                self.work.files.clear();
                self.work.thumbnail_task = None;
                for (_, img) in self.work.thumbnails.drain() {
                    cx.drop_image(img, None)
                }
                self.work.results.clear()
            }
            "run" => self.convert(cx),
            "settings" => self.work.panel = Panel::Settings,
            "about" => self.work.panel = Panel::About,
            "project" => cx.open_url("https://github.com/while-coder/sviewer"),
            "check" | "install" => self.check_update(id == "install", cx),
            "map" | "amap" | "baidu" => {
                if let Some((lat, lon)) = self.work.gps {
                    let (y, x) = geo::wgs84_to_gcj02(lat, lon);
                    let url = match id {
                        "amap" => format!("https://uri.amap.com/marker?position={x},{y}"),
                        "baidu" => format!(
                            "https://api.map.baidu.com/marker?location={lat},{lon}&coord_type=wgs84&title=GPS&content=GPS&output=html"
                        ),
                        _ => format!("https://www.openstreetmap.org/?mlat={lat}&mlon={lon}"),
                    };
                    cx.open_url(&url)
                }
            }
            "formats" => self.work.panel = Panel::Formats,
            #[cfg(windows)]
            "register" => match assoc::register() {
                Ok(()) => cx.open_url("ms-settings:defaultapps"),
                Err(e) => self.work.notice = e,
            },
            "close" => {
                if self.work.panel == Panel::Info {
                    self.work.settings.info = false;
                    persist = true
                }
                self.dismiss()
            }
            "escape" => {
                if self.work.batch
                    || (self.work.editor
                        && self.work.panel == Panel::Edit
                        && self.work.tool.is_empty())
                {
                    window.remove_window()
                } else if window.is_fullscreen() {
                    window.toggle_fullscreen()
                } else if self.work.panel != Panel::None
                    && self.work.panel != Panel::Batch
                    && self.work.panel != Panel::Edit
                    || !self.work.tool.is_empty()
                {
                    self.dismiss()
                } else if self.work.settings.close {
                    window.remove_window()
                } else {
                    window.minimize_window()
                }
            }
            "grid" | "outline" | "confirm" | "multi" | "esc" | "paste" => {
                let s = &mut self.work.settings;
                persist = true;
                match id {
                    "grid" => s.grid = !s.grid,
                    "outline" => s.outline = !s.outline,
                    "confirm" => s.confirm = !s.confirm,
                    "multi" => s.multi = !s.multi,
                    "esc" => s.close = !s.close,
                    "paste" => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|v| v.text()) {
                            if s.provider == 2 {
                                s.amap = text
                            } else {
                                s.baidu = text
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {
                if let Some(index) = pipeline::OUTPUTS.iter().position(|&f| f == id) {
                    self.work.format = index;
                    self.work.original = false
                }
            }
        }
        if persist {
            self.persist()
        }
        cx.notify();
    }
    pub fn add_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        for path in paths {
            if !self.work.files.contains(&path) {
                self.work.files.push(path)
            }
        }
        let paths: Vec<_> = self
            .work
            .files
            .iter()
            .filter(|p| !self.work.thumbnails.contains_key(*p))
            .cloned()
            .collect();
        self.work.thumbnail_task = Some(cx.spawn(async move |this, cx| {
            for p in paths {
                let (path, thumb) = cx
                    .background_spawn(async move {
                        let thumb = pipeline::preview(&p.to_string_lossy(), &[])
                            .ok()
                            .map(|img| decode::render(img.thumbnail(88, 64)));
                        (p, thumb)
                    })
                    .await;
                if let Some(img) = thumb
                    && this
                        .update(cx, |v, cx| {
                            if v.work.files.contains(&path) {
                                v.work.thumbnails.insert(path, img);
                                cx.notify()
                            }
                        })
                        .is_err()
                {
                    break;
                }
            }
        }));
        cx.notify();
    }
    pub fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        if matches!(self.work.panel, Panel::Resize | Panel::Crop) && key != "escape" {
            let i = self.work.field;
            match key {
                "tab" => {
                    self.work.field = (i + 1) % if self.work.panel == Panel::Crop { 4 } else { 2 };
                    self.work.replace_field = true;
                    return cx.notify();
                }
                "enter" => self.action("apply", window, cx),
                "backspace" => {
                    self.work.replace_field = false;
                    self.work.size[i].pop();
                }
                s if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => {
                    if self.work.replace_field {
                        self.work.size[i].clear();
                        self.work.replace_field = false;
                    }
                    self.work.size[i].push_str(s)
                }
                _ => return,
            }
            if self.work.panel == Panel::Resize
                && self.work.locked
                && let Ok(n) = self.work.size[i].parse::<f64>()
                && let Some(img) = self.current()
            {
                let s = img.size(0);
                let ratio = s.width.0 as f64 / s.height.0 as f64;
                self.work.size[1 - i] =
                    format!("{:.0}", if i == 0 { n / ratio } else { n * ratio });
            }
            cx.notify();
            return;
        }
        if self.work.batch && key != "escape" {
            return;
        }
        let id = match key {
            "o" => "open",
            "left" => "prev",
            "right" => "next",
            "0" => "fit",
            "1" => "actual",
            "+" | "=" => "zoom_in",
            "-" => "zoom_out",
            "f11" => "full",
            "escape" => "escape",
            "r" => "rotate",
            "m" => "flip",
            "s" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => "as",
            "s" => "save",
            "i" => "info",
            "delete" | "backspace" if !self.work.editor => "delete",
            "e" if !self.work.editor => "edit",
            "z" => "undo",
            "y" => "redo",
            "," => "settings",
            "b" => "batch",
            _ => return,
        };
        self.action(id, window, cx)
    }
}

impl Viewer {
    pub fn crop_values(&self) -> [u32; 4] {
        self.work.size.each_ref().map(|v| v.parse().unwrap_or(0))
    }
    pub fn crop_points(&self, window: &Window) -> Vec<Point<Pixels>> {
        let [w, h, x, y] = self.crop_values();
        let origin = self.origin(window);
        let scale = self.scale(window);
        let a = origin + point(px(x as f32 * scale), px(y as f32 * scale));
        vec![a, a + point(px(w as f32 * scale), px(h as f32 * scale))]
    }
    pub fn start_crop(&mut self, p: Point<Pixels>, window: &Window) -> bool {
        if self.work.panel != Panel::Crop {
            return false;
        }
        let points = self.crop_points(window);
        let (a, b) = (points[0], points[1]);
        if p.x < a.x - px(6.) || p.x > b.x + px(6.) || p.y < a.y - px(6.) || p.y > b.y + px(6.) {
            return false;
        }
        let edge = |v: Pixels, min: Pixels, max: Pixels| {
            if v <= min + px(6.) {
                -1
            } else if v >= max - px(6.) {
                1
            } else {
                0
            }
        };
        self.work.crop_drag = Some((
            self.crop_values(),
            p,
            edge(p.x, a.x, b.x),
            edge(p.y, a.y, b.y),
        ));
        true
    }
    pub fn move_crop(&mut self, p: Point<Pixels>, window: &Window) {
        let Some(([w, h, x, y], anchor, ex, ey)) = self.work.crop_drag else {
            return;
        };
        let Some(image) = self.current() else { return };
        let size = image.size(0);
        let scale = self.scale(window);
        let adjust = |start: u32, len: u32, delta: Pixels, edge: i8, max: i32| {
            let delta = (f32::from(delta) / scale).round() as i64;
            let max = max as i64;
            let a = (start as i64).min(max - 1);
            let b = (a + len as i64).clamp(a + 1, max);
            let (a, b) = match edge {
                -1 => ((a + delta).clamp(0, b - 1), b),
                1 => (a, (b + delta).clamp(a + 1, max)),
                _ if ex == 0 && ey == 0 => {
                    let shift = delta.clamp(-a, max - b);
                    (a + shift, b + shift)
                }
                _ => (a, b),
            };
            (a.to_string(), (b - a).to_string())
        };
        let (x, w) = adjust(x, w, p.x - anchor.x, ex, size.width.0);
        let (y, h) = adjust(y, h, p.y - anchor.y, ey, size.height.0);
        self.work.size = [w, h, x, y];
    }
}
impl Viewer {
    pub fn select_setting(&mut self, id: &str, index: usize, cx: &mut Context<Self>) {
        let settings = &mut self.work.settings;
        match id {
            "theme" => settings.theme = index,
            "actualDefault" => settings.actual = index == 1,
            "provider" => settings.provider = index,
            _ => return,
        }
        self.persist();
        cx.notify();
    }
}
