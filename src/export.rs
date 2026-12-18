//! Video export: built-in MJPEG AVI writer (no external tools) and an optional
//! H.264 MP4 path through ffmpeg when it is installed on the machine.

use std::fs::File;
use std::io::{BufWriter, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use image::codecs::jpeg::JpegEncoder;

use crate::canvas::{render_custom, render_field, RenderParams};
use crate::image_ascii::CustomArt;
use crate::scenes::{Field, SCENES};
use crate::security;

#[derive(Clone)]
pub struct ExportJob {
    pub scene: usize,
    pub custom: Option<Arc<CustomArt>>,
    pub params: RenderParams,
    pub width: usize,
    pub height: usize,
    pub fps: u32,
    pub frames: u32,
    pub jpeg_quality: u8,
    pub out_path: PathBuf,
    pub format: ExportFormat,
    /// Scene time at frame 0 (so export starts where the preview is).
    pub start_time: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Avi,
    Mp4,
}

impl ExportFormat {
    pub fn ext(self) -> &'static str {
        match self {
            ExportFormat::Avi => "avi",
            ExportFormat::Mp4 => "mp4",
        }
    }
}

#[derive(Clone, Default)]
pub struct ExportProgress {
    pub done: Arc<AtomicU64>,
    pub total: u64,
    pub cancel: Arc<AtomicBool>,
    pub finished: Arc<AtomicBool>,
    pub error: Arc<std::sync::Mutex<Option<String>>>,
    pub result_path: Arc<std::sync::Mutex<Option<PathBuf>>>,
}

impl ExportProgress {
    pub fn new(total: u64) -> Self {
        Self {
            done: Arc::new(AtomicU64::new(0)),
            total,
            cancel: Arc::new(AtomicBool::new(false)),
            finished: Arc::new(AtomicBool::new(false)),
            error: Arc::new(std::sync::Mutex::new(None)),
            result_path: Arc::new(std::sync::Mutex::new(None)),
        }
    }
    pub fn frames_done(&self) -> u64 {
        self.done.load(Ordering::Relaxed)
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }
    pub fn take_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|mut g| g.take())
    }
    pub fn take_path(&self) -> Option<PathBuf> {
        self.result_path.lock().ok().and_then(|mut g| g.take())
    }
}

fn le16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn le32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn fourcc(out: &mut Vec<u8>, s: &[u8; 4]) {
    out.extend_from_slice(s);
}

/// Minimal AVI (RIFF) container with one MJPEG video stream and an idx1 index.
struct AviWriter {
    out: BufWriter<File>,
    frames: u32,
    frame_sizes: Vec<u32>,
    movi_start: u64,
}

