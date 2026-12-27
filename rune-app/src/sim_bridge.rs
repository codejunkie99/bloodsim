#![allow(dead_code)]
//! Direct zero-unsafe Linux bridge between the native Rune GPU Studio and real Apple iOS 27.2
//! devices (`SFBR` shared-memory ring, `SIMHID` Unix socket, `SIMAX` Unix socket, Linux `/proc`
//! process/FD telemetry, `mtlvk` Vulkan GPU state, `features.json`, `system.log`/`mtlvk.log`,
//! and the full 85-model `devicetypes-a64.json` Apple device catalog).

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use rune::Pixels;
use serde_json::Value;

const SIMFB_HDR_BYTES: usize = 4096;
const DARLING_VIEW: &str = "/Volumes/SystemRoot";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeviceCategory {
    All,
    IPhone,
    IPad,
    Watch,
    AppleTV,
    VisionPro,
}

impl DeviceCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::IPhone => "iPhone",
            Self::IPad => "iPad",
            Self::Watch => "Watch",
            Self::AppleTV => "Apple TV",
            Self::VisionPro => "Vision Pro",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChassisStyle {
    DynamicIsland,
    AirUltraThin,
    ClassicNotch,
    ClassicHomeButton,
    FoldableDuo,
    TabletIPad,
    Watch,
    ScreenTV,
}

impl ChassisStyle {
    pub fn from_model(model: &str, w: u32, h: u32) -> Self {
        let lo = model.to_ascii_lowercase();
        if lo.contains("duo") {
            Self::FoldableDuo
        } else if lo.contains("ipad") {
            Self::TabletIPad
        } else if lo.contains("watch") {
            Self::Watch
        } else if lo.contains("apple tv") || lo.contains("vision") {
            Self::ScreenTV
        } else if lo.contains("se ") || lo.ends_with(" se") || (w == 750 && h == 1334) {
            Self::ClassicHomeButton
        } else if lo.contains(" air") {
            Self::AirUltraThin
        } else if lo.contains("iphone 11")
            || lo.contains("iphone 12")
            || lo.contains("iphone 13")
            || (lo.contains("iphone 14") && !lo.contains("pro"))
            || lo.contains("16e")
            || lo.contains("17e")
        {
            Self::ClassicNotch
        } else {
            Self::DynamicIsland
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Self::DynamicIsland => "Dynamic Island",
            Self::AirUltraThin => "Ultra-Thin Air",
            Self::ClassicNotch => "Notch",
            Self::ClassicHomeButton => "Touch ID",
            Self::FoldableDuo => "Foldable Duo",
            Self::TabletIPad => "iPadOS",
            Self::Watch => "watchOS",
            Self::ScreenTV => "tvOS / visionOS",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CatalogModel {
    pub name: String,
    pub identifier: String,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub category: DeviceCategory,
    pub chassis: ChassisStyle,
    pub ios27_ready: bool,
    pub runtime_note: String,
}

#[derive(Clone, Debug)]
pub struct AppleDeviceInfo {
    pub name: String,
    pub dir: PathBuf,
    pub udid: String,
    pub model: String,
    pub runtime: String,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub ring_path: PathBuf,
    pub hid_sock: PathBuf,
    pub running: bool,
    pub hid_ready: bool,
    pub frame_seq: u64,
    pub chassis: ChassisStyle,
}

impl AppleDeviceInfo {
    pub fn pt_dims(&self) -> (u32, u32) {
        let sc = self.scale.max(1);
        (self.width / sc, self.height / sc)
    }
}

#[derive(Clone, Debug)]
pub struct SfbrHeader {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub nslots: u32,
    pub slot_bytes: u32,
    pub seq: u64,
    pub latest: u32,
    pub submits: u64,
    pub copied: u64,
}

#[derive(Clone)]
pub struct LiveFrame {
    pub seq: u64,
    pub src_w: u32,
    pub src_h: u32,
    pub out_w: u32,
    pub out_h: u32,
    pub blit_ms: f64,
    pub pixels: Pixels,
}

#[derive(Clone, Debug, Default)]
pub struct GuestProc {
    pub pid: u64,
    pub name: String,
    pub rss_mb: f64,
    pub cpu_pct: f64,
    pub state: String,
}

#[derive(Clone, Debug, Default)]
pub struct GpuInfo {
    pub found: bool,
    pub pid: u64,
    pub name: String,
    pub driver: String,
    pub rss_mb: f64,
    pub direct_buffers: u64,
    pub texture_used: u64,
    pub texture_max: u64,
    pub sampler_used: u64,
    pub sampler_max: u64,
}

#[derive(Clone, Debug, Default)]
pub struct TelemetrySnapshot {
    pub device: String,
    pub running: bool,
    pub paused: bool,
    pub total_rss_mb: f64,
    pub total_cpu_pct: f64,
    pub uptime_sec: u64,
    pub process_count: usize,
    pub max_rss_mb: f64,
    pub processes: Vec<GuestProc>,
    pub gpu: GpuInfo,
    pub fuse_used_fds: u64,
    pub fuse_max_fds: u64,
    pub darling_used_fds: u64,
    pub darling_max_fds: u64,
    pub aot_current: u64,
    pub aot_total: u64,
    pub aot_code_mb: u64,
    pub aot_hot_blocks: u64,
    pub features: Vec<(String, bool)>,
    pub logs: Vec<String>,
    pub sfbr_submits: u64,
    pub sfbr_copied: u64,
}

#[derive(Clone, Debug)]
pub struct AxNodeInfo {
    pub ref_id: String,
    pub role: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub interactive: bool,
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/home/antigravity"))
}

fn data_home() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg.trim());
        }
    }
    home_dir().join(".local/share")
}

