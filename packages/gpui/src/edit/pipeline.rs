//! 编辑管线与编码落盘：另存为 / 保存到原图 / 批量转换共用。
//!
//! 管线：EXIF 归一化 → 旋转 → 镜像 → 裁剪 → 改尺寸 → 标记烘焙（marks 模块）
//! → 按目标格式 + 质量编码写盘。

use std::path::{Path, PathBuf};

use super::marks::{Mark, bake_marks};
use crate::decode::decode_any;
use crate::formats;
use crate::info::exif_orientation;

/// 裁剪矩形：显示空间（EXIF 归一化 + 旋转 + 镜像之后）的像素坐标，左上原点。
#[derive(Clone)]
pub(crate) struct CropRect {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) w: u32,
    pub(crate) h: u32,
}

/// 一次编辑/转换的完整参数。crop/resize/quality 为 None 即不做该步。
#[derive(Clone, Default)]
pub(crate) struct ImageEdits {
    pub(crate) rotation: u32,
    pub(crate) flip: bool,
    pub(crate) crop: Option<CropRect>,
    pub(crate) resize: Option<(u32, u32)>,
    pub(crate) marks: Vec<Mark>,
}

/// 目标格式名 → ImageFormat。
pub(crate) fn parse_format(format: &str) -> Result<image::ImageFormat, String> {
    Ok(match format {
        "jpeg" => image::ImageFormat::Jpeg,
        "png" => image::ImageFormat::Png,
        "webp" => image::ImageFormat::WebP,
        "bmp" => image::ImageFormat::Bmp,
        "tiff" => image::ImageFormat::Tiff,
        "gif" => image::ImageFormat::Gif,
        "ico" => image::ImageFormat::Ico,
        "tga" => image::ImageFormat::Tga,
        "ppm" => image::ImageFormat::Pnm,
        "qoi" => image::ImageFormat::Qoi,
        "ff" => image::ImageFormat::Farbfeld,
        "avif" => image::ImageFormat::Avif,
        "exr" => image::ImageFormat::OpenExr,
        _ => return Err(format!("不支持的保存格式：{format}")),
    })
}

/// 编辑管线：EXIF 归一化 → 旋转 → 镜像 → 裁剪 → 改尺寸。
///
/// 原生格式时会应用 EXIF Orientation，裁剪框在摆正后的画面上框选，编码侧必须
/// 做同样的归一化才能对齐；旋转/镜像之后像素与所见一致，两边零换算。
pub fn preview(path: &str, steps: &[ImageEdits]) -> Result<image::DynamicImage, String> {
    let mut img = decode_any(path)?;
    let path = Path::new(path);
    if !matches!(
        path.extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "heic" | "hif" | "heif" | "avif"
    ) && let Some(o) = exif_orientation(path)
    {
        img.apply_orientation(o);
    }
    for edits in steps {
        if !matches!(edits.rotation, 0 | 90 | 180 | 270) {
            return Err(format!("无效的旋转角度：{}", edits.rotation));
        }
        match edits.rotation {
            90 => img = img.rotate90(),
            180 => img = img.rotate180(),
            270 => img = img.rotate270(),
            _ => {}
        }
        if edits.flip {
            img = img.fliph();
        }
        // 标记坐标换算基准：裁剪偏移 + 改尺寸缩放（见 marks::bake_marks）
        let (mut crop_x, mut crop_y) = (0.0f64, 0.0f64);
        if let Some(c) = &edits.crop {
            // 与图片边界求交集；交集为空说明是空框/完全越界，静默忽略
            let x = c.x.min(img.width());
            let y = c.y.min(img.height());
            let w = c.w.min(img.width() - x);
            let h = c.h.min(img.height() - y);
            if w > 0 && h > 0 {
                img = img.crop_imm(x, y, w, h);
                crop_x = x as f64;
                crop_y = y as f64;
            }
        }
        let (mut sx, mut sy) = (1.0f64, 1.0f64);
        if let Some((rw, rh)) = edits.resize {
            let (rw, rh) = (rw.max(1), rh.max(1));
            if rw != img.width() || rh != img.height() {
                sx = rw as f64 / img.width() as f64;
                sy = rh as f64 / img.height() as f64;
                img = img.resize_exact(rw, rh, image::imageops::FilterType::Lanczos3);
            }
        }
        if !edits.marks.is_empty() {
            img = bake_marks(img, &edits.marks, crop_x, crop_y, sx, sy);
        }
    }
    Ok(img)
}