impl AviWriter {
    fn new(path: &Path, width: u32, height: u32, fps: u32, frames: u32) -> std::io::Result<Self> {
        let file = File::create(path)?;
        let mut w = BufWriter::new(file);
        // RIFF header (sizes patched at the end).
        w.write_all(b"RIFF")?;
        w.write_all(&0u32.to_le_bytes())?;
        w.write_all(b"AVI ")?;
        // LIST hdrl
        let mut hdrl = Vec::new();
        fourcc(&mut hdrl, b"LIST");
        // body = avih chunk (8+56) + LIST strl (8 + 4 + (8+56) + (8+40))
        le32(&mut hdrl, 4 + (8 + 56) + (8 + 4 + (8 + 56) + (8 + 40)));
        fourcc(&mut hdrl, b"hdrl");
        // avih
        fourcc(&mut hdrl, b"avih");
        le32(&mut hdrl, 56);
        le32(&mut hdrl, (1_000_000 + fps / 2) / fps); // microseconds per frame
        le32(&mut hdrl, 0); // max bytes/sec (unknown)
        le32(&mut hdrl, 0); // padding granularity
        le32(&mut hdrl, 0x10); // AVIF_HASINDEX
        le32(&mut hdrl, frames);
        le32(&mut hdrl, 0);
        le32(&mut hdrl, 1); // streams
        le32(&mut hdrl, 0); // suggested buffer size
        le32(&mut hdrl, width);
        le32(&mut hdrl, height);
        for _ in 0..4 {
            le32(&mut hdrl, 0);
        }
        // LIST strl
        fourcc(&mut hdrl, b"LIST");
        le32(&mut hdrl, 4 + 8 + 56 + 8 + 40);
        fourcc(&mut hdrl, b"strl");
        // strh
        fourcc(&mut hdrl, b"strh");
        le32(&mut hdrl, 56);
        fourcc(&mut hdrl, b"vids");
        fourcc(&mut hdrl, b"MJPG");
        le32(&mut hdrl, 0); // flags
        le16(&mut hdrl, 0); // priority
        le16(&mut hdrl, 0); // language
        le32(&mut hdrl, 0); // initial frames
        le32(&mut hdrl, 1); // scale
        le32(&mut hdrl, fps); // rate
        le32(&mut hdrl, 0); // start
        le32(&mut hdrl, frames); // length
        le32(&mut hdrl, 0); // suggested buffer
        le32(&mut hdrl, 10000); // quality
        le32(&mut hdrl, 0); // sample size
        le16(&mut hdrl, 0);
        le16(&mut hdrl, 0);
        le16(&mut hdrl, width as u16);
        le16(&mut hdrl, height as u16);
        // strf (BITMAPINFOHEADER)
        fourcc(&mut hdrl, b"strf");
        le32(&mut hdrl, 40);
        le32(&mut hdrl, 40);
        le32(&mut hdrl, width);
        le32(&mut hdrl, height);
        le16(&mut hdrl, 1);
        le16(&mut hdrl, 24);
        fourcc(&mut hdrl, b"MJPG");
        le32(&mut hdrl, width * height * 3);
        le32(&mut hdrl, 0);
        le32(&mut hdrl, 0);
        le32(&mut hdrl, 0);
        le32(&mut hdrl, 0);
        // riff chunk size must be even
        if hdrl.len() % 2 == 1 {
            hdrl.push(0);
        }
        w.write_all(&hdrl)?;
        // LIST movi
        let movi_list_pos = 12 + hdrl.len() as u64; // position of "LIST"
        w.write_all(b"LIST")?;
        w.write_all(&0u32.to_le_bytes())?;
        w.write_all(b"movi")?;
        let movi_start = movi_list_pos + 12; // first '00dc' chunk
        let _ = movi_list_pos;
        Ok(Self {
            out: w,
            frames,
            frame_sizes: Vec::with_capacity(frames as usize),
            movi_start,
        })
    }

    fn write_frame(&mut self, jpeg: &[u8]) -> std::io::Result<()> {
        self.out.write_all(b"00dc")?;
        self.out.write_all(&(jpeg.len() as u32).to_le_bytes())?;
        self.out.write_all(jpeg)?;
        if jpeg.len() % 2 == 1 {
            self.out.write_all(&[0u8])?;
        }
        self.frame_sizes.push(jpeg.len() as u32);
        Ok(())
    }