fn x86sim_bin() -> PathBuf {
    let local = home_dir().join(".local/bin/x86sim");
    if local.exists() {
        local
    } else {
        PathBuf::from("x86sim")
    }
}

fn bloodsim_bin() -> PathBuf {
    let repo = PathBuf::from("/home/antigravity/codejunkie99/bloodsim/bloodsim");
    if repo.exists() {
        repo
    } else {
        PathBuf::from("bloodsim")
    }
}

fn default_run_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
        let p = PathBuf::from(xdg.trim());
        if p.exists() && xdg.len() <= 24 {
            return p;
        }
    }
    let uid = Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "1001".to_string());
    let run_u = PathBuf::from(format!("/run/user/{uid}"));
    if run_u.exists() {
        run_u
    } else {
        PathBuf::from(format!("/tmp/x86sim-{uid}"))
    }
}

fn strip_darling(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix(DARLING_VIEW) {
        if rest.starts_with('/') {
            return rest.to_string();
        }
    }
    raw.to_string()
}

fn parse_sim_env(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let body = line.strip_prefix("export ").unwrap_or(line).trim();
        if let Some((k, v)) = body.split_once('=') {
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .or_else(|| v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(v);
            map.insert(k.trim().to_string(), v.to_string());
        }
    }
    map
}

fn parse_u32_prefix(s: &str, fallback: u32) -> u32 {
    let head = s.trim().split('.').next().unwrap_or("");
    head.parse::<u32>().unwrap_or(fallback)
}

#[inline]
fn le_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

#[inline]
fn le_u64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([
        b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7],
    ])
}

pub fn read_sfbr_header(path: &Path) -> Option<SfbrHeader> {
    let f = File::open(path).ok()?;
    let mut buf = [0u8; SIMFB_HDR_BYTES];
    f.read_exact_at(&mut buf, 0).ok()?;
    if &buf[0..4] != b"SFBR" {
        return None;
    }
    Some(SfbrHeader {
        nslots: le_u32(&buf, 8),
        slot_bytes: le_u32(&buf, 12),
        width: le_u32(&buf, 16),
        height: le_u32(&buf, 20),
        stride: le_u32(&buf, 24),
        seq: le_u64(&buf, 32),
        latest: le_u32(&buf, 40),
        submits: le_u64(&buf, 192),
        copied: le_u64(&buf, 216),
    })
}

/// Seqlock-safe direct shared-memory SFBR reader -> single-pass BGRA->RGBA -> `rune::Pixels`.
pub fn read_sfbr_live_frame(ring_path: &Path, rot: u32, div: u32) -> Option<LiveFrame> {
    let t0 = Instant::now();
    let f = File::open(ring_path).ok()?;
    let mut hdr = [0u8; SIMFB_HDR_BYTES];

    for _ in 0..3 {
        f.read_exact_at(&mut hdr, 0).ok()?;
        if &hdr[0..4] != b"SFBR" {
            return None;
        }
        let nslots = le_u32(&hdr, 8);
        let slot_bytes = le_u32(&hdr, 12) as usize;
        let seq_global = le_u64(&hdr, 32);
        let latest = le_u32(&hdr, 40);
        if seq_global == 0 || nslots == 0 || latest >= nslots {
            return None;
        }
        let rec_off = 64 + 32 * (latest as usize);
        let rec_seq = le_u64(&hdr, rec_off);
        if rec_seq == 0 {
            continue;
        }
        let w = le_u32(&hdr, rec_off + 16) as usize;
        let h = le_u32(&hdr, rec_off + 20) as usize;
        let stride = le_u32(&hdr, rec_off + 24) as usize;
        let frame_len = stride.checked_mul(h)?;
        if w == 0 || h == 0 || frame_len > slot_bytes || stride < w * 4 {
            return None;
        }
        let base = (SIMFB_HDR_BYTES + (latest as usize) * slot_bytes) as u64;
        let mut bgra = vec![0u8; frame_len];
        f.read_exact_at(&mut bgra, base).ok()?;

        let mut seq_after = [0u8; 8];
        f.read_exact_at(&mut seq_after, rec_off as u64).ok()?;
        if u64::from_le_bytes(seq_after) != rec_seq {
            continue;
        }

        let (out_w, out_h, rgba) = convert_bgra_to_rgba(&bgra, w, h, stride, rot % 360, div.max(1) as usize);
        let pixels = Pixels::from_rgba(out_w, out_h, rgba);
        return Some(LiveFrame {
            seq: rec_seq,
            src_w: w as u32,
            src_h: h as u32,
            out_w,
            out_h,
            blit_ms: t0.elapsed().as_secs_f64() * 1000.0,
            pixels,
        });
    }
    None
}

