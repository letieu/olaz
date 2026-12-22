//! Voice-message playback: decode a downloaded voice file via ffmpeg and play
//! it through the default output device with a seekable, speed-adjustable handle.

use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::io::Read;
use std::sync::{
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    Arc,
};
use std::thread::{self};

fn hide_console_window(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

const MAX_DECODED_VOICE_BYTES: u64 = 64 * 1024 * 1024;

pub fn decode_audio_file_to_pcm(path: &std::path::Path, target_rate: u32) -> Result<Vec<f32>> {
    let rate_str = target_rate.max(8000).to_string();
    let mut cmd = std::process::Command::new("ffmpeg");
    hide_console_window(&mut cmd);
    let mut child = cmd
        .args([
            "-v",
            "error",
            "-i",
            path.to_string_lossy().as_ref(),
            "-f",
            "f32le",
            "-ac",
            "1",
            "-ar",
            &rate_str,
            "pipe:1",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| anyhow::anyhow!("Không chạy được ffmpeg để giải mã thoại ({e})"))?;

    let mut raw = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        stdout
            .take(MAX_DECODED_VOICE_BYTES + 1)
            .read_to_end(&mut raw)?;
    }
    let status = child.wait()?;
    if raw.len() as u64 > MAX_DECODED_VOICE_BYTES {
        anyhow::bail!("Tệp tin nhắn thoại vượt quá giới hạn giải mã");
    }
    if !status.success() || raw.len() < 4 {
        anyhow::bail!("Giải mã tệp thoại thất bại");
    }
    let mut samples = Vec::with_capacity(raw.len() / 4);
    for &chunk in raw.as_chunks::<4>().0 {
        samples.push(f32::from_le_bytes(chunk));
    }
    Ok(samples)
}

#[derive(Clone)]
struct PlaybackAtomics {
    cursor_x256: Arc<AtomicU64>,
    speed_x100: Arc<AtomicU32>,
    paused: Arc<AtomicBool>,
    stopped: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
}

fn write_playback_samples<S: Copy>(
    out: &mut [S],
    channels: usize,
    samples: &[f32],
    state: &PlaybackAtomics,
    from_f32: fn(f32) -> S,
    zero: S,
) {
    if state.stopped.load(Ordering::Relaxed)
        || state.paused.load(Ordering::Relaxed)
        || state.finished.load(Ordering::Relaxed)
    {
        out.fill(zero);
        return;
    }
    let ch = channels.max(1);
    let speed = state.speed_x100.load(Ordering::Relaxed).clamp(50, 400) as u64;
    let step_x256 = (speed * 256) / 100;
    let mut pos_x256 = state.cursor_x256.load(Ordering::Relaxed);
    for frame in out.chunks_mut(ch) {
        let idx = (pos_x256 >> 8) as usize;
        if idx >= samples.len() {
            state.finished.store(true, Ordering::Relaxed);
            frame.fill(zero);
            continue;
        }
        let frac = (pos_x256 & 0xFF) as f32 / 256.0;
        let s0 = samples[idx];
        let s1 = samples.get(idx + 1).copied().unwrap_or(s0);
        let val = s0 + (s1 - s0) * frac;
        let encoded = from_f32(val.clamp(-1.0, 1.0));
        frame.fill(encoded);
        pos_x256 = pos_x256.saturating_add(step_x256);
    }
    state.cursor_x256.store(pos_x256, Ordering::Relaxed);
}

/// Send-safe handle for in-app voice playback with pause, seek, and speed control.
pub struct VoicePlaybackHandle {
    msg_id: String,
    sample_rate: u32,
    total_samples: usize,
    cursor_x256: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    stopped: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    speed_x100: Arc<AtomicU32>,
}

impl Drop for VoicePlaybackHandle {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

impl VoicePlaybackHandle {
    /// Decode `path` and begin in-app playback on a dedicated audio thread.
    pub fn start_file(msg_id: String, path: &std::path::Path) -> Result<Self> {
        let host = cpal::default_host();
        let output_dev = host
            .default_output_device()
            .ok_or_else(|| anyhow::anyhow!("Không tìm thấy thiết bị phát âm thanh"))?;
        let out_cfg = output_dev.default_output_config()?;
        let out_rate = out_cfg.sample_rate().0.max(1);
        let out_channels = (out_cfg.channels() as usize).max(1);
        let sample_format = out_cfg.sample_format();
        let cfg_std: cpal::StreamConfig = out_cfg.into();

        let samples = Arc::new(decode_audio_file_to_pcm(path, out_rate)?);
        let total_samples = samples.len();
        let cursor_x256 = Arc::new(AtomicU64::new(0));
        let paused = Arc::new(AtomicBool::new(false));
        let stopped = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let speed_x100 = Arc::new(AtomicU32::new(100));

        let shared_state = PlaybackAtomics {
            cursor_x256: cursor_x256.clone(),
            speed_x100: speed_x100.clone(),
            paused: paused.clone(),
            stopped: stopped.clone(),
            finished: finished.clone(),
        };
        let loop_state = shared_state.clone();

        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<Result<()>>(1);
        thread::Builder::new()
            .name("voice-play".into())
            .spawn(move || {
                let build_res = match sample_format {
                    cpal::SampleFormat::F32 => {
                        let s = samples.clone();
                        let st = shared_state.clone();
                        output_dev.build_output_stream(
                            &cfg_std,
                            move |out: &mut [f32], _| {
                                write_playback_samples(
                                    out,
                                    out_channels,
                                    &s,
                                    &st,
                                    |v| v,
                                    0.0_f32,
                                );
                            },
                            |e| eprintln!("voice output stream error: {e}"),
                            None,
                        )
                    }
                    cpal::SampleFormat::I16 => {
                        let s = samples.clone();
                        let st = shared_state.clone();
                        output_dev.build_output_stream(
                            &cfg_std,
                            move |out: &mut [i16], _| {
                                write_playback_samples(
                                    out,
                                    out_channels,
                                    &s,
                                    &st,
                                    |v| (v * i16::MAX as f32) as i16,
                                    0_i16,
                                );
                            },
                            |e| eprintln!("voice output stream error: {e}"),
                            None,
                        )
                    }
                    cpal::SampleFormat::U16 => {
                        let s = samples.clone();
                        let st = shared_state.clone();
                        output_dev.build_output_stream(
                            &cfg_std,
                            move |out: &mut [u16], _| {
                                write_playback_samples(
                                    out,
                                    out_channels,
                                    &s,
                                    &st,
                                    |v| ((v * 0.5 + 0.5) * u16::MAX as f32) as u16,
                                    32768_u16,
                                );
                            },
                            |e| eprintln!("voice output stream error: {e}"),
                            None,
                        )
                    }
                    fmt => {
                        let _ = ready_tx.send(Err(anyhow::anyhow!(
                            "Định dạng âm thanh đầu ra không hỗ trợ ({fmt:?})"
                        )));
                        return;
                    }
                };
                let stream = match build_res {
                    Ok(st) => st,
                    Err(e) => {
                        let _ = ready_tx.send(Err(anyhow::anyhow!("{e}")));
                        return;
                    }
                };
                if let Err(e) = stream.play() {
                    let _ = ready_tx.send(Err(anyhow::anyhow!("{e}")));
                    return;
                }
                let _ = ready_tx.send(Ok(()));
                while !loop_state.stopped.load(Ordering::Relaxed)
                    && !loop_state.finished.load(Ordering::Relaxed)
                {
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                drop(stream);
            })?;

        match ready_rx.recv() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e),
            Err(e) => anyhow::bail!("Luồng phát âm thanh dừng bất ngờ ({e})"),
        }

        Ok(Self {
            msg_id,
            sample_rate: out_rate,
            total_samples,
            cursor_x256,
            paused,
            stopped,
            finished,
            speed_x100,
        })
    }

    pub fn msg_id(&self) -> &str {
        &self.msg_id
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn toggle_pause(&self) {
        let now = self.paused.load(Ordering::Relaxed);
        self.paused.store(!now, Ordering::Relaxed);
    }

    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }

    pub fn progress(&self) -> f32 {
        let cur = (self.cursor_x256.load(Ordering::Relaxed) >> 8) as f32;
        (cur / self.total_samples.max(1) as f32).clamp(0.0, 1.0)
    }

    pub fn position_secs(&self) -> u64 {
        let cur = self.cursor_x256.load(Ordering::Relaxed) >> 8;
        cur / self.sample_rate.max(1) as u64
    }

    pub fn duration_secs(&self) -> u64 {
        (self.total_samples as u64)
            .div_ceil(self.sample_rate.max(1) as u64)
            .max(1)
    }

    pub fn seek_fraction(&self, frac: f32) {
        let target_idx = ((frac.clamp(0.0, 1.0) * self.total_samples as f32) as u64)
            .min(self.total_samples.saturating_sub(1) as u64);
        self.finished.store(false, Ordering::Relaxed);
        self.cursor_x256.store(target_idx << 8, Ordering::Relaxed);
    }

    pub fn speed_x100(&self) -> u32 {
        self.speed_x100.load(Ordering::Relaxed)
    }

    pub fn cycle_speed(&self) -> u32 {
        let next = match self.speed_x100.load(Ordering::Relaxed) {
            100 => 150,
            150 => 200,
            _ => 100,
        };
        self.speed_x100.store(next, Ordering::Relaxed);
        next
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

/// Open a file with the OS default application. Returns whether launch succeeded.
pub fn open_file_in_os_default(path: &std::path::Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut std::ffi::c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let path_s = path.display().to_string();
        let mut file: Vec<u16> = path_s.encode_utf16().collect();
        file.push(0);
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                5,
            )
        };
        result > 32
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .is_ok()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .is_ok()
    }
}