    fn finish(mut self) -> std::io::Result<()> {
        let movi_end = self.out.stream_position()?;
        // LIST size counts the "movi" fourcc plus all chunks.
        let movi_size = (movi_end - self.movi_start + 4) as u32;
        // idx1
        self.out.write_all(b"idx1")?;
        let idx_size = (self.frames as usize * 16) as u32;
        self.out.write_all(&idx_size.to_le_bytes())?;
        let mut offset = 4u32; // relative to "movi" fourcc
        for size in &self.frame_sizes {
            self.out.write_all(b"00dc")?;
            self.out.write_all(&0x10u32.to_le_bytes())?;
            self.out.write_all(&offset.to_le_bytes())?;
            self.out.write_all(&size.to_le_bytes())?;
            offset += 8 + size + (size % 2);
        }
        let riff_size = self.out.stream_position()? as u32 - 8;
        self.out.flush()?;
        // Patch sizes in the header.
        let mut file = self.out.into_inner().map_err(|e| std::io::Error::other(e.to_string()))?;
        use std::io::SeekFrom;
        file.seek(SeekFrom::Start(4))?;
        file.write_all(&riff_size.to_le_bytes())?;
        // The movi LIST size field sits 4 bytes before the "movi" fourcc.
        let movi_list_size_pos = self.movi_start - 8;
        file.seek(SeekFrom::Start(movi_list_size_pos))?;
        file.write_all(&movi_size.to_le_bytes())?;
        file.flush()?;
        Ok(())
    }
}

/// Start the export on a background thread. Returns progress handles at once.
pub fn spawn_export(job: ExportJob) -> ExportProgress {
    let progress = ExportProgress::new(job.frames as u64);
    let prog = progress.clone();
    std::thread::Builder::new()
        .name("ascii-export".into())
        .spawn(move || {
            let result = match job.format {
                ExportFormat::Avi => run_avi(&job, &prog),
                ExportFormat::Mp4 => run_mp4(&job, &prog),
            };
            match result {
                Ok(()) => {
                    if let Ok(mut g) = prog.result_path.lock() {
                        *g = Some(job.out_path.clone());
                    }
                }
                Err(e) => {
                    if let Ok(mut g) = prog.error.lock() {
                        *g = Some(e);
                    }
                }
            }
            prog.finished.store(true, Ordering::Relaxed);
        })
        .ok();
    progress
}

fn render_frame(job: &ExportJob, pixels: &mut [u32], frame_idx: u32) {
    let t = job.start_time + (frame_idx as f32 / job.fps as f32) * job.params.speed;
    if let Some(ref art) = job.custom {
        render_custom(art, &job.params, pixels, job.width, job.height, t);
    } else {
        let f: Field = SCENES[job.scene.min(SCENES.len() - 1)].f;
        render_field(f, &job.params, pixels, job.width, job.height, t);
    }
}

fn pixels_to_rgb(pixels: &[u32], rgb: &mut Vec<u8>) {
    rgb.clear();
    rgb.reserve(pixels.len() * 3);
    for p in pixels {
        rgb.push(((p >> 16) & 0xff) as u8);
        rgb.push(((p >> 8) & 0xff) as u8);
        rgb.push((p & 0xff) as u8);
    }
}

fn run_avi(job: &ExportJob, prog: &ExportProgress) -> Result<(), String> {
    if let Some(parent) = job.out_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Cannot create folder: {e}"))?;
    }
    let w = job.width;
    let h = job.height;
    let mut pixels = vec![0u32; w * h];
    let mut rgb = Vec::with_capacity(w * h * 3);
    let mut jpeg = Vec::with_capacity(256 * 1024);
    let mut avi = AviWriter::new(&job.out_path, w as u32, h as u32, job.fps, job.frames)
        .map_err(|e| format!("Cannot create video file: {e}"))?;
    let quality = job.jpeg_quality.clamp(60, 100);
    for i in 0..job.frames {
        if prog.is_cancelled() {
            drop(avi);
            let _ = std::fs::remove_file(&job.out_path);
            return Err("Export cancelled.".to_string());
        }
        render_frame(job, &mut pixels, i);
        pixels_to_rgb(&pixels, &mut rgb);
        jpeg.clear();
        let mut enc = JpegEncoder::new_with_quality(&mut jpeg, quality);
        enc.encode(&rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8)
            .map_err(|e| format!("JPEG encode failed: {e}"))?;
        avi.write_frame(&jpeg).map_err(|e| format!("Write failed: {e}"))?;
        prog.done.store((i + 1) as u64, Ordering::Relaxed);
    }
    avi.finish().map_err(|e| format!("Finalize failed: {e}"))?;
    Ok(())
}