fn convert_bgra_to_rgba(bgra: &[u8], w: usize, h: usize, stride: usize, rot: u32, div: usize) -> (u32, u32, Vec<u8>) {
    // Fast single-pass unrotated path (covers 99% of portrait live streaming).
    if rot == 0 {
        let d = div.max(1);
        let rw = (w + d - 1) / d;
        let rh = (h + d - 1) / d;
        let mut out = vec![255u8; rw * rh * 4];
        if d == 1 {
            for y in 0..h {
                let srow = &bgra[y * stride..y * stride + w * 4];
                let drow = &mut out[y * w * 4..(y + 1) * w * 4];
                for x in 0..w {
                    let i = x * 4;
                    drow[i] = srow[i + 2];
                    drow[i + 1] = srow[i + 1];
                    drow[i + 2] = srow[i];
                    drow[i + 3] = 255;
                }
            }
        } else {
            for by in 0..rh {
                let y0 = by * d;
                let y1 = (y0 + d).min(h);
                for bx in 0..rw {
                    let x0 = bx * d;
                    let x1 = (x0 + d).min(w);
                    let n = ((y1 - y0) * (x1 - x0)) as u32;
                    let (mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32);
                    for y in y0..y1 {
                        let row = y * stride;
                        for x in x0..x1 {
                            let o = row + x * 4;
                            sb += bgra[o] as u32;
                            sg += bgra[o + 1] as u32;
                            sr += bgra[o + 2] as u32;
                        }
                    }
                    let half = n / 2;
                    let dst = (by * rw + bx) * 4;
                    out[dst] = ((sr + half) / n) as u8;
                    out[dst + 1] = ((sg + half) / n) as u8;
                    out[dst + 2] = ((sb + half) / n) as u8;
                    out[dst + 3] = 255;
                }
            }
        }
        return (rw as u32, rh as u32, out);
    }

    let (ow, oh) = if rot == 90 || rot == 270 { (h, w) } else { (w, h) };
    let d = div.max(1);
    let rw = (ow + d - 1) / d;
    let rh = (oh + d - 1) / d;
    let mut out = vec![255u8; rw * rh * 4];
    for by in 0..rh {
        let yo = (by * d).min(oh - 1);
        for bx in 0..rw {
            let xo = (bx * d).min(ow - 1);
            let (sx, sy) = match rot {
                90 => (w - 1 - yo, xo),
                180 => (w - 1 - xo, h - 1 - yo),
                270 => (yo, h - 1 - xo),
                _ => (xo, yo),
            };
            let o = sy * stride + sx * 4;
            let dst = (by * rw + bx) * 4;
            out[dst] = bgra[o + 2];
            out[dst + 1] = bgra[o + 1];
            out[dst + 2] = bgra[o];
            out[dst + 3] = 255;
        }
    }
    (rw as u32, rh as u32, out)
}

pub fn is_macos_backend() -> bool {
    cfg!(target_os = "macos")
}

pub fn discover_devices() -> Vec<AppleDeviceInfo> {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::discover_devices();
    }
    let var_dir = data_home().join("x86sim/var");
    let Ok(rd) = fs::read_dir(&var_dir) else {
        return Vec::new();
    };
    let rdir = default_run_dir();
    let mut out = Vec::new();

    for entry in rd.flatten() {
        let fname = entry.file_name().to_string_lossy().to_string();
        if !fname.starts_with("device-a64") {
            continue;
        }
        let dev_dir = entry.path();
        if !dev_dir.is_dir() {
            continue;
        }
        let sim_env_txt = fs::read_to_string(dev_dir.join("sim.env")).unwrap_or_default();
        let env = parse_sim_env(&sim_env_txt);

        let name = fs::read_to_string(dev_dir.join("name"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                fname
                    .strip_prefix("device-a64-")
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "default".to_string())
            });

        let model = fs::read_to_string(dev_dir.join("model"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| env.get("SIMULATOR_MODEL_IDENTIFIER").cloned())
            .unwrap_or_else(|| "iPhone 17 Pro".to_string());

        let runtime = fs::read_to_string(dev_dir.join("runtime"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| env.get("SIMULATOR_RUNTIME_VERSION").cloned())
            .unwrap_or_else(|| "ios-27.2-24B8117-arm64".to_string());

        let udid = env.get("SIMULATOR_UDID").cloned().unwrap_or_default();
        let mut width = parse_u32_prefix(env.get("SIMULATOR_MAINSCREEN_WIDTH").map(|s| s.as_str()).unwrap_or("1206"), 1206);
        let mut height = parse_u32_prefix(env.get("SIMULATOR_MAINSCREEN_HEIGHT").map(|s| s.as_str()).unwrap_or("2622"), 2622);
        let scale = parse_u32_prefix(env.get("SIMULATOR_MAINSCREEN_SCALE").map(|s| s.as_str()).unwrap_or("3"), 3);

        let suffix = fname.strip_prefix("device-").unwrap_or(&fname);
        let rname = format!("x86sim-{suffix}-simfb.ring");
        let ring_path = env
            .get("SIMFB_RING")
            .map(|r| PathBuf::from(strip_darling(r)))
            .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some(rname.as_str()))
            .unwrap_or_else(|| rdir.join(&rname));

        let hid_sock = env
            .get("SIMHID_SOCKET")
            .map(|r| PathBuf::from(strip_darling(r)))
            .unwrap_or_else(|| dev_dir.join("data/simhid.sock"));

        let mut frame_seq = 0u64;
        if let Some(hdr) = read_sfbr_header(&ring_path) {
            frame_seq = hdr.seq;
            if hdr.width > 0 && hdr.height > 0 {
                width = hdr.width;
                height = hdr.height;
            }
        }
        let (sock_ok, hid_ready) = ping_hid(&hid_sock);
        let running = frame_seq > 0 || sock_ok;
        let chassis = ChassisStyle::from_model(&model, width, height);

        out.push(AppleDeviceInfo {
            name,
            dir: dev_dir,
            udid,
            model,
            runtime,
            width,
            height,
            scale,
            ring_path,
            hid_sock,
            running,
            hid_ready,
            frame_seq,
            chassis,
        });
    }

    // Running devices first, then alphabetical.
    out.sort_by(|a, b| b.running.cmp(&a.running).then_with(|| a.name.cmp(&b.name)));
    out
}

