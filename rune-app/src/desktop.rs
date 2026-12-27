//! Native desktop keyboard shortcuts, direct SIMHID keyboard forwarding, and OS menu bar.

use rune::{Key, KeyEvent, MenuItem, Shortcut, Tx};

use crate::sim_bridge;
use crate::state::{ActivePage, AppState};

fn with_accel(item: MenuItem<AppState>, accel: &str) -> MenuItem<AppState> {
    match accel.parse::<Shortcut>() {
        Ok(sc) => item.key_equivalent(sc),
        Err(_) => item,
    }
}

pub fn native_menu_items() -> Vec<MenuItem<AppState>> {
    vec![
        with_accel(
            MenuItem::new("Add Phone / Apple Device…", |s: &mut AppState, _| s.open_add_modal())
                .id("dev-add-phone")
                .menu("Device"),
            "mod+n",
        ),
        with_accel(
            MenuItem::new("Fleet Gallery Grid", |s: &mut AppState, _| {
                s.active_page = ActivePage::FleetGrid;
            })
            .id("view-fleet")
            .menu("View"),
            "mod+g",
        ),
        MenuItem::separator().menu("Device"),
        with_accel(
            MenuItem::new("Home Button", |s: &mut AppState, _| s.send_button("home"))
                .id("dev-home")
                .menu("Device"),
            "mod+h",
        ),
        with_accel(
            MenuItem::new("Toggle Keyboard Forwarding", |s: &mut AppState, _| {
                s.kb_capture_on = !s.kb_capture_on;
            })
            .id("dev-kb")
            .menu("Device"),
            "mod+k",
        ),
        MenuItem::new("Rotate Left", |s: &mut AppState, _| s.rotate_screen(true))
            .id("dev-rot-l")
            .menu("Device"),
        MenuItem::new("Rotate Right", |s: &mut AppState, _| s.rotate_screen(false))
            .id("dev-rot-r")
            .menu("Device"),
        MenuItem::new("Toggle SIMAX Overlay", |s: &mut AppState, _| s.toggle_ax_overlay())
            .id("dev-ax")
            .menu("Device"),
        MenuItem::new("Save Retina PNG Screenshot", |s: &mut AppState, _| s.capture_screenshot())
            .id("dev-shot")
            .menu("Device"),
    ]
}

pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape {
        if s.add_modal_open {
            s.add_modal_open = false;
            return true;
        }
        if s.more_menu_open {
            s.more_menu_open = false;
            return true;
        }
        if s.kb_capture_on {
            s.kb_capture_on = false;
            s.push_toast("Keyboard forwarding OFF", None);
            return true;
        }
        return false;
    }

    // Direct hardware keyboard forwarding (Linux SIMHID / macOS idb) when active
    if s.kb_capture_on && !tx.text_focused() && !s.add_modal_open {
        if let Some(dev) = s.current_device() {
            if dev.running {
                if sim_bridge::is_macos_backend() {
                    if let Key::Text(t) = &ev.key {
                        let udid = dev.udid.clone();
                        let txt = t.clone();
                        std::thread::spawn(move || {
                            let _ = crate::macos_sim::send_key_text(&udid, &txt);
                        });
                        return true;
                    }
                } else {
                    let mapped = match &ev.key {
                        Key::Enter => Some((0x28, false)),
                        Key::Backspace => Some((0x2a, false)),
                        Key::Tab => Some((0x2b, false)),
                        Key::Right => Some((0x4f, false)),
                        Key::Left => Some((0x50, false)),
                        Key::Down => Some((0x51, false)),
                        Key::Up => Some((0x52, false)),
                        Key::Text(t) => t.chars().next().and_then(sim_bridge::ascii_to_hid),
                        _ => None,
                    };
                    if let Some((usage, shift)) = mapped {
                        let sock = dev.hid_sock.clone();
                        std::thread::spawn(move || {
                            let _ = sim_bridge::send_hid_key(&sock, usage, shift);
                        });
                        return true;
                    }
                }
            }
        }
    }

    match ev.key {
        Key::Command('n') => {
            s.open_add_modal();
            true
        }
        Key::Command('g') => {
            s.active_page = if s.active_page == ActivePage::FleetGrid {
                ActivePage::Devices
            } else {
                ActivePage::FleetGrid
            };
            true
        }
        Key::Command('h') => {
            s.send_button("home");
            true
        }
        Key::Command('k') => {
            s.kb_capture_on = !s.kb_capture_on;
            true
        }
        Key::Command('1') => { s.select_device_by_index(0); true }
        Key::Command('2') => { s.select_device_by_index(1); true }
        Key::Command('3') => { s.select_device_by_index(2); true }
        Key::Command('4') => { s.select_device_by_index(3); true }
        Key::Command('5') => { s.select_device_by_index(4); true }
        Key::Command('6') => { s.select_device_by_index(5); true }
        Key::Command('7') => { s.select_device_by_index(6); true }
        Key::Command('8') => { s.select_device_by_index(7); true }
        _ => false,
    }
}
