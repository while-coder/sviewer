#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

actions!(
    sviewer,
    [
        OpenPhoto,
        ExportPhoto,
        BatchConvert,
        FitPhoto,
        ActualSize,
        ShowInfo,
        Preferences,
        AboutViewer,
        QuitViewer
    ]
);
mod actions;
mod decode;
mod system;
mod ui;
use edit::pipeline::{self, ImageEdits};
use system::Settings;
#[derive(Default, PartialEq, Clone, Copy)]
enum Panel {
    #[default]
    None,
    Edit,
    Resize,
    Crop,
    Save,
    Settings,
    About,
    Info,
    Batch,
    Menu,
    Delete,
    Formats,
}
#[derive(Default)]
enum UpdateState {
    #[default]
    Idle,
    Checking,
    Available(String),
    Current,
    Installing,
    Installed,
    Error(&'static str),
}
#[derive(Default)]
struct Work {
    panel: Panel,
    editor: bool,
    parent: Option<WeakEntity<Viewer>>,
    batch: bool,
    settings: Settings,
    steps: Vec<ImageEdits>,
    redo: Vec<ImageEdits>,
    preview: Option<Arc<RenderImage>>,
    tool: &'static str,
    points: Vec<Point<Pixels>>,
    color: usize,
    width: u32,
    size: [String; 4],
    crop_drag: Option<([u32; 4], Point<Pixels>, i8, i8)>,
    replace_field: bool,
    cancel: bool,
    thumbnails: std::collections::HashMap<PathBuf, Arc<RenderImage>>,
    thumbnail_task: Option<Task<()>>,
    field: usize,
    locked: bool,
    format: usize,
    quality: u8,
    original: bool,
    files: Vec<PathBuf>,
    output: Option<PathBuf>,
    results: Vec<Result<String, String>>,
    busy: bool,
    notice: String,
    details: Option<info::ImageInfo>,
    address: Option<String>,
    gps: Option<(f64, f64)>,
    update: UpdateState,
    info_task: Option<Task<()>>,
    render_task: Option<Task<()>>,
    menu: Point<Pixels>,
}

#[cfg(windows)]
mod assoc;
mod edit;
mod formats;
mod geo;
mod info;
mod labels;

use gpui::{prelude::*, *};
use std::{collections::VecDeque, path::PathBuf, sync::Arc};

const BAR: f32 = ui::TOP + 44.;
const CACHE_BYTES: usize = 288_000_000;

struct Viewer {
    work: Work,
    focus: FocusHandle,
    paths: Vec<PathBuf>,
    index: usize,
    cache: VecDeque<(PathBuf, Arc<RenderImage>)>,
    loader: Option<Task<()>>,
    error: Option<String>,
    zoom: Option<f32>,
    pan: Point<Pixels>,
    drag: Option<Point<Pixels>>,
}

impl Viewer {
    fn choose(&mut self, cx: &mut Context<Self>) {
        let dialog = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("打开图片".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = dialog.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |v, cx| v.open(path, cx));
            }
        })
        .detach();
    }

    fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        for (_, image) in self.cache.drain(..) {
            cx.drop_image(image, None);
        }
        if matches!(self.work.panel, Panel::Delete | Panel::Save | Panel::Menu) {
            self.work.panel = if self.work.editor {
                Panel::Edit
            } else {
                Panel::None
            };
        }
        self.paths = vec![std::path::absolute(&path).unwrap_or(path)];
        self.index = 0;
        self.load(!self.work.editor, cx);
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let next = self.index.saturating_add_signed(delta);
        if next != self.index && next < self.paths.len() {
            self.index = next;
            self.load(false, cx);
        }
    }

    fn current(&self) -> Option<&Arc<RenderImage>> {
        if let Some(ref preview) = self.work.preview {
            return Some(preview);
        }
        let path = self.paths.get(self.index)?;
        self.cache
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, img)| img)
    }

    fn load(&mut self, scan: bool, cx: &mut Context<Self>) {
        self.reset();
        self.clear_edits(cx);
        if self.work.panel == Panel::Info {
            self.details(cx);
        }
        self.error = None;
        cx.notify();
        let path = self.paths[self.index].clone();
        let svg = cx.svg_renderer();
        // 切图时替换 Task，取消旧任务的界面更新和后续预载。
        self.loader = Some(cx.spawn(async move |this, cx| {
            let mut directory = scan.then(|| {
                let path = path.clone();
                cx.background_spawn(async move { decode::siblings(&path) })
            });
            for offset in [0isize, 1, -1] {
                if offset == 1
                    && let Some(directory) = directory.take()
                {
                    let paths = directory.await;
                    let _ = this.update(cx, |v, cx| {
                        v.index = paths.iter().position(|p| p == &path).unwrap();
                        v.paths = paths;
                        cx.notify();
                    });
                }
                let Ok(Some(target)) = this.update(cx, |v, _| {
                    let i = v.index.checked_add_signed(offset)?;
                    let p = v.paths.get(i)?;
                    (!v.cache.iter().any(|(cached, _)| cached == p)).then(|| p.clone())
                }) else {
                    continue;
                };
                let renderer = svg.clone();
                let result = cx
                    .background_spawn(async move {
                        let result = decode::load(&target, renderer);
                        (target, result)
                    })
                    .await;
                let _ = this.update(cx, |v, cx| {
                    match result {
                        (p, Ok(image)) => v.insert(p, image, cx),
                        (_, Err(error)) if offset == 0 => v.error = Some(error),
                        _ => {}
                    }
                    cx.notify();
                });
            }
        }));
    }

    fn insert(&mut self, path: PathBuf, image: Arc<RenderImage>, cx: &mut Context<Self>) {
        self.cache.push_back((path, image));
        while self.cache.len() > 1 {
            let bytes: usize = self
                .cache
                .iter()
                .map(|(_, image)| {
                    (0..image.frame_count())
                        .map(|i| image.as_bytes(i).map_or(0, |b| b.len()))
                        .sum::<usize>()
                })
                .sum();
            if bytes <= CACHE_BYTES && self.cache.len() <= 3 {
                break;
            }
            let current = &self.paths[self.index];
            let nearby =
                &self.paths[self.index.saturating_sub(1)..(self.index + 2).min(self.paths.len())];
            let i = self
                .cache
                .iter()
                .position(|(p, _)| !nearby.contains(p))
                .or_else(|| self.cache.iter().position(|(p, _)| p != current))
                .unwrap();
            let (_, old) = self.cache.remove(i).unwrap();
            cx.drop_image(old, None);
        }
    }

    fn reset(&mut self) {
        self.zoom = None;
        self.pan = point(px(0.), px(0.));
        self.drag = None;
    }

    fn scale(&self, window: &Window) -> f32 {
        self.zoom.unwrap_or_else(|| {
            if self.work.settings.actual {
                1. / window.scale_factor()
            } else {
                self.fit(window)
            }
        })
    }
    fn fit(&self, window: &Window) -> f32 {
        let Some(image) = self.current() else {
            return 1.;
        };
        let size = image.size(0);
        let viewport = window.viewport_size();

        ((f32::from(viewport.width) - self.sidebar(window)).max(1.) / size.width.0 as f32)
            .min((f32::from(viewport.height) - BAR).max(1.) / size.height.0 as f32)
            .min(1. / window.scale_factor())
    }
}