pub fn has_duo_runtime() -> bool {
    if cfg!(target_os = "macos") {
        return true;
    }
    let rt_dir = data_home().join("x86sim/runtimes");
    let Ok(rd) = fs::read_dir(rt_dir) else {
        return false;
    };
    rd.flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_string();
        n.contains("24B91016") || n.contains("24C") || n.contains("27.3")
    })
}

pub fn load_device_catalog() -> Vec<CatalogModel> {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::load_device_catalog();
    }
    let p = data_home().join("x86sim/cli/lib/devicetypes-a64.json");
    let Ok(txt) = fs::read_to_string(&p) else {
        return Vec::new();
    };
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&txt) else {
        return Vec::new();
    };
    let duo_rt = has_duo_runtime();
    let mut out = Vec::with_capacity(map.len());
    for (name, val) in map {
        let identifier = val.get("model").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let width = parse_u32_prefix(val.get("w").and_then(|v| v.as_str()).unwrap_or("1206"), 1206);
        let height = parse_u32_prefix(val.get("h").and_then(|v| v.as_str()).unwrap_or("2622"), 2622);
        let scale = parse_u32_prefix(val.get("scale").and_then(|v| v.as_str()).unwrap_or("3"), 3);
        let lo = name.to_ascii_lowercase();
        let category = if lo.contains("ipad") {
            DeviceCategory::IPad
        } else if lo.contains("watch") {
            DeviceCategory::Watch
        } else if lo.contains("apple tv") {
            DeviceCategory::AppleTV
        } else if lo.contains("vision") {
            DeviceCategory::VisionPro
        } else {
            DeviceCategory::IPhone
        };
        let chassis = ChassisStyle::from_model(&name, width, height);
        let is_duo = lo.contains("duo");
        let ios27_ready = if is_duo {
            duo_rt
        } else {
            matches!(category, DeviceCategory::IPhone | DeviceCategory::IPad) && !lo.contains("retail")
        };
        let runtime_note = if is_duo {
            if duo_rt {
                "iOS 27.2 Duo Ready".to_string()
            } else {
                "Duo Build 24B91016s".to_string()
            }
        } else if ios27_ready {
            "iOS 27.2 Ready".to_string()
        } else {
            format!("Fetch {} runtime", category.label())
        };
        out.push(CatalogModel {
            name,
            identifier,
            width,
            height,
            scale,
            category,
            chassis,
            ios27_ready,
            runtime_note,
        });
    }
    out.sort_by(|a, b| {
        let a_duo = a.chassis == ChassisStyle::FoldableDuo;
        let b_duo = b.chassis == ChassisStyle::FoldableDuo;
        b_duo
            .cmp(&a_duo)
            .then_with(|| b.ios27_ready.cmp(&a.ios27_ready))
            .then_with(|| (a.category as u8).cmp(&(b.category as u8)))
            .then_with(|| b.name.cmp(&a.name))
    });
    out
}

// ── Direct UnixSocket SIMHID Client (IndigoHID) ──────────────────────────

