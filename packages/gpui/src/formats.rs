pub const SUPPORTED_EXT: &[&str] = &[
    "jpg", "jpeg", "jpe", "jfif", "png", "gif", "webp", "bmp", "ico", "svg", "tiff", "tif", "avif",
    "heic", "heif", "hif", "tga", "pbm", "pgm", "ppm", "pnm", "dds", "hdr", "exr", "qoi", "psd",
];

/// 可直接改写原图的扩展名（heic 无编码器、svg 矢量、gif 动图会丢帧）→ 保存格式名。
pub fn editable_ext_format(ext: &str) -> Option<&'static str> {
    match ext {
        "jpg" => Some("jpeg"),
        "jpeg" => Some("jpeg"),
        "jpe" => Some("jpeg"),
        "jfif" => Some("jpeg"),
        "png" => Some("png"),
        "webp" => Some("webp"),
        "bmp" => Some("bmp"),
        "tiff" => Some("tiff"),
        "tif" => Some("tiff"),
        "avif" => Some("avif"),
        "tga" => Some("tga"),
        "qoi" => Some("qoi"),
        "exr" => Some("exr"),
        _ => None,
    }
}