impl Viewer {
    fn launch(path: Option<PathBuf>, panel: Panel, parent: Option<WeakEntity<Self>>, cx: &mut App) {
        let settings = Settings::load();
        let root = panel == Panel::None;
        let mut options = WindowOptions::default();
        options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1100.), px(740.)),
            cx,
        )));
        cx.open_window(options, move |window, cx| {
            cx.new(move |cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                let mut viewer = Viewer {
                    focus,
                    paths: vec![],
                    index: 0,
                    cache: VecDeque::new(),
                    loader: None,
                    error: None,
                    zoom: None,
                    pan: Point::default(),
                    drag: None,
                    work: Work {
                        panel: if root && settings.info {
                            Panel::Info
                        } else {
                            panel
                        },
                        editor: panel == Panel::Edit,
                        batch: panel == Panel::Batch,
                        parent,
                        settings,
                        quality: 85,
                        width: 4,
                        original: true,
                        locked: true,
                        ..Default::default()
                    },
                };
                if let Some(path) = path {
                    viewer.open(path, cx);
                }
                if viewer.work.editor
                    && let Some(main) = viewer.work.parent.as_ref().and_then(|h| h.upgrade())
                {
                    let main = main.read(cx);
                    if main.paths.get(main.index) == viewer.paths.first()
                        && !main.work.steps.is_empty()
                    {
                        viewer.work.steps = main.work.steps.clone();
                        viewer.preview(cx);
                    }
                }
                viewer
            })
        })
        .detach_and_log_err(cx);
    }
}
fn main() {
    let path = std::env::args_os()
        .nth(1)
        .and_then(|p| std::path::absolute(p).ok());
    let _lock = if Settings::load().multi {
        None
    } else {
        system::instance(path.as_ref()).ok()
    };
    let app = gpui_platform::application();
    let (send, receive) = std::sync::mpsc::channel();
    app.on_open_urls(move |urls| {
        for url in urls {
            if let Some(path) = reqwest::Url::parse(&url)
                .ok()
                .and_then(|u| u.to_file_path().ok())
            {
                let _ = send.send(path);
            }
        }
    });
    app.run(move |cx| {
        cx.on_action(|_: &QuitViewer, cx| cx.quit());
        cx.set_menus([
            Menu::new("速阅").items([
                MenuItem::action("关于速阅", AboutViewer),
                MenuItem::action("设置…", Preferences),
                MenuItem::action("退出", QuitViewer),
            ]),
            Menu::new("文件").items([
                MenuItem::action("打开…", OpenPhoto),
                MenuItem::action("另存为…", ExportPhoto),
                MenuItem::action("批量转换…", BatchConvert),
            ]),
            Menu::new("视图").items([
                MenuItem::action("适应窗口", FitPhoto),
                MenuItem::action("原始大小", ActualSize),
                MenuItem::action("信息面板", ShowInfo),
            ]),
        ]);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
                let request = receive
                    .try_recv()
                    .ok()
                    .map(Some)
                    .or_else(|| _lock.as_ref().and_then(|_| system::incoming()));
                if let Some(path) = request {
                    cx.update(|cx| {
                        for handle in cx.windows() {
                            if let Some(viewer) = handle.downcast::<Viewer>()
                                && viewer
                                    .update(cx, |v, w, cx| {
                                        if v.work.editor || v.work.batch {
                                            return false;
                                        }
                                        w.activate_window();
                                        if let Some(p) = path.clone() {
                                            v.open(p, cx)
                                        }
                                        true
                                    })
                                    .unwrap_or(false)
                            {
                                return;
                            }
                        }
                        Viewer::launch(path, Panel::None, None, cx);
                    });
                }
            }
        })
        .detach();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        Viewer::launch(path, Panel::None, None, cx);
        cx.activate(true);
    });
}