fn send_hid_lines(sock_path: &Path, lines: &[String]) -> (bool, String) {
    let Ok(mut stream) = UnixStream::connect(sock_path) else {
        return (false, String::new());
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    for line in lines {
        let payload = format!("{line}\n");
        if stream.write_all(payload.as_bytes()).is_err() {
            return (false, String::new());
        }
    }
    let mut buf = [0u8; 512];
    let n = stream.read(&mut buf).unwrap_or(0);
    let reply = String::from_utf8_lossy(&buf[..n]).trim().to_string();
    (true, reply)
}

pub fn ping_hid(sock_path: &Path) -> (bool, bool) {
    if !sock_path.exists() {
        return (false, false);
    }
    let (ok, reply) = send_hid_lines(sock_path, &["ping".to_string()]);
    (ok && reply.contains("pong"), reply.contains("pong hid=1"))
}

pub fn send_touch(sock_path: &Path, rot: u32, phase: &str, nx: f64, ny: f64) -> bool {
    let (tx, ty) = match rot % 360 {
        90 => (1.0 - ny, nx),
        180 => (1.0 - nx, 1.0 - ny),
        270 => (ny, 1.0 - nx),
        _ => (nx, ny),
    };
    let line = format!("touch {phase} {:.5} {:.5}", tx.clamp(0.0, 1.0), ty.clamp(0.0, 1.0));
    send_hid_lines(sock_path, &[line]).0
}

pub fn send_button(sock_path: &Path, name: &str) -> bool {
    let Ok(mut stream) = UnixStream::connect(sock_path) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    let down = format!("button {name} down\n");
    let up = format!("button {name} up\n");
    if stream.write_all(down.as_bytes()).is_err() {
        return false;
    }
    std::thread::sleep(Duration::from_millis(65));
    stream.write_all(up.as_bytes()).is_ok()
}

pub fn send_app_switcher(sock_path: &Path) -> bool {
    let Ok(mut stream) = UnixStream::connect(sock_path) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
    let _ = stream.write_all(b"touch down 0.50000 0.99000 bottom\n");
    for step in 1..=10 {
        std::thread::sleep(Duration::from_millis(18));
        let y = 0.99 - (0.43 * (step as f64) / 10.0);
        let _ = stream.write_all(format!("touch move 0.50000 {y:.5}\n").as_bytes());
    }
    std::thread::sleep(Duration::from_millis(180));
    stream.write_all(b"touch up 0.50000 0.56000\n").is_ok()
}

pub fn send_rotate(sock_path: &Path, left: bool) -> bool {
    let line = if left { "rotate left" } else { "rotate right" };
    send_hid_lines(sock_path, &[line.to_string()]).0
}

pub fn send_shake(sock_path: &Path) -> bool {
    send_hid_lines(sock_path, &["shake".to_string()]).0
}

pub fn send_hid_key(sock_path: &Path, usage: u32, shift: bool) -> bool {
    let mut lines = Vec::new();
    if shift {
        lines.push("key down 0xe1".to_string());
    }
    lines.push(format!("key down 0x{usage:x}"));
    lines.push(format!("key up 0x{usage:x}"));
    if shift {
        lines.push("key up 0xe1".to_string());
    }
    send_hid_lines(sock_path, &lines).0
}

pub fn ascii_to_hid(ch: char) -> Option<(u32, bool)> {
    match ch {
        'a'..='z' => Some((0x04 + (ch as u32 - 'a' as u32), false)),
        'A'..='Z' => Some((0x04 + (ch as u32 - 'A' as u32), true)),
        '1'..='9' => Some((0x1e + (ch as u32 - '1' as u32), false)),
        '0' => Some((0x27, false)),
        ' ' => Some((0x2c, false)),
        '-' => Some((0x2d, false)),
        '_' => Some((0x2d, true)),
        '=' => Some((0x2e, false)),
        '+' => Some((0x2e, true)),
        '.' => Some((0x37, false)),
        ',' => Some((0x36, false)),
        '/' => Some((0x38, false)),
        ':' => Some((0x33, true)),
        ';' => Some((0x33, false)),
        _ => None,
    }
}

// ── Direct UnixSocket SIMAX Accessibility Tree ───────────────────────────

pub fn query_simax_tree(dev: &AppleDeviceInfo) -> Vec<AxNodeInfo> {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::query_ax_tree(&dev.udid);
    }
    let ax_dir = dev.ring_path.parent().map(Path::to_path_buf).unwrap_or_else(default_run_dir);
    let Ok(rd) = fs::read_dir(&ax_dir) else {
        return Vec::new();
    };
    let prefix = if !dev.udid.is_empty() {
        format!("x86sim-ax-{}-", dev.udid)
    } else {
        "x86sim-ax-".to_string()
    };
    let mut nodes = Vec::new();
    let mut idx = 1u32;

    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with(&prefix) || !name.ends_with(".fg") {
            continue;
        }
        let stem = &name[..name.len() - 3];
        let sock = ax_dir.join(format!("{stem}.sock"));
        let Ok(mut stream) = UnixStream::connect(&sock) else {
            continue;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
        if stream.write_all(b"{\"op\":\"tree\",\"fg\":true}\n").is_err() {
            continue;
        }
        let mut raw = String::new();
        let _ = stream.read_to_string(&mut raw);
        let first_line = raw.lines().next().unwrap_or("");
        let Ok(v) = serde_json::from_str::<Value>(first_line) else {
            continue;
        };
        let Some(arr) = v.get("elements").and_then(|e| e.as_array()) else {
            continue;
        };
        for el in arr {
            let role = el.get("role").and_then(|r| r.as_str()).unwrap_or("element").to_string();
            let label = el.get("label").and_then(|r| r.as_str()).unwrap_or("").to_string();
            let fr = el.get("frame").and_then(|r| r.as_array());
            let (x, y, w, h) = if let Some(a) = fr {
                (
                    a.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    a.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    a.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    a.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                )
            } else {
                (0.0, 0.0, 0.0, 0.0)
            };
            let interactive = matches!(
                role.as_str(),
                "button" | "link" | "textfield" | "searchfield" | "switch" | "icon" | "cell" | "tab"
            ) || el.get("hit").is_some();
            nodes.push(AxNodeInfo {
                ref_id: format!("@e{idx}"),
                role,
                label,
                x,
                y,
                w,
                h,
                interactive,
            });
            idx += 1;
        }
    }
    nodes
}

// ── Live /proc + ps + mtlvk + features + logs Telemetry ──────────────────

fn resolve_state_dir(dev: &AppleDeviceInfo) -> Option<PathBuf> {
    let env = parse_sim_env(&fs::read_to_string(dev.dir.join("sim.env")).unwrap_or_default());
    if let Some(a) = env.get("X86SIM_AUDIO_SOCKET") {
        let p = PathBuf::from(strip_darling(a));
        if let Some(parent) = p.parent() {
            if parent.exists() {
                return Some(parent.to_path_buf());
            }
        }
    }
    if let Some(rdir) = dev.ring_path.parent() {
        if let Ok(rd) = fs::read_dir(rdir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with("x86sim-st-") {
                    return Some(e.path());
                }
            }
        }
    }
    None
}

