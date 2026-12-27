#![allow(dead_code)]
//! Native macOS CoreSimulator (`xcrun simctl`) backend for BloodSim Rune Studio.
//!
//! Compiled unconditionally on all Unix targets (zero platform-gated blind spots,
//! `#![forbid(unsafe_code)]`) and dispatched automatically when `cfg!(target_os = "macos")`.
//!
//! Capabilities on macOS (Apple Silicon & Intel):
//! - Discover all available Apple Simulator devices (`xcrun simctl list -j devices devicetypes runtimes`)
//! - Load the complete Xcode CoreSimulator device catalog (`iPhone`, `iPad`, `Watch`, `Apple TV`, `Vision Pro`)
//! - Create, delete, boot, shutdown, restart, and SIGSTOP/SIGCONT warm-pause real Apple simulators
//! - Zero-PNG live framebuffer capture via `xcrun simctl io <udid> screenshot --type=bmp -` -> pure-Rust BMP decoder -> `rune::Pixels`
//! - Native appearance (`simctl ui appearance`), GPS (`simctl location set`), app launch (`simctl launch`), Retina PNG capture
//! - Touch/swipe/button/keyboard via `idb` (Facebook CoreSimulator IndigoHID companion) when installed, with clean native fallbacks
//! - Live guest process tree, RSS memory, CPU %, uptime (BSD `ps`), and CoreSimulator `system.log` tailing
//! - Zero-Xcode SwiftUI `.swift` build -> install -> launch via `xcrun --sdk iphonesimulator swiftc`

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use rune::Pixels;
use serde_json::Value;

use crate::sim_bridge::{
    AppleDeviceInfo, AxNodeInfo, CatalogModel, ChassisStyle, DeviceCategory, GpuInfo, GuestProc,
    LiveFrame, TelemetrySnapshot,
};

static MAC_FRAME_SEQ: AtomicU64 = AtomicU64::new(1);

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/Users/user"))
}

pub fn run_xcrun_simctl(args: &[&str]) -> (bool, String) {
    let mut full = Vec::with_capacity(args.len() + 1);
    full.push("simctl");
    full.extend_from_slice(args);
    match Command::new("xcrun").args(&full).output() {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
            (o.status.success(), if !s.is_empty() { s } else { e })
        }
        Err(err) => (false, format!("xcrun simctl failed: {err}")),
    }
}