fn run_mp4(job: &ExportJob, prog: &ExportProgress) -> Result<(), String> {
    let w = job.width;
    let h = job.height;
    // Validate that the output path is the one we expect (no odd extensions).
    let out_str = job.out_path.to_str().ok_or("Bad output path.")?;
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        &format!("{w}x{h}"),
        "-r",
        &job.fps.to_string(),
        "-i",
        "pipe:0",
        "-an",
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "18",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        out_str,
    ]);
    cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child: Child = cmd
        .spawn()
        .map_err(|_| "MP4 export needs ffmpeg on PATH. Use AVI instead.".to_string())?;
    let mut stdin = child.stdin.take().ok_or("Cannot open ffmpeg input.")?;
    let mut pixels = vec![0u32; w * h];
    let mut rgb = Vec::with_capacity(w * h * 3);
    for i in 0..job.frames {
        if prog.is_cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&job.out_path);
            return Err("Export cancelled.".to_string());
        }
        render_frame(job, &mut pixels, i);
        pixels_to_rgb(&pixels, &mut rgb);
        if stdin.write_all(&rgb).is_err() {
            let _ = child.wait();
            return Err("ffmpeg stopped reading frames.".to_string());
        }
        prog.done.store((i + 1) as u64, Ordering::Relaxed);
    }
    drop(stdin);
    let out = child.wait_with_output().map_err(|e| format!("ffmpeg failed: {e}"))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        return Err(format!("ffmpeg failed: {}", msg.chars().take(160).collect::<String>()));
    }
    Ok(())
}

/// Build a validated export job from raw UI values.
#[allow(clippy::too_many_arguments)]
pub fn build_job(
    dir: &Path,
    file_stem: &str,
    format: ExportFormat,
    scene: usize,
    custom: Option<Arc<CustomArt>>,
    params: RenderParams,
    res_idx: usize,
    fps_idx: usize,
    frames: u32,
    quality: u8,
    start_time: f32,
) -> ExportJob {
    let (w, h, _) = security::RESOLUTIONS[security::clamp_resolution(res_idx)];
    let fps = security::FPS_CHOICES[security::clamp_fps(fps_idx)];
    let frames = security::clamp_frames(frames);
    let out_path = security::export_path(dir, file_stem, format.ext());
    ExportJob {
        scene,
        custom,
        params,
        width: w as usize,
        height: h as usize,
        fps,
        frames,
        jpeg_quality: quality.clamp(60, 100),
        out_path,
        format,
        start_time: start_time.max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avi_export_writes_valid_header_and_index() {
        let dir = std::env::temp_dir().join("ascii-wallpapers-test");
        let _ = std::fs::create_dir_all(&dir);
        let job = build_job(
            &dir,
            "unit_test",
            ExportFormat::Avi,
            0,
            None,
            RenderParams::default(),
            0,
            0,
            3,
            85,
            0.0,
        );
        let progress = spawn_export(job.clone());
        // wait for the worker thread
        for _ in 0..200 {
            if progress.is_finished() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(progress.is_finished(), "export did not finish");
        assert!(progress.take_error().is_none(), "export reported an error");
        let path = progress.take_path().expect("no output path");
        assert_eq!(path, job.out_path);
        let data = std::fs::read(&path).expect("read avi");
        assert!(data.len() > 2000);
        assert_eq!(&data[0..4], b"RIFF");
        assert_eq!(&data[8..12], b"AVI ");
        let riff_size = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        assert_eq!(riff_size as usize, data.len() - 8);
        assert!(data.windows(4).any(|w| w == b"00dc"));
        assert!(data.windows(4).any(|w| w == b"idx1"));
        assert_eq!(&data[data.len() - 4 - 16 * 3 - 4..data.len() - 4 - 16 * 3], b"idx1");
        let _ = std::fs::remove_file(&path);
    }
}