fn read_proc_fd_limits(pid: u64) -> (u64, u64) {
    let used = fs::read_dir(format!("/proc/{pid}/fd"))
        .map(|rd| rd.count() as u64)
        .unwrap_or(0);
    let max_fds = fs::read_to_string(format!("/proc/{pid}/limits"))
        .ok()
        .and_then(|txt| {
            txt.lines().find(|l| l.starts_with("Max open files")).and_then(|l| {
                let toks: Vec<&str> = l[14..].split_whitespace().collect();
                toks.get(1)
                    .or(toks.first())
                    .and_then(|s| s.parse::<u64>().ok())
            })
        })
        .unwrap_or(4096);
    (used, max_fds)
}

fn extract_proc_name(comm: &str, args: &str) -> String {
    for marker in [".app/", ".appex/", ".xpc/", "RuntimeRoot/"] {
        if let Some(pos) = args.find(marker) {
            let tail = &args[pos + marker.len()..];
            let token = tail.split_whitespace().next().unwrap_or("");
            if let Some(base) = Path::new(token).file_name().and_then(|s| s.to_str()) {
                if !base.is_empty() {
                    return base.to_string();
                }
            }
        }
    }
    comm.to_string()
}

pub fn sample_telemetry(dev: &AppleDeviceInfo, include_aot: bool) -> TelemetrySnapshot {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::sample_telemetry(dev);
    }
    let mut snap = TelemetrySnapshot {
        device: dev.name.clone(),
        running: dev.running,
        ..Default::default()
    };

    if let Some(hdr) = read_sfbr_header(&dev.ring_path) {
        snap.sfbr_submits = hdr.submits;
        snap.sfbr_copied = hdr.copied;
    }

    // Read features.json
    if let Ok(txt) = fs::read_to_string(dev.dir.join("features.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&txt) {
            if let Some(obj) = v.get("features").and_then(|f| f.as_object()) {
                let mut pairs: Vec<(String, bool)> = obj
                    .iter()
                    .filter_map(|(k, b)| b.as_bool().map(|v| (k.clone(), v)))
                    .collect();
                pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                snap.features = pairs;
            }
        }
    }

    // Read mtlvk.gpu + mtlvk.sock.state + logs
    let state_dir = resolve_state_dir(dev);
    if let Some(ref sd) = state_dir {
        if let Ok(txt) = fs::read_to_string(sd.join("mtlvk.gpu")) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                snap.gpu.found = true;
                snap.gpu.pid = v.get("pid").and_then(|x| x.as_u64()).unwrap_or(0);
                snap.gpu.name = v.get("name").and_then(|x| x.as_str()).unwrap_or("llvmpipe").to_string();
                snap.gpu.driver = v.get("driver").and_then(|x| x.as_str()).unwrap_or("").to_string();
            }
        }
        if let Ok(txt) = fs::read_to_string(sd.join("mtlvk.sock.state")) {
            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                snap.gpu.found = true;
                snap.gpu.direct_buffers = v.get("direct").and_then(|x| x.as_u64()).unwrap_or(0);
                if let Some(idx) = v.get("indices") {
                    snap.gpu.sampler_used = idx.get("sampler_used").and_then(|x| x.as_u64()).unwrap_or(0);
                    snap.gpu.sampler_max = idx.get("sampler_max").and_then(|x| x.as_u64()).unwrap_or(3999);
                    snap.gpu.texture_used = idx.get("texture_used").and_then(|x| x.as_u64()).unwrap_or(0);
                    snap.gpu.texture_max = idx.get("texture_max").and_then(|x| x.as_u64()).unwrap_or(65535);
                }
            }
        }
    }

    // Logs (system.log + mtlvk.log)
    if let Ok(sys_txt) = fs::read_to_string(dev.dir.join("data/Library/Logs/system.log")) {
        let lines: Vec<&str> = sys_txt.lines().filter(|l| !l.trim().is_empty()).collect();
        let start = lines.len().saturating_sub(14);
        for l in &lines[start..] {
            snap.logs.push(format!("[ios] {}", l.trim()));
        }
    }
    if let Some(ref sd) = state_dir {
        if let Ok(gpu_txt) = fs::read_to_string(sd.join("mtlvk.log")) {
            let lines: Vec<&str> = gpu_txt.lines().filter(|l| !l.trim().is_empty()).collect();
            let start = lines.len().saturating_sub(14);
            for l in &lines[start..] {
                snap.logs.push(format!("[mtlvk] {}", l.trim()));
            }
        }
    }

    // Walk live Linux process tree belonging to this device via `ps`
    let ps_out = Command::new("ps")
        .args(["-eo", "pid=,ppid=,rss=,%cpu=,etimes=,stat=,comm=,args="])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default();

    let dev_marker = format!("device-a64-{}", dev.name);
    let prefix_marker = format!("a64prefix-{}", dev.name);

    struct RawProc {
        pid: u64,
        ppid: u64,
        rss_kb: u64,
        cpu: f64,
        etimes: u64,
        stat: String,
        comm: String,
        args: String,
    }
    let mut all = Vec::new();
    for line in ps_out.lines() {
        let mut it = line.split_whitespace();
        let Some(pid) = it.next().and_then(|s| s.parse::<u64>().ok()) else { continue };
        let Some(ppid) = it.next().and_then(|s| s.parse::<u64>().ok()) else { continue };
        let Some(rss_kb) = it.next().and_then(|s| s.parse::<u64>().ok()) else { continue };
        let cpu = it.next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let etimes = it.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let stat = it.next().unwrap_or("").to_string();
        let comm = it.next().unwrap_or("").to_string();
        let args = it.collect::<Vec<_>>().join(" ");
        all.push(RawProc { pid, ppid, rss_kb, cpu, etimes, stat, comm, args });
    }

    let mut seeds = HashSet::new();
    let mut fuse_pid = 0u64;
    let mut darling_pid = 0u64;
    for p in &all {
        if (snap.gpu.pid > 0 && p.pid == snap.gpu.pid) || (snap.gpu.pid == 0 && p.comm == "mtlvk") {
            snap.gpu.pid = p.pid;
            snap.gpu.rss_mb = (p.rss_kb as f64) / 1024.0;
        }
        if p.comm == "fuse-overlayfs" && (p.args.contains(&prefix_marker) || p.args.contains(&dev_marker)) {
            fuse_pid = p.pid;
        }
        if p.comm == "darlingserver" && (p.args.contains(&prefix_marker) || p.args.contains(&dev_marker)) {
            darling_pid = p.pid;
            seeds.insert(p.pid);
        }
        if p.comm == "launchd_sim" && p.args.contains(&dev_marker) {
            seeds.insert(p.pid);
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for p in &all {
            if !seeds.contains(&p.pid) && p.comm != "fuse-overlayfs" && seeds.contains(&p.ppid) {
                seeds.insert(p.pid);
                changed = true;
            }
        }
    }

    if fuse_pid > 0 {
        let (u, m) = read_proc_fd_limits(fuse_pid);
        snap.fuse_used_fds = u;
        snap.fuse_max_fds = m;
    }
    if darling_pid > 0 {
        let (u, m) = read_proc_fd_limits(darling_pid);
        snap.darling_used_fds = u;
        snap.darling_max_fds = m;
    }

    let mut total_kb = 0u64;
    for p in &all {
        let is_fuse = fuse_pid > 0 && p.pid == fuse_pid;
        if !seeds.contains(&p.pid) && !is_fuse {
            continue;
        }
        let name = if is_fuse {
            "fuse-overlayfs".to_string()
        } else {
            extract_proc_name(&p.comm, &p.args)
        };
        if name == "launchd_sim" || name == "SpringBoard" {
            if snap.uptime_sec == 0 || (name == "launchd_sim" && p.etimes > 0) {
                snap.uptime_sec = p.etimes;
            }
            if p.stat.starts_with('T') {
                snap.paused = true;
            }
        }
        total_kb += p.rss_kb;
        snap.total_cpu_pct += p.cpu;
        snap.processes.push(GuestProc {
            pid: p.pid,
            name,
            rss_mb: (p.rss_kb as f64) / 1024.0,
            cpu_pct: p.cpu,
            state: p.stat.clone(),
        });
    }

    snap.processes.sort_by(|a, b| b.rss_mb.total_cmp(&a.rss_mb));
    snap.process_count = snap.processes.len();
    snap.running = snap.process_count > 0 || dev.running;
    snap.total_rss_mb = (total_kb as f64) / 1024.0;
    snap.max_rss_mb = snap.processes.first().map(|p| p.rss_mb).unwrap_or(256.0).max(1.0);
    snap.processes.truncate(22);

    if include_aot {
        if let Ok(out) = Command::new(x86sim_bin())
            .args(["aot", "--device", &dev.name, "status", "--json"])
            .output()
        {
            if let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) {
                snap.aot_total = v.get("total").and_then(|x| x.as_u64()).unwrap_or(0);
                snap.aot_current = v.get("up_to_date").and_then(|x| x.as_u64()).unwrap_or(0);
                snap.aot_code_mb = v.get("image_mb").and_then(|x| x.as_u64()).unwrap_or(0);
                snap.aot_hot_blocks = v.get("hot_blocks").and_then(|x| x.as_u64()).unwrap_or(0);
            }
        }
    }

    snap
}

