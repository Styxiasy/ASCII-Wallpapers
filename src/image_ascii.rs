//! Secure image loading and conversion to an ASCII cell grid.

use std::io::Read;
use std::path::Path;

use image::{ImageFormat, ImageReader, RgbImage};

use crate::canvas::{CELL_H, CELL_W};
use crate::security;

/// Maximum width of the internal sampling grid. Output can be any size: the
/// renderer samples this grid bilinearly.
pub const ART_GRID_W: usize = 400;

pub struct CustomArt {
    pub w: usize,
    pub h: usize,
    /// Row-major RGB values, length w*h.
    pub rgb: Vec<[u8; 3]>,
    pub src_w: u32,
    pub src_h: u32,
}

impl CustomArt {
    /// Load an image with strict limits and convert it to a fitted cell grid.
    pub fn from_path(path: &Path) -> Result<Self, String> {
        let img = security::load_image_secure(path)?;
        Ok(Self::from_image(&img))
    }

    pub fn from_image(img: &RgbImage) -> Self {
        let (sw, sh) = (img.width(), img.height());
        let gw = ART_GRID_W;
        let gh = fit_rows(gw, sw, sh).clamp(1, 400);
        let resized = image::imageops::resize(img, gw as u32, gh as u32, image::imageops::FilterType::Triangle);
        let mut rgb = Vec::with_capacity(gw * gh);
        for px in resized.pixels() {
            rgb.push([px[0], px[1], px[2]]);
        }
        Self {
            w: gw,
            h: gh,
            rgb,
            src_w: sw,
            src_h: sh,
        }
    }

    /// Bilinear sample at (u, v) in 0..1.
    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> [u8; 3] {
        let fx = u.clamp(0.0, 1.0) * (self.w - 1) as f32;
        let fy = v.clamp(0.0, 1.0) * (self.h - 1) as f32;
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.w - 1);
        let y1 = (y0 + 1).min(self.h - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let a = self.rgb[y0 * self.w + x0];
        let b = self.rgb[y0 * self.w + x1];
        let c = self.rgb[y1 * self.w + x0];
        let d = self.rgb[y1 * self.w + x1];
        let mut out = [0u8; 3];
        for i in 0..3 {
            let top = a[i] as f32 + (b[i] as f32 - a[i] as f32) * tx;
            let bot = c[i] as f32 + (d[i] as f32 - c[i] as f32) * tx;
            out[i] = (top + (bot - top) * ty).clamp(0.0, 255.0) as u8;
        }
        out
    }
}

/// Number of text rows needed for `cols` columns so the picture keeps its
/// aspect ratio with 8x12 cells.
pub fn fit_rows(cols: usize, img_w: u32, img_h: u32) -> usize {
    if img_w == 0 {
        return 1;
    }
    let r = cols as f32 * (img_h as f32 / img_w as f32) * (CELL_W as f32 / CELL_H as f32);
    (r.round() as usize).max(1)
}

/// List image files in a folder (non-recursive, allowlisted extensions only).
/// The list is sorted and capped so a huge folder cannot freeze the UI.
pub fn scan_folder(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let rd = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return out,
    };
    for entry in rd.flatten() {
        if out.len() >= 200 {
            break;
        }
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some(e) => e.to_ascii_lowercase(),
            None => continue,
        };
        if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "bmp") {
            if let Some(s) = path.to_str() {
                out.push(s.to_string());
            }
        }
    }
    out.sort();
    out
}

/// Decode with a hard byte cap (used by `security::load_image_secure`).
pub fn decode_limited(path: &Path, max_bytes: u64) -> Result<RgbImage, String> {
    let ext_ok = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "bmp"))
        .unwrap_or(false);
    if !ext_ok {
        return Err("Unsupported file type. Use PNG, JPG or BMP.".to_string());
    }
    let meta = std::fs::metadata(path).map_err(|_| "Cannot read the file.".to_string())?;
    if !meta.is_file() {
        return Err("Not a regular file.".to_string());
    }
    if meta.len() > max_bytes {
        return Err(format!("File is too large. Limit is {} MB.", max_bytes / (1024 * 1024)));
    }
    let file = std::fs::File::open(path).map_err(|_| "Cannot open the file.".to_string())?;
    let mut bytes = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Read error.".to_string())?;
    if bytes.len() as u64 > max_bytes {
        return Err("File grew while reading. Refused.".to_string());
    }
    let reader = ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|_| "Unknown image format.".to_string())?;
    match reader.format() {
        Some(ImageFormat::Png) | Some(ImageFormat::Jpeg) | Some(ImageFormat::Bmp) => {}
        _ => return Err("Format is not allowed. Use PNG, JPG or BMP.".to_string()),
    }
    let (iw, ih) = reader
        .into_dimensions()
        .map_err(|_| "Corrupt image header.".to_string())?;
    security::check_dimensions(iw, ih)?;
    // Decode from the same checked bytes.
    let img = image::load_from_memory(&bytes).map_err(|_| "The image cannot be decoded.".to_string())?;
    Ok(img.to_rgb8())
}