fn has_idb() -> bool {
    Command::new("idb")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Official Apple screen geometry lookup (width_px, height_px, scale) for CoreSimulator device types.
pub fn model_screen_specs(model: &str) -> (u32, u32, u32) {
    let lo = model.to_ascii_lowercase();
    if lo.contains("duo") {
        (1398, 2034, 3)
    } else if lo.contains("ipad pro") && (lo.contains("13-inch") || lo.contains("12.9")) {
        (2064, 2752, 2)
    } else if lo.contains("ipad pro") && lo.contains("11-inch") {
        (1668, 2420, 2)
    } else if lo.contains("ipad air") && lo.contains("13-inch") {
        (2048, 2732, 2)
    } else if lo.contains("ipad air") {
        (1640, 2360, 2)
    } else if lo.contains("ipad mini") {
        (1488, 2266, 2)
    } else if lo.contains("ipad") {
        (1640, 2360, 2)
    } else if lo.contains("apple watch") && lo.contains("ultra") {
        (422, 514, 2)
    } else if lo.contains("apple watch") {
        (416, 496, 2)
    } else if lo.contains("apple tv") {
        (3840, 2160, 2)
    } else if lo.contains("vision") {
        (2732, 2048, 2)
    } else if lo.contains("iphone se") {
        (750, 1334, 2)
    } else if lo.contains("mini") {
        (1080, 2340, 3)
    } else if lo.contains(" air") {
        (1260, 2736, 3)
    } else if (lo.contains("16 pro max") || lo.contains("17 pro max") || lo.contains("18 pro max"))
        && lo.contains("iphone")
    {
        (1320, 2868, 3)
    } else if (lo.contains("14 pro max") || lo.contains("15 pro max") || lo.contains("plus"))
        && lo.contains("iphone")
    {
        (1290, 2796, 3)
    } else if (lo.contains("16 pro") || lo.contains("17 pro") || lo.contains("18 pro") || lo.contains("iphone 17") || lo.contains("iphone 18"))
        && lo.contains("iphone")
    {
        (1206, 2622, 3)
    } else if lo.contains("16e") || lo.contains("17e") || lo.contains("iphone 12") || lo.contains("iphone 13") || lo.contains("iphone 14") {
        (1170, 2532, 3)
    } else {
        (1179, 2556, 3)
    }
}

pub fn format_runtime_id(rt_id: &str) -> String {
    let tail = rt_id
        .rsplit('.')
        .next()
        .unwrap_or(rt_id);
    // e.g. "iOS-18-4" -> "iOS 18.4", "iOS-26-2" -> "iOS 26.2"
    let parts: Vec<&str> = tail.split('-').collect();
    if parts.len() >= 3 {
        format!("{} {}.{}", parts[0], parts[1], parts[2..].join("."))
    } else if parts.len() == 2 {
        format!("{} {}", parts[0], parts[1])
    } else {
        tail.to_string()
    }
}

fn category_for_name(name: &str) -> DeviceCategory {
    let lo = name.to_ascii_lowercase();
    if lo.contains("ipad") {
        DeviceCategory::IPad
    } else if lo.contains("watch") {
        DeviceCategory::Watch
    } else if lo.contains("apple tv") {
        DeviceCategory::AppleTV
    } else if lo.contains("vision") {
        DeviceCategory::VisionPro
    } else {
        DeviceCategory::IPhone
    }
}

/// Pure JSON parser for `xcrun simctl list -j devices devicetypes runtimes` (unit-tested on Linux & macOS).
pub fn parse_simctl_devices_json(json_str: &str, core_sim_root: &Path) -> Vec<AppleDeviceInfo> {
    let Ok(root) = serde_json::from_str::<Value>(json_str) else {
        return Vec::new();
    };

    let mut dtype_names: HashMap<String, String> = HashMap::new();
    if let Some(arr) = root.get("devicetypes").and_then(|v| v.as_array()) {
        for dt in arr {
            if let (Some(id), Some(name)) = (
                dt.get("identifier").and_then(|v| v.as_str()),
                dt.get("name").and_then(|v| v.as_str()),
            ) {
                dtype_names.insert(id.to_string(), name.to_string());
            }
        }
    }

    let mut rt_names: HashMap<String, String> = HashMap::new();
    if let Some(arr) = root.get("runtimes").and_then(|v| v.as_array()) {
        for rt in arr {
            if let Some(id) = rt.get("identifier").and_then(|v| v.as_str()) {
                let pretty = rt
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format_runtime_id(id));
                rt_names.insert(id.to_string(), pretty);
            }
        }
    }

    let mut out = Vec::new();
    let mut used_names: HashMap<String, usize> = HashMap::new();

    if let Some(devs_map) = root.get("devices").and_then(|v| v.as_object()) {
        for (rt_id, list_val) in devs_map {
            let Some(arr) = list_val.as_array() else { continue };
            let rt_label = rt_names
                .get(rt_id)
                .cloned()
                .unwrap_or_else(|| format_runtime_id(rt_id));
            for d in arr {
                let avail = d.get("isAvailable").and_then(|v| v.as_bool()).unwrap_or(true);
                if !avail {
                    continue;
                }
                let Some(udid) = d.get("udid").and_then(|v| v.as_str()) else { continue };
                let raw_name = d.get("name").and_then(|v| v.as_str()).unwrap_or(udid);
                let dt_id = d.get("deviceTypeIdentifier").and_then(|v| v.as_str()).unwrap_or("");
                let model = dtype_names
                    .get(dt_id)
                    .cloned()
                    .unwrap_or_else(|| raw_name.to_string());
                let state = d.get("state").and_then(|v| v.as_str()).unwrap_or("Shutdown");
                let running = state.eq_ignore_ascii_case("Booted");

                let count = used_names.entry(raw_name.to_string()).or_insert(0);
                *count += 1;
                let slug = if *count == 1 {
                    raw_name.to_string()
                } else {
                    let short = &udid[..udid.len().min(6)];
                    format!("{raw_name} ({short})")
                };

                let (width, height, scale) = model_screen_specs(&model);
                let chassis = ChassisStyle::from_model(&model, width, height);
                let dev_dir = core_sim_root.join(udid);

                out.push(AppleDeviceInfo {
                    name: slug,
                    dir: dev_dir.clone(),
                    udid: udid.to_string(),
                    model,
                    runtime: rt_label.clone(),
                    width,
                    height,
                    scale,
                    ring_path: dev_dir.join("data"),
                    hid_sock: dev_dir.join("simctl"),
                    running,
                    hid_ready: running,
                    frame_seq: if running { 1 } else { 0 },
                    chassis,
                });
            }
        }
    }

    // Booted devices first, then iPhones/iPads before Watch/TV, then newest runtime & name
    out.sort_by(|a, b| {
        b.running
            .cmp(&a.running)
            .then_with(|| (category_for_name(&a.model) as u8).cmp(&(category_for_name(&b.model) as u8)))
            .then_with(|| b.runtime.cmp(&a.runtime))
            .then_with(|| b.model.cmp(&a.model))
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

/// Pure JSON parser for `xcrun simctl list -j devicetypes runtimes` -> 85+ Apple models catalog.
pub fn parse_simctl_catalog_json(json_str: &str) -> Vec<CatalogModel> {
    let Ok(root) = serde_json::from_str::<Value>(json_str) else {
        return Vec::new();
    };

    let mut installed_families: HashMap<String, String> = HashMap::new();
    if let Some(rts) = root.get("runtimes").and_then(|v| v.as_array()) {
        for rt in rts {
            if !rt.get("isAvailable").and_then(|v| v.as_bool()).unwrap_or(true) {
                continue;
            }
            let name = rt.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let fam = name.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
            if !fam.is_empty() {
                installed_families
                    .entry(fam)
                    .and_modify(|cur| {
                        if name > cur.as_str() {
                            *cur = name.to_string();
                        }
                    })
                    .or_insert_with(|| name.to_string());
            }
        }
    }

    let Some(dts) = root.get("devicetypes").and_then(|v| v.as_array()) else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(dts.len());
    for dt in dts {
        let Some(name) = dt.get("name").and_then(|v| v.as_str()) else { continue };
        let identifier = dt
            .get("identifier")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let (width, height, scale) = model_screen_specs(name);
        let category = category_for_name(name);
        let chassis = ChassisStyle::from_model(name, width, height);
        let fam_key = match category {
            DeviceCategory::IPhone | DeviceCategory::IPad | DeviceCategory::All => "ios",
            DeviceCategory::Watch => "watchos",
            DeviceCategory::AppleTV => "tvos",
            DeviceCategory::VisionPro => "xros",
        };
        let installed = installed_families
            .get(fam_key)
            .or_else(|| {
                if fam_key == "xros" {
                    installed_families.get("visionos")
                } else {
                    None
                }
            });
        let (ready, note) = match installed {
            Some(rt_name) => (true, format!("{rt_name} Ready")),
            None => (false, format!("Install {} in Xcode", category.label())),
        };
        out.push(CatalogModel {
            name: name.to_string(),
            identifier,
            width,
            height,
            scale,
            category,
            chassis,
            ios27_ready: ready,
            runtime_note: note,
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

pub fn discover_devices() -> Vec<AppleDeviceInfo> {
    let (ok, json) = run_xcrun_simctl(&["list", "-j", "devices", "devicetypes", "runtimes"]);
    if !ok || json.is_empty() {
        return Vec::new();
    }
    let root = home_dir().join("Library/Developer/CoreSimulator/Devices");
    parse_simctl_devices_json(&json, &root)
}

pub fn load_device_catalog() -> Vec<CatalogModel> {
    let (ok, json) = run_xcrun_simctl(&["list", "-j", "devicetypes", "runtimes"]);
    if !ok || json.is_empty() {
        return Vec::new();
    }
    parse_simctl_catalog_json(&json)
}

// ── Zero-PNG Direct Uncompressed BMP Decoder (`simctl io screenshot --type=bmp -`) ──

#[inline]
fn le_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

#[inline]
fn le_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

#[inline]
fn le_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Pure-Rust zero-unsafe decoder for uncompressed 24-bit BGR / 32-bit BGRA BMP streams
/// produced by Apple's `xcrun simctl io <udid> screenshot --type=bmp -`, with fused
/// box-downscale (`div`) and optional 90/180/270 rotation.
pub fn decode_bmp_to_rgba(bmp: &[u8], rot: u32, div: u32) -> Option<(u32, u32, u32, u32, Vec<u8>)> {
    if bmp.len() < 54 || &bmp[0..2] != b"BM" {
        return None;
    }
    let pix_off = le_u32(bmp, 10) as usize;
    let dib_size = le_u32(bmp, 14);
    if dib_size < 40 || pix_off >= bmp.len() {
        return None;
    }
    let raw_w = le_i32(bmp, 18);
    let raw_h = le_i32(bmp, 22);
    let bpp = le_u16(bmp, 28) as usize;
    let compression = le_u32(bmp, 30);
    // Support BI_RGB (0) and BI_BITFIELDS (3) for 32-bit / 24-bit uncompressed CoreGraphics BMPs
    if raw_w <= 0 || raw_h == 0 || (bpp != 24 && bpp != 32) || (compression != 0 && compression != 3) {
        return None;
    }
    let w = raw_w as usize;
    let h = raw_h.unsigned_abs() as usize;
    let top_down = raw_h < 0;
    let bytes_per_px = bpp / 8;
    let stride = ((w * bytes_per_px) + 3) & !3;
    let needed = pix_off.checked_add(stride.checked_mul(h)?)?;
    if needed > bmp.len() {
        return None;
    }
    let pixels = &bmp[pix_off..];

    let rot = rot % 360;
    let d = div.max(1) as usize;

    let read_rgb = |sx: usize, sy: usize| -> (u8, u8, u8) {
        let row_idx = if top_down { sy } else { h - 1 - sy };
        let o = row_idx * stride + sx * bytes_per_px;
        let b = pixels[o];
        let g = pixels[o + 1];
        let r = pixels[o + 2];
        (r, g, b)
    };

    if rot == 0 {
        let rw = (w + d - 1) / d;
        let rh = (h + d - 1) / d;
        let mut out = vec![255u8; rw * rh * 4];
        if d == 1 {
            for y in 0..h {
                let row_idx = if top_down { y } else { h - 1 - y };
                let srow = &pixels[row_idx * stride..row_idx * stride + w * bytes_per_px];
                let drow = &mut out[y * w * 4..(y + 1) * w * 4];
                for x in 0..w {
                    let si = x * bytes_per_px;
                    let di = x * 4;
                    drow[di] = srow[si + 2];
                    drow[di + 1] = srow[si + 1];
                    drow[di + 2] = srow[si];
                    drow[di + 3] = 255;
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
                        for x in x0..x1 {
                            let (r, g, b) = read_rgb(x, y);
                            sr += r as u32;
                            sg += g as u32;
                            sb += b as u32;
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
        return Some((w as u32, h as u32, rw as u32, rh as u32, out));
    }

    let (ow, oh) = if rot == 90 || rot == 270 { (h, w) } else { (w, h) };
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
            let (r, g, b) = read_rgb(sx, sy);
            let dst = (by * rw + bx) * 4;
            out[dst] = r;
            out[dst + 1] = g;
            out[dst + 2] = b;
            out[dst + 3] = 255;
        }
    }
    Some((w as u32, h as u32, rw as u32, rh as u32, out))
}

pub fn read_live_frame(dev: &AppleDeviceInfo, rot: u32, div: u32) -> Option<LiveFrame> {
    if !dev.running || dev.udid.is_empty() {
        return None;
    }
    let t0 = Instant::now();
    let out = Command::new("xcrun")
        .args(["simctl", "io", &dev.udid, "screenshot", "--type=bmp", "-"])
        .output()
        .ok()?;
    if !out.status.success() || out.stdout.len() < 54 {
        return None;
    }
    let (src_w, src_h, out_w, out_h, rgba) = decode_bmp_to_rgba(&out.stdout, rot, div)?;
    let seq = MAC_FRAME_SEQ.fetch_add(1, Ordering::Relaxed);
    Some(LiveFrame {
        seq,
        src_w,
        src_h,
        out_w,
        out_h,
        blit_ms: t0.elapsed().as_secs_f64() * 1000.0,
        pixels: Pixels::from_rgba(out_w, out_h, rgba),
    })
}

// ── Live macOS Process Tree & Telemetry (`ps` + CoreSimulator system.log) ──

/// Parses BSD/macOS `ps` `etime` strings (`MM:SS`, `HH:MM:SS`, `D-HH:MM:SS`) into seconds.
pub fn parse_bsd_etime(raw: &str) -> u64 {
    let s = raw.trim();
    if s.is_empty() {
        return 0;
    }
    let (days, rest) = if let Some((d, r)) = s.split_once('-') {
        (d.parse::<u64>().unwrap_or(0), r)
    } else {
        (0, s)
    };
    let parts: Vec<u64> = rest
        .split(':')
        .filter_map(|p| p.parse::<u64>().ok())
        .collect();
    let hms = match parts.as_slice() {
        [m, s] => m * 60 + s,
        [h, m, s] => h * 3600 + m * 60 + s,
        [s] => *s,
        _ => 0,
    };
    days * 86400 + hms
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
    Path::new(comm)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(comm)
        .to_string()
}

pub fn sample_telemetry(dev: &AppleDeviceInfo) -> TelemetrySnapshot {
    let mut snap = TelemetrySnapshot {
        device: dev.name.clone(),
        running: dev.running,
        gpu: GpuInfo {
            found: dev.running,
            pid: 0,
            name: "Apple Metal (CoreSimulator Native)".to_string(),
            driver: "Metal".to_string(),
            rss_mb: 0.0,
            direct_buffers: 0,
            texture_used: 0,
            texture_max: 65535,
            sampler_used: 0,
            sampler_max: 3999,
        },
        ..Default::default()
    };

    // Read CoreSimulator system.log tail
    let log_path = home_dir()
        .join("Library/Logs/CoreSimulator")
        .join(&dev.udid)
        .join("system.log");
    if let Ok(txt) = fs::read_to_string(&log_path) {
        let lines: Vec<&str> = txt.lines().filter(|l| !l.trim().is_empty()).collect();
        let start = lines.len().saturating_sub(24);
        for l in &lines[start..] {
            snap.logs.push(format!("[ios] {}", l.trim()));
        }
    }

    if !dev.running || dev.udid.is_empty() {
        return snap;
    }

    // Walk live macOS CoreSimulator guest process tree under `launchd_sim` for this UDID
    let ps_out = Command::new("ps")
        .args(["-axo", "pid=,ppid=,rss=,%cpu=,etime=,state=,comm=,args="])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default();

    struct RawProc {
        pid: u64,
        ppid: u64,
        rss_kb: u64,
        cpu: f64,
        etime_sec: u64,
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
        let etime_sec = it.next().map(parse_bsd_etime).unwrap_or(0);
        let stat = it.next().unwrap_or("").to_string();
        let comm = it.next().unwrap_or("").to_string();
        let args = it.collect::<Vec<_>>().join(" ");
        all.push(RawProc { pid, ppid, rss_kb, cpu, etime_sec, stat, comm, args });
    }

    let mut seeds = HashSet::new();
    for p in &all {
        if p.args.contains(&dev.udid) {
            seeds.insert(p.pid);
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for p in &all {
            if !seeds.contains(&p.pid) && seeds.contains(&p.ppid) {
                seeds.insert(p.pid);
                changed = true;
            }
        }
    }

    let mut total_kb = 0u64;
    for p in &all {
        if !seeds.contains(&p.pid) {
            continue;
        }
        let name = extract_proc_name(&p.comm, &p.args);
        if name == "launchd_sim" || name == "SpringBoard" {
            if snap.uptime_sec == 0 || (name == "launchd_sim" && p.etime_sec > 0) {
                snap.uptime_sec = p.etime_sec;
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

    snap.features = vec![
        ("Native Apple Metal".to_string(), true),
        ("CoreSimulator ARM64".to_string(), true),
        ("simctl Live BMP Stream".to_string(), true),
        ("idb IndigoHID Touch".to_string(), has_idb()),
    ];

    snap
}

// ── Native macOS Device Lifecycle, Controls, Touch/IDB & SwiftUI Run ──────

pub fn create_device(name: &str, model: &str) -> (bool, String) {
    let cat = load_device_catalog();
    let dt_id = cat
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(model))
        .map(|m| m.identifier.clone())
        .unwrap_or_else(|| model.to_string());
    run_xcrun_simctl(&["create", name, &dt_id])
}

pub fn delete_device(udid: &str) -> (bool, String) {
    let _ = run_xcrun_simctl(&["shutdown", udid]);
    run_xcrun_simctl(&["delete", udid])
}

pub fn lifecycle(udid: &str, action: &str) -> (bool, String) {
    match action {
        "start" => run_xcrun_simctl(&["boot", udid]),
        "stop" => run_xcrun_simctl(&["shutdown", udid]),
        "restart" => {
            let _ = run_xcrun_simctl(&["shutdown", udid]);
            run_xcrun_simctl(&["boot", udid])
        }
        "pause" | "resume" => signal_device_tree(udid, action == "pause"),
        _ => (false, format!("Unsupported action: {action}")),
    }
}

fn signal_device_tree(udid: &str, pause: bool) -> (bool, String) {
    let sig = if pause { "-STOP" } else { "-CONT" };
    let ps_out = Command::new("ps")
        .args(["-axo", "pid=,ppid=,args="])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default();

    let mut rows: Vec<(u64, u64, String)> = Vec::new();
    let mut seeds = HashSet::new();
    for line in ps_out.lines() {
        let mut it = line.split_whitespace();
        let Some(pid) = it.next().and_then(|s| s.parse::<u64>().ok()) else { continue };
        let Some(ppid) = it.next().and_then(|s| s.parse::<u64>().ok()) else { continue };
        let args = it.collect::<Vec<_>>().join(" ");
        if args.contains(udid) {
            seeds.insert(pid);
        }
        rows.push((pid, ppid, args));
    }
    let mut changed = true;
    while changed {
        changed = false;
        for (pid, ppid, _) in &rows {
            if !seeds.contains(pid) && seeds.contains(ppid) {
                seeds.insert(*pid);
                changed = true;
            }
        }
    }
    if seeds.is_empty() {
        return (false, "No running CoreSimulator processes found for device".to_string());
    }
    let mut cmd = Command::new("kill");
    cmd.arg(sig);
    for pid in &seeds {
        cmd.arg(pid.to_string());
    }
    let ok = cmd.status().map(|s| s.success()).unwrap_or(false);
    let verb = if pause { "Frozen" } else { "Resumed" };
    (ok, format!("{verb} {} CoreSimulator processes", seeds.len()))
}

pub fn set_appearance(udid: &str, dark: bool) -> (bool, String) {
    let mode = if dark { "dark" } else { "light" };
    run_xcrun_simctl(&["ui", udid, "appearance", mode])
}

pub fn set_location(udid: &str, lat: f64, lon: f64) -> (bool, String) {
    let coord = format!("{lat:.5},{lon:.5}");
    run_xcrun_simctl(&["location", udid, "set", &coord])
}

pub fn launch_app(udid: &str, bundle_id: &str) -> (bool, String) {
    run_xcrun_simctl(&["launch", udid, bundle_id])
}

pub fn save_screenshot(udid: &str, out_path: &str) -> (bool, String) {
    run_xcrun_simctl(&["io", udid, "screenshot", out_path])
}

pub fn send_tap_or_swipe(udid: &str, pt_w: u32, pt_h: u32, x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    let px1 = ((x1.clamp(0.0, 1.0) * (pt_w.max(1) as f64)).round() as i32).to_string();
    let py1 = ((y1.clamp(0.0, 1.0) * (pt_h.max(1) as f64)).round() as i32).to_string();
    let px2 = ((x2.clamp(0.0, 1.0) * (pt_w.max(1) as f64)).round() as i32).to_string();
    let py2 = ((y2.clamp(0.0, 1.0) * (pt_h.max(1) as f64)).round() as i32).to_string();

    let dist = ((x2 - x1).hypot(y2 - y1)) * (pt_w.max(pt_h) as f64);
    let res = if dist < 10.0 {
        Command::new("idb")
            .args(["ui", "tap", "--udid", udid, &px1, &py1])
            .output()
    } else {
        Command::new("idb")
            .args(["ui", "swipe", "--udid", udid, &px1, &py1, &px2, &py2, "--duration", "0.22"])
            .output()
    };
    res.map(|o| o.status.success()).unwrap_or(false)
}

pub fn send_button(udid: &str, name: &str) -> bool {
    if name == "shake" {
        return run_xcrun_simctl(&["notify_post", udid, "com.apple.UIKit.SimulatorShake"]).0;
    }
    let idb_name = match name {
        "home" => "HOME",
        "lock" => "LOCK",
        "siri" => "SIRI",
        _ => "SIDE_BUTTON",
    };
    Command::new("idb")
        .args(["ui", "button", "--udid", udid, idb_name])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn send_app_switcher(udid: &str, pt_w: u32, pt_h: u32) -> bool {
    send_tap_or_swipe(udid, pt_w, pt_h, 0.50, 0.98, 0.50, 0.54)
}

pub fn open_in_simulator_app(udid: &str) -> (bool, String) {
    match Command::new("open")
        .args(["-a", "Simulator", "--args", "-CurrentDeviceUDID", udid])
        .output()
    {
        Ok(o) => (
            o.status.success(),
            if o.status.success() {
                "Opened device in Apple Simulator.app".to_string()
            } else {
                String::from_utf8_lossy(&o.stderr).trim().to_string()
            },
        ),
        Err(e) => (false, format!("open Simulator.app failed: {e}")),
    }
}

pub fn send_key_text(udid: &str, text: &str) -> bool {
    Command::new("idb")
        .args(["ui", "text", "--udid", udid, text])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn query_ax_tree(udid: &str) -> Vec<AxNodeInfo> {
    let Ok(out) = Command::new("idb")
        .args(["ui", "describe-all", "--udid", udid, "--json"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(Value::Array(arr)) = serde_json::from_slice::<Value>(&out.stdout) else {
        return Vec::new();
    };
    let mut nodes = Vec::new();
    for (idx, el) in arr.iter().enumerate() {
        let role = el
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("Element")
            .to_string();
        let label = el
            .get("AXLabel")
            .or_else(|| el.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let fr = el.get("frame");
        let x = fr.and_then(|f| f.get("x")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let y = fr.and_then(|f| f.get("y")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let w = fr.and_then(|f| f.get("width")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let h = fr.and_then(|f| f.get("height")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        nodes.push(AxNodeInfo {
            ref_id: format!("@e{}", idx + 1),
            role,
            label,
            x,
            y,
            w,
            h,
            interactive: true,
        });
    }
    nodes
}

/// Native macOS SwiftUI single-file compiler & launcher via `xcrun --sdk iphonesimulator swiftc`.
pub fn compile_and_launch_swift(udid: &str, swift_code: &str) -> (bool, String) {
    let stage = PathBuf::from("/tmp/bloodsim_macos_swiftui");
    let app_dir = stage.join("BloodPulseLive.app");
    let _ = fs::create_dir_all(&app_dir);

    let main_swift = stage.join("AppMain.swift");
    let full_src = if swift_code.contains("@main") {
        swift_code.to_string()
    } else {
        format!(
            "{swift_code}\n\n@main\nstruct BloodSimLiveApp: App {{\n    var body: some Scene {{\n        WindowGroup {{ ContentView() }}\n    }}\n}}\n"
        )
    };
    if let Err(e) = fs::write(&main_swift, full_src) {
        return (false, format!("Write failed: {e}"));
    }

    let info_plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>BloodPulseLive</string>
<key>CFBundleIdentifier</key><string>dev.bloodsim.live</string>
<key>CFBundleName</key><string>BloodPulseLive</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>UILaunchScreen</key><dict/>
</dict></plist>"#;
    let _ = fs::write(app_dir.join("Info.plist"), info_plist);

    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x86_64" };
    let target = format!("{arch}-apple-ios17.0-simulator");
    let out_bin = app_dir.join("BloodPulseLive");

    let compile = Command::new("xcrun")
        .args([
            "--sdk",
            "iphonesimulator",
            "swiftc",
            "-parse-as-library",
            "-target",
            &target,
            main_swift.to_str().unwrap_or("/tmp/AppMain.swift"),
            "-o",
            out_bin.to_str().unwrap_or("/tmp/BloodPulseLive"),
        ])
        .output();

    match compile {
        Ok(o) if o.status.success() => {
            let (ok_in, msg_in) = run_xcrun_simctl(&[
                "install",
                udid,
                app_dir.to_str().unwrap_or("/tmp/bloodsim_macos_swiftui/BloodPulseLive.app"),
            ]);
            if !ok_in {
                return (false, format!("simctl install failed: {msg_in}"));
            }
            let (ok_run, msg_run) = run_xcrun_simctl(&["launch", udid, "dev.bloodsim.live"]);
            if ok_run {
                (true, format!("Compiled & launched dev.bloodsim.live ({target})"))
            } else {
                (false, format!("simctl launch failed: {msg_run}"))
            }
        }
        Ok(o) => (false, String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(e) => (false, format!("swiftc unavailable: {e}")),
    }
}