// ── Real Device Lifecycle & Control Commands ─────────────────────────────

pub fn run_x86sim(args: &[&str]) -> (bool, String) {
    match Command::new(x86sim_bin()).args(args).output() {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
            (o.status.success(), if !s.is_empty() { s } else { e })
        }
        Err(err) => (false, err.to_string()),
    }
}

pub fn run_bloodsim(args: &[&str]) -> (bool, String) {
    match Command::new(bloodsim_bin()).args(args).output() {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
            (o.status.success(), if !s.is_empty() { s } else { e })
        }
        Err(err) => (false, err.to_string()),
    }
}

pub fn read_live_frame_for_device(dev: &AppleDeviceInfo, rot: u32, div: u32) -> Option<LiveFrame> {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::read_live_frame(dev, rot, div);
    }
    read_sfbr_live_frame(&dev.ring_path, rot, div)
}

pub fn create_device(name: &str, model: &str) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::create_device(name, model);
    }
    let (ok, msg) = run_x86sim(&["device", "create", "--model", model, name]);
    if ok {
        let _ = run_x86sim(&["aot", "--device", name, "features", "preset", "minimal"]);
        let _ = run_x86sim(&["aot", "--device", name, "features", "set", "keyboard", "on"]);
    }
    (ok, msg)
}

pub fn delete_device(name: &str) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::delete_device(name);
    }
    run_x86sim(&["device", "delete", "--stop", name])
}

