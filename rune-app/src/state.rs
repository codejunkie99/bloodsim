#![allow(dead_code)]
//! Reactive application state & live background SFBR/telemetry engine for BloodSim Rune Studio.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rune::{TextEdit, Waker};

use crate::sim_bridge::{
    self, AppleDeviceInfo, AxNodeInfo, CatalogModel, DeviceCategory, LiveFrame, TelemetrySnapshot,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActivePage {
    Devices,
    FleetGrid,
    Develop,
    Versions,
    PreTranslate,
    Setup,
    Settings,
}

#[derive(Clone, Debug)]
pub struct ToastItem {
    pub id: u64,
    pub title: String,
    pub detail: Option<String>,
}

pub enum BgUpdate {
    Frame {
        device: String,
        frame: LiveFrame,
    },
    Telemetry {
        device: String,
        snap: TelemetrySnapshot,
    },
    Devices(Vec<AppleDeviceInfo>),
    Ax {
        device: String,
        nodes: Vec<AxNodeInfo>,
    },
    Toast {
        title: String,
        detail: Option<String>,
    },
    ReloadStatus(String),
}

#[derive(Clone, Debug)]
struct PollerTarget {
    selected: String,
    rot: u32,
    div: u32,
    paused: bool,
}

const DEFAULT_SWIFT_CODE: &str = r#"import SwiftUI

struct ContentView: View {
    @State private var pulse = 74
    var body: some View {
        VStack(spacing: 16) {
            Text("BloodPulse Live")
                .font(.largeTitle.bold())
            Text("\(pulse) BPM · ARM64 Hot-Reload")
                .font(.title3)
                .foregroundColor(.green)
            Button("Boost Pulse") { pulse += 4 }
                .buttonStyle(.borderedProminent)
        }
        .padding(24)
    }
}
"#;

pub struct AppState {
    pub headless: bool,
    pub active_page: ActivePage,

    // Real Apple iOS 27.2 fleet & 85-model catalog
    pub devices: Vec<AppleDeviceInfo>,
    pub selected_device: String,
    pub frames: HashMap<String, LiveFrame>,
    pub telemetry: TelemetrySnapshot,
    pub fleet_running_mb: f64,
    pub ax_nodes: Vec<AxNodeInfo>,
    pub catalog: Vec<CatalogModel>,

    // Stage controls
    pub rot: u32,
    pub stream_div: u32,
    pub duo_unfolded: bool,
    pub duo_runtime_installed: bool,
    pub ax_overlay_on: bool,
    pub kb_capture_on: bool,
    pub dark_appearance: bool,
    pub last_drag_move: Option<Instant>,
    pub idb_hint_shown: bool,

    // Right Inspector accordions (Performance open by default matching x86Sim 1:1)
    pub logs_open: bool,
    pub net_open: bool,
    pub ax_open: bool,
    pub webinsp_open: bool,
    pub perf_open: bool,
    pub features_open: bool,
    pub gpu_open: bool,
    pub sim_open: bool,
    pub limits_open: bool,
    pub adv_open: bool,
    pub pair_open: bool,

    // Add Phone / Device 85-model modal
    pub add_modal_open: bool,
    pub catalog_cat: DeviceCategory,
    pub catalog_search: TextEdit,
    pub selected_catalog_model: String,
    pub new_device_name: TextEdit,
    pub creating_device: bool,

    // Top bar popover menu & toasts
    pub more_menu_open: bool,
    pub toasts: Vec<ToastItem>,
    pub next_toast_id: u64,

    // Develop page SwiftUI hot-reload editor
    pub reload_code: TextEdit,
    pub reload_status: String,

    // Settings
    pub auto_stream: bool,
    pub show_chassis_badges: bool,

    // Background live streaming / telemetry bridge
    inbox: Arc<Mutex<Vec<BgUpdate>>>,
    waker_slot: Arc<Mutex<Option<Waker>>>,
    poller_target: Arc<Mutex<PollerTarget>>,
    poller_started: bool,
}

impl AppState {
    pub fn new(headless: bool) -> Self {
        let devices = sim_bridge::discover_devices();
        let catalog = sim_bridge::load_device_catalog();
        let selected_device = devices
            .iter()
            .find(|d| d.running)
            .or_else(|| devices.first())
            .map(|d| d.name.clone())
            .unwrap_or_else(|| "bloodapple".to_string());

        let mut frames = HashMap::new();
        for dev in &devices {
            if dev.running {
                if let Some(frame) = sim_bridge::read_live_frame_for_device(dev, 0, 2) {
                    frames.insert(dev.name.clone(), frame);
                }
            }
        }

        let telemetry = devices
            .iter()
            .find(|d| d.name == selected_device)
            .map(|d| sim_bridge::sample_telemetry(d, false))
            .unwrap_or_default();
        let fleet_running_mb = if telemetry.running {
            telemetry.total_rss_mb + telemetry.gpu.rss_mb
        } else {
            0.0
        };

        let default_model = catalog
            .iter()
            .find(|m| m.name == "iPhone 18 Pro")
            .or_else(|| catalog.iter().find(|m| m.ios27_ready))
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "iPhone 17 Pro".to_string());
        let suggested_slug = suggest_device_slug(&default_model, &devices);

        let target = PollerTarget {
            selected: selected_device.clone(),
            rot: 0,
            div: 2,
            paused: false,
        };

        let reload_status = if sim_bridge::is_macos_backend() {
            "Ready · Native Apple iphonesimulator swiftc + simctl install".to_string()
        } else {
            "Ready · Zero-Xcode ARM64 SwiftUI SDK (52 types)".to_string()
        };

        Self {
            headless,
            active_page: ActivePage::Devices,
            devices,
            selected_device,
            frames,
            telemetry,
            fleet_running_mb,
            ax_nodes: Vec::new(),
            catalog,
            rot: 0,
            stream_div: 2,
            duo_unfolded: false,
            duo_runtime_installed: sim_bridge::has_duo_runtime(),
            ax_overlay_on: false,
            kb_capture_on: false,
            dark_appearance: true,
            last_drag_move: None,
            idb_hint_shown: false,
            logs_open: false,
            net_open: false,
            ax_open: false,
            webinsp_open: false,
            perf_open: true,
            features_open: false,
            gpu_open: false,
            sim_open: false,
            limits_open: false,
            adv_open: false,
            pair_open: false,
            add_modal_open: false,
            catalog_cat: DeviceCategory::All,
            catalog_search: TextEdit::default(),
            selected_catalog_model: default_model,
            new_device_name: TextEdit::new(suggested_slug),
            creating_device: false,
            more_menu_open: false,
            toasts: Vec::new(),
            next_toast_id: 1,
            reload_code: TextEdit::new(DEFAULT_SWIFT_CODE),
            reload_status,
            auto_stream: true,
            show_chassis_badges: true,
            inbox: Arc::new(Mutex::new(Vec::new())),
            waker_slot: Arc::new(Mutex::new(None)),
            poller_target: Arc::new(Mutex::new(target)),
            poller_started: false,
        }
    }

    pub fn attach_waker(&mut self, waker: Waker) {
        if let Ok(mut slot) = self.waker_slot.lock() {
            *slot = Some(waker);
        }
        if !self.headless && !self.poller_started {
            self.poller_started = true;
            self.spawn_live_poller();
        }
    }

    fn sync_poller_target(&self) {
        if let Ok(mut t) = self.poller_target.lock() {
            t.selected = self.selected_device.clone();
            t.rot = self.rot;
            t.div = self.stream_div;
            t.paused = !self.auto_stream;
        }
    }

    fn wake_ui(slot: &Arc<Mutex<Option<Waker>>>) {
        if let Ok(guard) = slot.lock() {
            if let Some(w) = guard.as_ref() {
                w();
            }
        }
    }

    fn spawn_live_poller(&self) {
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        let target = Arc::clone(&self.poller_target);

        std::thread::spawn(move || {
            let mut last_seq: HashMap<String, u64> = HashMap::new();
            let mut last_meta = Instant::now() - Duration::from_secs(10);
            let mut cached_devices = sim_bridge::discover_devices();

            loop {
                let cfg = target
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or(PollerTarget {
                        selected: "bloodapple".to_string(),
                        rot: 0,
                        div: 2,
                        paused: false,
                    });

                let mut pushed = false;

                if last_meta.elapsed() >= Duration::from_millis(2400) {
                    cached_devices = sim_bridge::discover_devices();
                    if let Ok(mut q) = inbox.lock() {
                        q.push(BgUpdate::Devices(cached_devices.clone()));
                    }
                    if let Some(sel) = cached_devices.iter().find(|d| d.name == cfg.selected) {
                        let snap = sim_bridge::sample_telemetry(sel, false);
                        if let Ok(mut q) = inbox.lock() {
                            q.push(BgUpdate::Telemetry {
                                device: sel.name.clone(),
                                snap,
                            });
                        }
                    }
                    last_meta = Instant::now();
                    pushed = true;
                }

                if !cfg.paused {
                    if sim_bridge::is_macos_backend() {
                        // On macOS, capture the selected booted simulator cleanly via zero-PNG BMP stream
                        if let Some(sel) = cached_devices.iter().find(|d| d.name == cfg.selected && d.running) {
                            if let Some(frame) = sim_bridge::read_live_frame_for_device(sel, cfg.rot, cfg.div) {
                                if let Ok(mut q) = inbox.lock() {
                                    q.push(BgUpdate::Frame {
                                        device: sel.name.clone(),
                                        frame,
                                    });
                                }
                                pushed = true;
                            }
                        }
                    } else {
                        for dev in &cached_devices {
                            if !dev.running {
                                continue;
                            }
                            let is_sel = dev.name == cfg.selected;
                            if let Some(hdr) = sim_bridge::read_sfbr_header(&dev.ring_path) {
                                let prev = last_seq.get(&dev.name).copied().unwrap_or(0);
                                if hdr.seq != prev && hdr.seq > 0 {
                                    let rot = if is_sel { cfg.rot } else { 0 };
                                    let div = if is_sel { cfg.div } else { 3 };
                                    if let Some(frame) =
                                        sim_bridge::read_sfbr_live_frame(&dev.ring_path, rot, div)
                                    {
                                        last_seq.insert(dev.name.clone(), frame.seq);
                                        if let Ok(mut q) = inbox.lock() {
                                            q.push(BgUpdate::Frame {
                                                device: dev.name.clone(),
                                                frame,
                                            });
                                        }
                                        pushed = true;
                                    }
                                }
                            }
                        }
                    }
                }

                if pushed {
                    Self::wake_ui(&waker);
                }
                let sleep_ms = if sim_bridge::is_macos_backend() { 70 } else { 38 };
                std::thread::sleep(Duration::from_millis(sleep_ms));
            }
        });
    }

    pub fn poll_background(&mut self) -> bool {
        let updates: Vec<BgUpdate> = {
            let Ok(mut q) = self.inbox.lock() else {
                return false;
            };
            if q.is_empty() {
                return false;
            }
            std::mem::take(&mut *q)
        };

        for u in updates {
            match u {
                BgUpdate::Frame { device, frame } => {
                    self.frames.insert(device, frame);
                }
                BgUpdate::Telemetry { device, snap } => {
                    if snap.running {
                        self.fleet_running_mb = snap.total_rss_mb + snap.gpu.rss_mb;
                    }
                    if device == self.selected_device {
                        self.telemetry = snap;
                    }
                }
                BgUpdate::Devices(devs) => {
                    self.devices = devs;
                    self.creating_device = false;
                    if !self.devices.iter().any(|d| d.name == self.selected_device) {
                        if let Some(first) = self.devices.first() {
                            self.selected_device = first.name.clone();
                        }
                    }
                }
                BgUpdate::Ax { device, nodes } => {
                    if device == self.selected_device {
                        self.ax_nodes = nodes;
                    }
                }
                BgUpdate::Toast { title, detail } => {
                    self.push_toast(title, detail);
                }
                BgUpdate::ReloadStatus(st) => {
                    self.reload_status = st;
                }
            }
        }
        true
    }

    pub fn current_device(&self) -> Option<&AppleDeviceInfo> {
        self.devices
            .iter()
            .find(|d| d.name == self.selected_device)
            .or_else(|| self.devices.first())
    }

    pub fn running_count(&self) -> usize {
        self.devices.iter().filter(|d| d.running).count()
    }

    pub fn push_toast(&mut self, title: impl Into<String>, detail: Option<String>) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem {
            id,
            title: title.into(),
            detail,
        });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    pub fn dismiss_toast(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    pub fn select_device(&mut self, name: &str) {
        self.selected_device = name.to_string();
        self.active_page = ActivePage::Devices;
        self.more_menu_open = false;
        self.rot = 0;
        self.ax_nodes.clear();
        self.sync_poller_target();

        if let Some(dev) = self.devices.iter().find(|d| d.name == name).cloned() {
            if dev.running {
                if let Some(frame) = sim_bridge::read_live_frame_for_device(&dev, self.rot, self.stream_div) {
                    self.frames.insert(dev.name.clone(), frame);
                }
            }
            self.telemetry = sim_bridge::sample_telemetry(&dev, false);
        }
    }

    pub fn select_device_by_index(&mut self, idx: usize) {
        if let Some(name) = self.devices.get(idx).map(|d| d.name.clone()) {
            self.select_device(&name);
        }
    }

    pub fn open_add_modal(&mut self) {
        self.more_menu_open = false;
        self.add_modal_open = true;
        self.catalog_search.text.clear();
        self.catalog_cat = DeviceCategory::All;
        let slug = suggest_device_slug(&self.selected_catalog_model, &self.devices);
        self.new_device_name = TextEdit::new(slug);
    }

    pub fn pick_catalog_model(&mut self, model: &str) {
        self.selected_catalog_model = model.to_string();
        let slug = suggest_device_slug(model, &self.devices);
        self.new_device_name = TextEdit::new(slug);
    }

    pub fn create_selected_device(&mut self) {
        let model = self.selected_catalog_model.clone();
        let raw_name = self.new_device_name.text.trim().to_string();
        let slug = if raw_name.is_empty() {
            suggest_device_slug(&model, &self.devices)
        } else {
            sanitize_slug(&raw_name)
        };
        if slug.is_empty() {
            self.push_toast("Invalid device name", Some("Use lowercase letters and digits.".into()));
            return;
        }
        if self.devices.iter().any(|d| d.name == slug) {
            self.push_toast(
                format!("Device '{slug}' already exists"),
                Some("Choose another short name.".into()),
            );
            return;
        }

        self.creating_device = true;
        self.add_modal_open = false;
        let prov_detail = if sim_bridge::is_macos_backend() {
            format!("Creating native CoreSimulator device '{slug}'…")
        } else {
            format!("Provisioning real iOS 27.2 container '{slug}'…")
        };
        self.push_toast(format!("Creating {model}"), Some(prov_detail));

        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        let target = Arc::clone(&self.poller_target);
        std::thread::spawn(move || {
            let (ok, msg) = sim_bridge::create_device(&slug, &model);
            let devs = sim_bridge::discover_devices();
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Devices(devs));
                if ok {
                    if let Ok(mut t) = target.lock() {
                        t.selected = slug.clone();
                    }
                    let ready_msg = if sim_bridge::is_macos_backend() {
                        "Ready to boot via Apple CoreSimulator".into()
                    } else {
                        "Ready to boot on iOS 27.2".into()
                    };
                    q.push(BgUpdate::Toast {
                        title: format!("Created {model} ({slug})"),
                        detail: Some(ready_msg),
                    });
                } else {
                    q.push(BgUpdate::Toast {
                        title: format!("Create {model} failed"),
                        detail: Some(msg),
                    });
                }
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn delete_device_by_name(&mut self, name: &str) {
        if self.devices.len() <= 1 {
            self.push_toast("Keep at least one device", Some("Create another phone first.".into()));
            return;
        }
        let Some(dev) = self.devices.iter().find(|d| d.name == name).cloned() else {
            return;
        };
        let target_name = dev.name.clone();
        self.more_menu_open = false;
        self.push_toast(format!("Removing '{target_name}'…"), None);
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let (ok, msg) = sim_bridge::delete_device_info(&dev);
            let devs = sim_bridge::discover_devices();
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Devices(devs));
                q.push(BgUpdate::Toast {
                    title: if ok {
                        format!("Deleted device '{target_name}'")
                    } else {
                        format!("Delete '{target_name}' failed")
                    },
                    detail: if msg.is_empty() { None } else { Some(msg) },
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn device_lifecycle(&mut self, name: &str, action: &str) {
        let Some(dev) = self.devices.iter().find(|d| d.name == name).cloned() else {
            return;
        };
        let dev_name = dev.name.clone();
        let act = action.to_string();
        self.more_menu_open = false;
        let sub = if sim_bridge::is_macos_backend() {
            "Running native Apple CoreSimulator (xcrun simctl)"
        } else {
            "Running real x86sim Apple runtime command"
        };
        self.push_toast(format!("{} '{dev_name}'…", capitalize(&act)), Some(sub.into()));

        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let (ok, msg) = sim_bridge::lifecycle_device(&dev, &act);
            let devs = sim_bridge::discover_devices();
            let snap = devs
                .iter()
                .find(|d| d.name == dev_name)
                .map(|d| sim_bridge::sample_telemetry(d, false));
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Devices(devs));
                if let Some(s) = snap {
                    q.push(BgUpdate::Telemetry {
                        device: dev_name.clone(),
                        snap: s,
                    });
                }
                q.push(BgUpdate::Toast {
                    title: if ok {
                        format!("{} complete ({dev_name})", capitalize(&act))
                    } else {
                        format!("{} failed ({dev_name})", capitalize(&act))
                    },
                    detail: if msg.is_empty() { None } else { Some(truncate_str(&msg, 96)) },
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn open_in_simulator_app(&mut self) {
        let Some(dev) = self.current_device().cloned() else { return };
        self.more_menu_open = false;
        if !sim_bridge::is_macos_backend() {
            return;
        }
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let (ok, msg) = crate::macos_sim::open_in_simulator_app(&dev.udid);
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Toast {
                    title: if ok {
                        format!("Opened {} in Simulator.app", dev.model)
                    } else {
                        "Could not open Simulator.app".into()
                    },
                    detail: if msg.is_empty() { None } else { Some(truncate_str(&msg, 96)) },
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn send_touch_gesture(&mut self, phase: &str, sx: f64, sy: f64, nx: f64, ny: f64) {
        if phase == "move" {
            if let Some(prev) = self.last_drag_move {
                if prev.elapsed() < Duration::from_millis(16) {
                    return;
                }
            }
            self.last_drag_move = Some(Instant::now());
        } else {
            self.last_drag_move = None;
        }
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            return;
        }
        let rot = self.rot;
        if sim_bridge::is_macos_backend() {
            if phase != "up" {
                return;
            }
            let notify_idb = !self.idb_hint_shown;
            if notify_idb {
                self.idb_hint_shown = true;
            }
            let inbox = Arc::clone(&self.inbox);
            let waker = Arc::clone(&self.waker_slot);
            std::thread::spawn(move || {
                let ok = sim_bridge::send_touch_gesture(&dev, rot, "up", sx, sy, nx, ny);
                if !ok && notify_idb {
                    if let Ok(mut q) = inbox.lock() {
                        q.push(BgUpdate::Toast {
                            title: "Install idb for direct in-window touch".into(),
                            detail: Some("brew tap facebook/fb && brew install idb-companion && pip3 install fb-idb".into()),
                        });
                    }
                    Self::wake_ui(&waker);
                }
            });
            return;
        }
        let _ = sim_bridge::send_touch_gesture(&dev, rot, phase, sx, sy, nx, ny);
    }

    pub fn send_button(&mut self, btn: &str) {
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            self.push_toast("Device is stopped", Some("Boot the device first.".into()));
            return;
        }
        let b = btn.to_string();
        std::thread::spawn(move || {
            let _ = sim_bridge::send_button_device(&dev, &b);
        });
    }

    pub fn send_app_switcher(&mut self) {
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            return;
        }
        std::thread::spawn(move || {
            let _ = sim_bridge::send_app_switcher_device(&dev);
        });
    }

    pub fn rotate_screen(&mut self, left: bool) {
        self.rot = (self.rot + if left { 270 } else { 90 }) % 360;
        self.sync_poller_target();
        if let Some(dev) = self.current_device().cloned() {
            if dev.running {
                let dev_rot = dev.clone();
                std::thread::spawn(move || {
                    let _ = sim_bridge::send_rotate_device(&dev_rot, left);
                });
                if let Some(frame) = sim_bridge::read_live_frame_for_device(&dev, self.rot, self.stream_div) {
                    self.frames.insert(dev.name.clone(), frame);
                }
            }
        }
    }

    pub fn send_shake(&mut self) {
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            return;
        }
        let model = dev.model.clone();
        std::thread::spawn(move || {
            let _ = sim_bridge::send_shake_device(&dev);
        });
        self.push_toast("Sent Shake gesture", Some(model));
    }

    pub fn toggle_ax_overlay(&mut self) {
        self.ax_overlay_on = !self.ax_overlay_on;
        if self.ax_overlay_on {
            self.refresh_ax_tree();
        }
    }

    pub fn refresh_ax_tree(&mut self) {
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            self.ax_nodes.clear();
            return;
        }
        if self.headless {
            self.ax_nodes = sim_bridge::query_simax_tree(&dev);
            return;
        }
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let nodes = sim_bridge::query_simax_tree(&dev);
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Ax {
                    device: dev.name,
                    nodes,
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn refresh_telemetry_now(&mut self, include_aot: bool) {
        let Some(dev) = self.current_device().cloned() else { return };
        if self.headless {
            self.telemetry = sim_bridge::sample_telemetry(&dev, include_aot);
            return;
        }
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let snap = sim_bridge::sample_telemetry(&dev, include_aot);
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Telemetry {
                    device: dev.name,
                    snap,
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn toggle_appearance(&mut self) {
        self.dark_appearance = !self.dark_appearance;
        let dark = self.dark_appearance;
        let mode = if dark { "dark" } else { "light" };
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            return;
        }
        self.push_toast(
            format!("Appearance -> {}", capitalize(mode)),
            Some(dev.model.clone()),
        );
        std::thread::spawn(move || {
            let _ = sim_bridge::set_appearance_device(&dev, dark);
        });
    }

    pub fn set_location(&mut self, lat: f64, lon: f64, label: &str) {
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            return;
        }
        let lat_s = format!("{lat:.4}");
        let lon_s = format!("{lon:.4}");
        self.push_toast(format!("GPS -> {label}"), Some(format!("{lat_s}, {lon_s}")));
        std::thread::spawn(move || {
            let _ = sim_bridge::set_location_device(&dev, lat, lon);
        });
    }

    pub fn launch_app(&mut self, bundle: &str, label: &str) {
        let Some(dev) = self.current_device().cloned() else { return };
        self.more_menu_open = false;
        if !dev.running {
            self.push_toast("Device is stopped", Some("Boot the device before launching apps.".into()));
            return;
        }
        let b = bundle.to_string();
        let lbl = label.to_string();
        self.push_toast(format!("Launching {lbl}"), Some(b.clone()));
        std::thread::spawn(move || {
            let _ = sim_bridge::launch_app_device(&dev, &b);
        });
    }

    pub fn toggle_feature(&mut self, feat: &str, next_on: bool) {
        if sim_bridge::is_macos_backend() {
            self.push_toast(
                "Managed by macOS CoreSimulator",
                Some(format!("{feat} is configured automatically on macOS.")),
            );
            return;
        }
        let Some(dev) = self.current_device().cloned() else { return };
        let f = feat.to_string();
        let val = if next_on { "on" } else { "off" };
        for (k, v) in &mut self.telemetry.features {
            if k == &f {
                *v = next_on;
            }
        }
        self.push_toast(format!("Feature '{f}' -> {val}"), Some(dev.name.clone()));
        std::thread::spawn(move || {
            let _ = sim_bridge::run_x86sim(&["aot", "--device", &dev.name, "features", "set", &f, val]);
        });
    }

    pub fn capture_screenshot(&mut self) {
        let Some(dev) = self.current_device().cloned() else { return };
        if !dev.running {
            self.push_toast("Device is stopped", Some("Nothing to capture.".into()));
            return;
        }
        let slug = sanitize_slug(&dev.name);
        let out = format!("/tmp/bloodsim-{}-shot.png", if slug.is_empty() { "device" } else { &slug });
        let out_c = out.clone();
        self.push_toast("Capturing Retina PNG…", Some(out.clone()));
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let (ok, msg) = sim_bridge::save_screenshot_device(&dev, &out_c);
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Toast {
                    title: if ok {
                        format!("Saved screenshot ({})", dev.name)
                    } else {
                        "Screenshot failed".into()
                    },
                    detail: Some(if ok { out_c } else { msg }),
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn fetch_duo_runtime(&mut self) {
        let toast_sub = if sim_bridge::is_macos_backend() {
            "Use Xcode -> Settings -> Components to download runtimes"
        } else {
            "Running x86sim runtime fetch 24B91016s (8.3 GB)"
        };
        self.push_toast("Fetching iPhone Duo Runtime…", Some(toast_sub.into()));
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let (ok, msg) = sim_bridge::fetch_duo_runtime();
            let devs = sim_bridge::discover_devices();
            if let Ok(mut q) = inbox.lock() {
                q.push(BgUpdate::Devices(devs));
                q.push(BgUpdate::Toast {
                    title: if ok {
                        "iPhone Duo runtime ready".into()
                    } else {
                        "Duo runtime fetch notice".into()
                    },
                    detail: if msg.is_empty() { None } else { Some(truncate_str(&msg, 96)) },
                });
            }
            Self::wake_ui(&waker);
        });
    }

    pub fn run_swift_hot_reload(&mut self) {
        let Some(dev) = self.current_device().cloned() else { return };
        let src = self.reload_code.text.clone();
        self.reload_status = if sim_bridge::is_macos_backend() {
            format!("Compiling native SwiftUI app via xcrun swiftc for {}…", dev.name)
        } else {
            format!("Compiling ARM64 SwiftUI dylib for {}…", dev.name)
        };
        let inbox = Arc::clone(&self.inbox);
        let waker = Arc::clone(&self.waker_slot);
        std::thread::spawn(move || {
            let (ok, msg) = sim_bridge::compile_hot_reload_device(&dev, &src);
            if let Ok(mut q) = inbox.lock() {
                let st = if ok {
                    format!("Hot-reloaded onto {} ({})", dev.model, dev.name)
                } else {
                    format!("Build message: {}", truncate_str(&msg, 120))
                };
                q.push(BgUpdate::ReloadStatus(st));
                q.push(BgUpdate::Toast {
                    title: if ok {
                        "SwiftUI Hot-Reload Succeeded".into()
                    } else {
                        "SwiftUI Hot-Reload Notice".into()
                    },
                    detail: Some(truncate_str(&msg, 90)),
                });
            }
            Self::wake_ui(&waker);
        });
    }
}

pub fn format_mem_mb(mb: f64) -> String {
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else if mb >= 1.0 {
        format!("{:.0} MB", mb)
    } else {
        "0 MB".to_string()
    }
}

pub fn format_uptime(sec: u64) -> String {
    if sec == 0 {
        return "—".to_string();
    }
    let h = sec / 3600;
    let m = (sec % 3600) / 60;
    let s = sec % 60;
    if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

pub fn sanitize_slug(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .map(|c| c.to_ascii_lowercase())
        .take(24)
        .collect()
}

pub fn suggest_device_slug(model: &str, existing: &[AppleDeviceInfo]) -> String {
    let base: String = model
        .to_ascii_lowercase()
        .replace("(3rd generation)", "se3")
        .replace("(2nd generation)", "se2")
        .replace("pro max", "max")
        .replace("-inch", "")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(14)
        .collect();
    let base = if base.is_empty() { "device".to_string() } else { base };
    if !existing.iter().any(|d| d.name == base) {
        return base;
    }
    for n in 2..99 {
        let cand = format!("{base}{n}");
        if !existing.iter().any(|d| d.name == cand) {
            return cand;
        }
    }
    format!("{base}x")
}

fn capitalize(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
        None => String::new(),
    }
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{head}…")
    }
}
