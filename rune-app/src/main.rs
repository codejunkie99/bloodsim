//! BloodSim Studio — Native GPU-Rendered Multi-Phone iOS 27.2 Simulator Studio built with `anomalyco/rune`.
//!
//! Zero Electron · Zero WKWebView · Zero Browser · `#![forbid(unsafe_code)]`
//! Direct seqlock SFBR shared-memory streaming + SIMHID Unix socket + SIMAX + live `/proc` & `mtlvk` profiling.

#![forbid(unsafe_code)]

mod desktop;
mod devices;
mod inspector;
mod sim_bridge;
mod state;
mod theme;
mod view;

use rune::{App, AppSpec, Chrome, ColorScheme};

use crate::state::{ActivePage, AppState};

fn init_app() -> AppState {
    AppState::new(rune::is_headless())
}

fn select_if_present(s: &mut AppState, name: &str) {
    if s.devices.iter().any(|d| d.name == name) {
        s.select_device(name);
    }
}

fn main() {
    rune::prewarm_gpu();
    rune::set_app_id("dev.bloodsim.studio");

    let spec = AppSpec::<AppState> {
        min_size: Some((1080.0, 700.0)),
        setup: Some(|s: &mut AppState, waker| s.attach_waker(waker)),
        poll: Some(|s: &mut AppState, _t, _tx| s.poll_background()),
        on_key: Some(desktop::on_key),
        scenes: &[
            ("default", |_: &mut AppState| {}),
            ("fleet", |s: &mut AppState| {
                s.active_page = ActivePage::FleetGrid;
            }),
            ("add-phone", |s: &mut AppState| {
                s.open_add_modal();
            }),
            ("iphone-se", |s: &mut AppState| {
                select_if_present(s, "iphonese");
            }),
            ("iphone-air", |s: &mut AppState| {
                select_if_present(s, "iphoneair");
            }),
            ("iphone-18-max", |s: &mut AppState| {
                select_if_present(s, "iphone18max");
            }),
            ("iphone-13-mini", |s: &mut AppState| {
                select_if_present(s, "iphone13mini");
            }),
            ("iphone-duo", |s: &mut AppState| {
                s.duo_unfolded = false;
                select_if_present(s, "iphoneduo");
            }),
            ("iphone-duo-unfolded", |s: &mut AppState| {
                s.duo_unfolded = true;
                select_if_present(s, "iphoneduo");
            }),
            ("ipad-pro", |s: &mut AppState| {
                select_if_present(s, "ipadpro11");
            }),
            ("develop", |s: &mut AppState| {
                s.active_page = ActivePage::Develop;
            }),
        ],
        ..AppSpec::new("BloodSim", (1440.0, 900.0), init_app, view::view)
    };

    let chrome = Chrome {
        full_size_content: true,
        traffic_lights: Some((16.0, 16.0)),
        drag_regions: true,
    };

    let base = App::new(spec)
        .chrome(chrome)
        .color_scheme(ColorScheme::Dark);

    let app = desktop::native_menu_items()
        .into_iter()
        .fold(base, App::menu_item);

    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim_bridge::{ChassisStyle, DeviceCategory};
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    #[test]
    fn real_multi_phone_discovery_and_85_model_catalog() {
        let state = AppState::new(true);
        assert!(
            state.devices.len() >= 8,
            "Expected at least 8 real Apple devices on disk including iPhone Duo, found {}",
            state.devices.len()
        );
        assert!(
            state.catalog.len() >= 80,
            "Expected full 85-model Apple catalog, found {}",
            state.catalog.len()
        );
        assert!(
            state.devices.iter().any(|d| d.chassis == ChassisStyle::ClassicHomeButton),
            "iPhone SE 3rd gen Touch ID chassis present"
        );
        assert!(
            state.devices.iter().any(|d| d.chassis == ChassisStyle::FoldableDuo),
            "iPhone Duo foldable chassis present"
        );
        assert!(
            state.devices.iter().any(|d| d.chassis == ChassisStyle::TabletIPad),
            "iPad Pro 11-inch M5 tablet chassis present"
        );
        assert!(
            state.devices.iter().any(|d| d.chassis == ChassisStyle::AirUltraThin),
            "iPhone Air ultra-thin chassis present"
        );
        assert!(
            state.devices.iter().any(|d| d.chassis == ChassisStyle::ClassicNotch),
            "iPhone 13 mini classic notch chassis present"
        );
    }

    #[test]
    fn headless_rune_studio_multi_phone_switching_fleet_and_add_modal() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(AppState::new(true), view::view, (1440.0, 900.0), env);
        rt.frame(0.0);

        assert_eq!(rt.state.active_page, ActivePage::Devices);
        assert!(rt.state.perf_open, "Performance inspector open by default");
        assert!(rt.find("stage-hardware-rail").is_some(), "Hardware rail rendered");
        assert!(rt.find("right-inspector").is_some(), "Right inspector rendered");

        // 1. Switch to iPhone SE (3rd gen) via left sidebar and verify Touch ID chassis!
        let (sx, sy) = rt.find("side-dev-iphonese").expect("iphonese sidebar row");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(0.1);
        assert_eq!(rt.state.selected_device, "iphonese");
        assert!(rt.find("chassis-se").is_some(), "iPhone SE Touch ID chassis visible");
        assert!(rt.find("btn-touchid-home").is_some(), "Clickable Touch ID Home button visible");

        // 2. Switch to iPhone Duo via left sidebar, verify Folded Cover -> click Unfolded Inner!
        let (dux, duy) = rt.find("side-dev-iphoneduo").expect("iphoneduo sidebar row");
        rt.pointer_down(dux, duy);
        rt.pointer_up(dux, duy);
        rt.frame(0.15);
        assert_eq!(rt.state.selected_device, "iphoneduo");
        assert!(rt.find("chassis-duo-folded").is_some(), "iPhone Duo folded cover chassis visible");
        let (ux, uy) = rt.find("duo-mode-unfolded").expect("Unfolded Inner toggle visible");
        rt.pointer_down(ux, uy);
        rt.pointer_up(ux, uy);
        rt.frame(0.18);
        assert!(rt.state.duo_unfolded);
        assert!(rt.find("chassis-duo-unfolded").is_some(), "iPhone Duo unfolded inner chassis visible");

        // 3. Switch to iPad Pro 11-inch M5 via left sidebar!
        let (px, py) = rt.find("side-dev-ipadpro11").expect("ipadpro11 sidebar row");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(0.2);
        assert_eq!(rt.state.selected_device, "ipadpro11");
        assert!(rt.find("chassis-ipad").is_some(), "iPad Pro tablet chassis visible");

        // 4. Switch to Fleet Grid and confirm all configured real phones appear as cards
        let (fx, fy) = rt.find("nav-fleet").expect("nav-fleet button");
        rt.pointer_down(fx, fy);
        rt.pointer_up(fx, fy);
        rt.frame(0.3);
        assert_eq!(rt.state.active_page, ActivePage::FleetGrid);
        assert!(rt.find("fleet-card-bloodapple").is_some(), "bloodapple fleet card visible");
        assert!(rt.find("fleet-card-iphoneduo").is_some(), "iphoneduo fleet card visible");
        assert!(rt.find("fleet-card-iphone18max").is_some(), "iphone18max fleet card visible");
        assert!(rt.find("fleet-card-iphoneair").is_some(), "iphoneair fleet card visible");
        assert!(rt.find("fleet-card-ipadpro11").is_some(), "ipadpro11 fleet card visible");

        // 5. Click "+ Add Phone / Device" button in Fleet Grid and filter catalog by iPad!
        let (ax, ay) = rt.find("fleet-btn-add").expect("fleet-btn-add button visible");
        rt.pointer_down(ax, ay);
        rt.pointer_up(ax, ay);
        rt.frame(0.4);
        assert!(rt.state.add_modal_open);
        assert!(rt.find("modal-add-device").is_some(), "Add Device modal visible");

        let (ix, iy) = rt.find("cat-tab-iPad").expect("iPad category tab visible");
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(0.5);
        assert_eq!(rt.state.catalog_cat, DeviceCategory::IPad);

        // Close modal via close button
        let (cx, cy) = rt.find("btn-close-add-modal").expect("close modal button visible");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.55);
        assert!(!rt.state.add_modal_open);

        // Also test Cmd+N & Esc desktop key handlers
        let ev = KeyEvent {
            key: Key::Command('n'),
            mods: Mods::default(),
        };
        assert!(desktop::on_key(&mut rt.state, &ev, &mut rune::Tx::default()));
        assert!(rt.state.add_modal_open);
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert!(desktop::on_key(&mut rt.state, &esc, &mut rune::Tx::default()));
        assert!(!rt.state.add_modal_open);

        // 6. Switch to Develop hot-reload page
        let (dx, dy) = rt.find("nav-develop").expect("nav-develop visible");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.6);
        assert_eq!(rt.state.active_page, ActivePage::Develop);
        assert!(rt.find("btn-hot-reload").is_some(), "Hot-Reload button visible");
    }
}