pub fn delete_device_info(dev: &AppleDeviceInfo) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::delete_device(&dev.udid);
    }
    delete_device(&dev.name)
}

pub fn pause_or_resume(name: &str, pause: bool) -> (bool, String) {
    let sub = if pause { "pause" } else { "resume" };
    run_bloodsim(&["apple", sub, name])
}

pub fn lifecycle_device(dev: &AppleDeviceInfo, action: &str) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::lifecycle(&dev.udid, action);
    }
    match action {
        "start" => run_x86sim(&["start", &dev.name]),
        "stop" => run_x86sim(&["stop", &dev.name]),
        "restart" => {
            let _ = run_x86sim(&["stop", &dev.name]);
            run_x86sim(&["start", &dev.name])
        }
        "pause" => pause_or_resume(&dev.name, true),
        "resume" => pause_or_resume(&dev.name, false),
        _ => (false, "Unknown action".into()),
    }
}

pub fn set_appearance_device(dev: &AppleDeviceInfo, dark: bool) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::set_appearance(&dev.udid, dark);
    }
    let mode = if dark { "dark" } else { "light" };
    run_x86sim(&["appearance", "--device", &dev.name, mode])
}

pub fn set_location_device(dev: &AppleDeviceInfo, lat: f64, lon: f64) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::set_location(&dev.udid, lat, lon);
    }
    let lat_s = format!("{lat:.4}");
    let lon_s = format!("{lon:.4}");
    run_x86sim(&["location", "--device", &dev.name, &lat_s, &lon_s])
}

pub fn launch_app_device(dev: &AppleDeviceInfo, bundle: &str) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::launch_app(&dev.udid, bundle);
    }
    run_x86sim(&["launch", "--device", &dev.name, bundle])
}

pub fn save_screenshot_device(dev: &AppleDeviceInfo, out_path: &str) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::save_screenshot(&dev.udid, out_path);
    }
    run_bloodsim(&["apple", "shot", &dev.name, out_path])
}

pub fn send_button_device(dev: &AppleDeviceInfo, btn: &str) -> bool {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::send_button(&dev.udid, btn);
    }
    send_button(&dev.hid_sock, btn)
}

pub fn send_app_switcher_device(dev: &AppleDeviceInfo) -> bool {
    if cfg!(target_os = "macos") {
        let (pw, ph) = dev.pt_dims();
        return crate::macos_sim::send_app_switcher(&dev.udid, pw, ph);
    }
    send_app_switcher(&dev.hid_sock)
}

pub fn send_rotate_device(dev: &AppleDeviceInfo, left: bool) -> bool {
    if cfg!(target_os = "macos") {
        return true;
    }
    send_rotate(&dev.hid_sock, left)
}

pub fn send_shake_device(dev: &AppleDeviceInfo) -> bool {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::send_button(&dev.udid, "shake");
    }
    send_shake(&dev.hid_sock)
}

pub fn send_touch_gesture(
    dev: &AppleDeviceInfo,
    rot: u32,
    phase: &str,
    sx: f64,
    sy: f64,
    nx: f64,
    ny: f64,
) -> bool {
    if cfg!(target_os = "macos") {
        if phase == "up" {
            let map_rot = |x: f64, y: f64| match rot % 360 {
                90 => (1.0 - y, x),
                180 => (1.0 - x, 1.0 - y),
                270 => (y, 1.0 - x),
                _ => (x, y),
            };
            let (tx1, ty1) = map_rot(sx, sy);
            let (tx2, ty2) = map_rot(nx, ny);
            let (pw, ph) = dev.pt_dims();
            return crate::macos_sim::send_tap_or_swipe(&dev.udid, pw, ph, tx1, ty1, tx2, ty2);
        }
        return true;
    }
    send_touch(&dev.hid_sock, rot, phase, nx, ny)
}

pub fn compile_hot_reload_device(dev: &AppleDeviceInfo, swift_src: &str) -> (bool, String) {
    if cfg!(target_os = "macos") {
        return crate::macos_sim::compile_and_launch_swift(&dev.udid, swift_src);
    }
    let tmp = "/tmp/bloodsim_rune_live.swift";
    let _ = fs::write(tmp, swift_src);
    run_bloodsim(&["apple", "run", &dev.name, tmp])
}

pub fn fetch_duo_runtime() -> (bool, String) {
    if cfg!(target_os = "macos") {
        return (true, "On macOS, install additional simulator runtimes via Xcode -> Settings -> Components.".into());
    }
    run_x86sim(&["runtime", "fetch", "24B91016s"])
}

/// Formats runtime identifiers into concise UI labels (e.g. "ios-27.2-24B8117-arm64" -> "iOS 27.2",
/// "iOS 26.2" -> "iOS 26.2").
pub fn short_runtime_label(rt: &str) -> String {
    let trimmed = rt.trim();
    if trimmed.is_empty() {
        return if cfg!(target_os = "macos") {
            "CoreSimulator".to_string()
        } else {
            "iOS 27.2".to_string()
        };
    }
    if let Some(rest) = trimmed.strip_prefix("ios-") {
        let ver = rest.split('-').next().unwrap_or("27.2");
        return format!("iOS {ver}");
    }
    if trimmed.contains("SimRuntime.") {
        return crate::macos_sim::format_runtime_id(trimmed);
    }
    trimmed.to_string()
}
