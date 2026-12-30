mod heic;
pub mod psd;
use crate::formats;
use gpui::{Image, ImageFormat, RenderImage, SvgRenderer};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub fn siblings(path: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = path
        .parent()
        .and_then(|dir| dir.read_dir().ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| formats::SUPPORTED_EXT.contains(&extension(p).as_str()) && p.is_file())
        .collect();
    if !paths.iter().any(|p| p == path) {
        paths.push(path.to_owned());
    }
    paths.sort_by_cached_key(|p| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    });
    paths
}

pub fn load(path: &Path, svg: SvgRenderer) -> Result<Arc<RenderImage>, String> {
    let ext = extension(path);
    let format = match ext.as_str() {
        "gif" => Some(ImageFormat::Gif),
        "webp" => Some(ImageFormat::Webp),
        "svg" => Some(ImageFormat::Svg),
        _ => None,
    };
    if let Some(format) = format {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        return Image::from_bytes(format, bytes)
            .to_image_data(svg)
            .map_err(|e| e.to_string());
    }

    Ok(render(crate::edit::pipeline::preview(
        &path.to_string_lossy(),
        &[],
    )?))
}

pub fn decode_any(path: &str) -> Result<image::DynamicImage, String> {
    match extension(Path::new(path)).as_str() {
        "heic" | "heif" | "hif" => heic::decode(path).or_else(|_| portable_decode(path)),
        "avif" => portable_decode(path),
        "psd" => psd::decode(path),
        _ => image::ImageReader::open(path)
            .and_then(|r| r.with_guessed_format())
            .map_err(|e| e.to_string())?
            .decode()
            .map_err(|e| e.to_string()),
    }
}

fn portable_decode(path: &str) -> Result<image::DynamicImage, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let decoded = heifer::decode(&bytes).map_err(|e| e.to_string())?;
    image::RgbaImage::from_raw(decoded.width, decoded.height, decoded.to_rgba8())
        .map(Into::into)
        .ok_or_else(|| "解码失败".into())
}

pub fn render(image: image::DynamicImage) -> Arc<RenderImage> {
    let mut pixels = image.into_rgba8();
    // GPUI RenderImage 使用 BGRA。
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([image::Frame::new(pixels)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_preserves_dimensions_and_converts_to_bgra() {
        let path = Path::new("icons/icon.png");
        let image = load(path, SvgRenderer::new(Arc::new(()))).unwrap();
        let rgba = image::open(path).unwrap().into_rgba8();
        let size = image.size(0);
        assert_eq!(
            (size.width.0 as u32, size.height.0 as u32),
            rgba.dimensions()
        );
        let data = image.as_bytes(0).unwrap();
        assert_eq!(data.len(), rgba.as_raw().len());
        for (bgra, pixel) in data.chunks_exact(4).zip(rgba.pixels()) {
            let [r, g, b, a] = pixel.0;
            assert_eq!(bgra, [b, g, r, a]);
        }
    }

    #[test]
    fn directory_navigation_includes_selected_file_once() {
        let path = std::path::absolute("icons/icon.ico").unwrap();
        let paths = siblings(&path);
        assert_eq!(paths.iter().filter(|p| **p == path).count(), 1);
        assert!(paths.iter().any(|p| p.ends_with("icon.png")));
        assert!(!paths.iter().any(|p| p.ends_with("icon.icns")));
    }
}

#[test]
fn portable_heic() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.heic");
    let rgba = image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 0, 0, 255]));
    let bytes = heifer::encode_rgba8(64, 64, rgba.as_raw(), &heifer::EncodeOptions::new()).unwrap();
    std::fs::write(&path, bytes).unwrap();
    let image = portable_decode(path.to_str().unwrap())
        .unwrap()
        .into_rgba8();
    assert_eq!(image.dimensions(), (64, 64));
    assert!(image.get_pixel(0, 0)[0] > 200);
}