/// 把处理好的图片按目标格式 + 质量编码落盘，返回文件字节数。
fn encode_image_to(
    mut img: image::DynamicImage,
    dest: &Path,
    format: image::ImageFormat,
    quality: Option<u8>,
) -> Result<u64, String> {
    // ICO 规范要求尺寸 ≤256×256：等比缩进 256 内再编码
    if format == image::ImageFormat::Ico {
        let m = img.width().max(img.height());
        if m > 256 {
            img = img.thumbnail(256, 256);
        }
    }
    if format == image::ImageFormat::OpenExr {
        img = image::DynamicImage::ImageRgba32F(img.into_rgba32f());
    }
    if format == image::ImageFormat::Farbfeld {
        img = image::DynamicImage::ImageRgba16(img.into_rgba16());
    }
    if format == image::ImageFormat::Jpeg {
        // save_with_format 不带质量参数，JPEG 走编码器指定（1~100）
        let f = std::fs::File::create(dest).map_err(|e| format!("保存失败：{e}"))?;
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
            std::io::BufWriter::new(f),
            quality.unwrap_or(85),
        );
        img.into_rgb8()
            .write_with_encoder(enc)
            .map_err(|e| format!("保存失败：{e}"))?;
    } else {
        img.save_with_format(dest, format)
            .map_err(|e| format!("保存失败：{e}"))?;
    }
    std::fs::metadata(dest)
        .map(|m| m.len())
        .map_err(|e| format!("读取结果失败：{e}"))
}

/// 目标路径已存在时自动加 -2/-3… 后缀（p-2.jpg，不是 p.jpg-2），返回不冲突的路径。
/// 批量转换逐项串行调用：同批同名文件因前一项已落盘也能正确错开。
pub(crate) fn unique_dest(dest: String) -> String {
    let p = PathBuf::from(&dest);
    if !p.exists() {
        return dest;
    }
    let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image")
        .to_string();
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for i in 2.. {
        let cand = dir.join(format!("{stem}-{i}{ext}"));
        if !cand.exists() {
            return cand.to_string_lossy().into_owned();
        }
    }
    unreachable!()
}

/// 另存为和批量转换共用的输出格式。
pub const OUTPUTS: &[&str] = &[
    "jpg", "png", "webp", "bmp", "tiff", "gif", "ico", "tga", "ppm", "qoi", "ff", "avif", "exr",
];

fn format_name(ext: &str) -> &str {
    formats::editable_ext_format(ext).unwrap_or(ext)
}

pub fn export(
    src: &Path,
    dest: &Path,
    steps: &[ImageEdits],
    quality: u8,
    original: bool,
) -> Result<u64, String> {
    let input = crate::decode::extension(src);
    let output = crate::decode::extension(dest);
    let same = src == dest;
    let unchanged = steps.is_empty() && original && format_name(&input) == format_name(&output);
    if same && unchanged {
        return std::fs::metadata(src)
            .map(|m| m.len())
            .map_err(|e| e.to_string());
    }
    if same && formats::editable_ext_format(&input).is_none() {
        return Err("该格式不支持覆盖，请另存为其他格式".into());
    }
    let tmp = tempfile::NamedTempFile::new_in(dest.parent().unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    let bytes = if unchanged {
        std::fs::copy(src, tmp.path()).map_err(|e| e.to_string())?
    } else {
        let fmt = parse_format(format_name(&output))?;
        let img = preview(&src.to_string_lossy(), steps)?;
        encode_image_to(img, tmp.path(), fmt, Some(quality))?
    };
    tmp.persist(dest).map_err(|e| e.to_string())?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let src = Path::new("icons/icon.png");
        let dst = dir.path().join("copy.png");
        export(src, &dst, &[], 85, true).unwrap();
        assert_eq!(std::fs::read(src).unwrap(), std::fs::read(&dst).unwrap());
        let steps = [
            ImageEdits {
                resize: Some((60, 40)),
                ..Default::default()
            },
            ImageEdits {
                rotation: 90,
                ..Default::default()
            },
        ];
        export(&dst, &dst, &steps, 85, false).unwrap();
        assert_eq!(image::image_dimensions(&dst).unwrap(), (40, 60));
        assert!(unique_dest(dst.to_string_lossy().into()).ends_with("copy-2.png"));
        let jpg = dir.path().join("converted.jpg");
        export(&dst, &jpg, &[], 75, false).unwrap();
        assert_eq!(image::image_dimensions(jpg).unwrap(), (40, 60));
    }
}

#[test]
fn export_formats() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("test.png");
    image::RgbaImage::from_pixel(32, 16, image::Rgba([64, 128, 32, 200]))
        .save(&src)
        .unwrap();
    for ext in OUTPUTS {
        let dst = dir.path().join(format!("out.{ext}"));
        export(&src, &dst, &[], 85, false).unwrap_or_else(|e| panic!("{ext}: {e}"));
        let image = crate::decode::decode_any(&dst.to_string_lossy())
            .unwrap_or_else(|e| panic!("{ext}: {e}"));
        assert_eq!((image.width(), image.height()), (32, 16));
    }
}

#[test]
fn failed_export_leaves_destination_intact() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("copy.png");
    std::fs::write(&dest, b"keep").unwrap();
    assert!(export(&dir.path().join("missing.jpg"), &dest, &[], 85, false).is_err());
    assert_eq!(std::fs::read(&dest).unwrap(), b"keep");
}
