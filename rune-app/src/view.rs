//! BloodSim Studio — Root Native GPU-Rendered Rune 3-Pane Desktop Workbench.
//!
//! Layout:
//! - Left 224px Sidebar: BloodSim brand + Devices (with live multi-phone fleet switcher & + Add Phone)
//!   + Fleet Grid + Develop + Versions + Pre-translate + Setup + Settings + live memory footer
//! - Top 46px Chrome Bar: `< Devices / <Model>` + live status + Restart / Stop-Start / More / + Add Phone / Share
//! - Center Stage (`#141416`): Authentic per-model Apple hardware chassis + floating 3-pill hardware rail
//!   (or Fleet Grid / Develop / Versions / Pre-translate / Setup / Settings views)
//! - Right 324px Inspector: x86Sim 1:1 live Memory/CPU/GPU/Processes/SIMAX/Features inspector

use rune::{Align, Color, Cx, El, ScrollSpec, Side, SurfaceFit, TextStyle, col, el, icon, row, text};
use rune_kit::{Kit, TextArea};

use crate::devices::{add_device_modal, fleet_grid_view, hardware_rail, phone_stage_chassis};
use crate::inspector::right_inspector;
use crate::sim_bridge::{self, ChassisStyle};
use crate::state::{ActivePage, AppState, format_mem_mb};
use crate::theme::{
    IC_BOLT, IC_CHEV_LEFT, IC_CLOSE, IC_DOWNLOAD, IC_DUO, IC_GRID, IC_IPAD, IC_MORE, IC_PHONE,
    IC_PLAY, IC_PLUS, IC_ROT_R, IC_SHARE, IC_SLIDERS, IC_STOP, IC_WRENCH, PAL, TY_BRAND, TY_MONO,
    TY_MONO_TINY, TY_PAGE_TITLE, TY_SMALL, TY_SMALL_SEMI, TY_TINY, TY_TITLE, TY_UI, TY_UI_SEMI,
    obsidian_modal, rgb, rgba, studio_kit,
};

fn nav_row(
    key: &str,
    ic: &'static rune::Icon,
    label: &str,
    badge: Option<String>,
    active: bool,
    on_click: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut r = row()
        .key(key.to_string())
        .w_full()
        .h(30.0)
        .px(10.0)
        .radius(7.0)
        .items_center()
        .justify_between()
        .fill(if active { PAL.bg_card_hi } else { Color::TRANSPARENT })
        .border(1.0, if active { PAL.border_mid } else { Color::TRANSPARENT })
        .hover(if active { PAL.bg_card_hi } else { PAL.bg_hover })
        .hit()
        .on_press(on_click)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(icon(ic, 14.0).color(if active { PAL.ink } else { PAL.ink_2 }))
                .child(
                    text(label.to_string())
                        .font(if active { TY_UI_SEMI } else { TY_UI })
                        .color(if active { PAL.ink } else { PAL.ink_2 }),
                ),
        );
    if let Some(b) = badge {
        r = r.child(
            row()
                .px(6.0)
                .py(1.0)
                .radius(999.0)
                .fill(PAL.bg_card)
                .border(1.0, PAL.border)
                .child(text(b).font(TY_TINY).color(PAL.ink_2)),
        );
    }
    r
}

fn left_sidebar(s: &AppState, titlebar_inset: f32) -> El {
    let top_pad = if titlebar_inset > 16.0 { 38.0 } else { 14.0 };

    let brand = row()
        .w_full()
        .px(10.0)
        .pb(10.0)
        .items_center()
        .justify_between()
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    row()
                        .size(22.0, 22.0)
                        .radius(6.0)
                        .center()
                        .fill(PAL.blue)
                        .border(1.0, rgba(255, 255, 255, 0.22))
                        .child(text("B").font(TextStyle::new(12.0, 760.0)).color(Color::WHITE)),
                )
                .child(text("BloodSim").font(TY_BRAND).color(PAL.ink)),
        )
        .child(
            row()
                .px(6.0)
                .py(2.0)
                .radius(5.0)
                .fill(PAL.bg_card)
                .border(1.0, PAL.border_mid)
                .child(
                    text(if sim_bridge::is_macos_backend() { "Metal GPU" } else { "Rune GPU" })
                        .font(TextStyle::new(9.5, 620.0))
                        .color(PAL.blue_bright),
                ),
        );

    // Compact Multi-Phone Fleet Switcher right in the left sidebar!
    let mut dev_list = col().w_full().pl(6.0).gap(2.0);
    for dev in &s.devices {
        let selected = s.active_page == ActivePage::Devices && s.selected_device == dev.name;
        let name = dev.name.clone();
        let ic = match dev.chassis {
            ChassisStyle::TabletIPad => &IC_IPAD,
            ChassisStyle::FoldableDuo => &IC_DUO,
            _ => &IC_PHONE,
        };
        let short_model = dev
            .model
            .replace(" (3rd generation)", " 3rd")
            .replace(" (2nd generation)", " 2nd")
            .replace("11-inch (M5)", "11\" M5");

        dev_list = dev_list.child(
            row()
                .key(format!("side-dev-{}", dev.name))
                .w_full()
                .h(28.0)
                .px(8.0)
                .radius(6.0)
                .items_center()
                .justify_between()
                .gap(6.0)
                .fill(if selected { PAL.blue_tint } else { Color::TRANSPARENT })
                .border(1.0, if selected { PAL.blue_border } else { Color::TRANSPARENT })
                .hover(if selected { PAL.blue_tint } else { PAL.bg_hover })
                .hit()
                .on_press(move |st: &mut AppState| st.select_device(&name))
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            el().size(6.0, 6.0)
                                .radius(3.0)
                                .fill(if dev.running { PAL.green } else { PAL.ink_dim }),
                        )
                        .child(icon(ic, 12.5).color(if selected { PAL.blue_bright } else { PAL.ink_3 }))
                        .child(
                            text(short_model)
                                .font(if selected { TY_SMALL_SEMI } else { TY_SMALL })
                                .color(if selected { PAL.ink } else { PAL.ink_2 })
                                .truncate(),
                        ),
                ),
        );
    }

    dev_list = dev_list.child(
        row()
            .key("side-btn-add-phone")
            .w_full()
            .h(26.0)
            .mt(2.0)
            .px(8.0)
            .radius(6.0)
            .items_center()
            .gap(6.0)
            .fill(rgba(255, 255, 255, 0.02))
            .border(1.0, PAL.border)
            .hover(PAL.bg_hover)
            .hit()
            .on_press(|st: &mut AppState| st.open_add_modal())
            .child(icon(&IC_PLUS, 11.5).color(PAL.blue_bright))
            .child(text("Add Phone / iPad…").font(TY_TINY).color(PAL.blue_bright)),
    );

    let running = s.running_count();
    let total_mem = if s.telemetry.running {
        format_mem_mb(s.telemetry.total_rss_mb + s.telemetry.gpu.rss_mb)
    } else if running > 0 && s.fleet_running_mb > 0.0 {
        format_mem_mb(s.fleet_running_mb)
    } else {
        "0 MB".to_string()
    };

    let footer = col()
        .w_full()
        .gap(2.0)
        .child(nav_row(
            "nav-setup",
            &IC_SLIDERS,
            "Setup",
            None,
            s.active_page == ActivePage::Setup,
            |st| st.active_page = ActivePage::Setup,
        ))
        .child(nav_row(
            "nav-settings",
            &IC_SLIDERS,
            "Settings",
            None,
            s.active_page == ActivePage::Settings,
            |st| st.active_page = ActivePage::Settings,
        ))
        .child(el().w_full().h(1.0).my(6.0).fill(PAL.border))
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(4.0)
                .items_center()
                .gap(6.0)
                .child(el().size(7.0, 7.0).radius(3.5).fill(if running > 0 { PAL.green } else { PAL.ink_3 }))
                .child(
                    text(format!("{running} running · {total_mem}"))
                        .font(TY_MONO_TINY)
                        .color(PAL.ink_2)
                        .truncate(),
                ),
        );

    row()
        .key("left-sidebar")
        .w(224.0)
        .h_full()
        .child(
            col()
                .w(223.0)
                .h_full()
                .pt(top_pad)
                .pb(10.0)
                .px(10.0)
                .justify_between()
                .fill(PAL.bg_side)
                .child(
                    col()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .gap(4.0)
                        .child(brand)
                        .child(nav_row(
                            "nav-devices",
                            &IC_PHONE,
                            "Devices",
                            Some(format!("{}", s.devices.len())),
                            s.active_page == ActivePage::Devices,
                            |st| st.active_page = ActivePage::Devices,
                        ))
                        .child(
                            col()
                                .w_full()
                                .grow(1.0)
                                .min_h(0.0)
                                .scroll(ScrollSpec { stick_bottom: false })
                                .gap(4.0)
                                .child(dev_list)
                                .child(el().w_full().h(1.0).my(4.0).fill(PAL.border))
                                .child(nav_row(
                                    "nav-fleet",
                                    &IC_GRID,
                                    "Fleet Grid",
                                    None,
                                    s.active_page == ActivePage::FleetGrid,
                                    |st| st.active_page = ActivePage::FleetGrid,
                                ))
                                .child(nav_row(
                                    "nav-develop",
                                    &IC_WRENCH,
                                    "Develop",
                                    None,
                                    s.active_page == ActivePage::Develop,
                                    |st| st.active_page = ActivePage::Develop,
                                ))
                                .child(nav_row(
                                    "nav-versions",
                                    &IC_DOWNLOAD,
                                    "Versions",
                                    Some(if sim_bridge::is_macos_backend() {
                                        s.current_device()
                                            .map(|d| sim_bridge::short_runtime_label(&d.runtime).replace("iOS ", ""))
                                            .unwrap_or_else(|| "Xcode".into())
                                    } else {
                                        "27.2".into()
                                    }),
                                    s.active_page == ActivePage::Versions,
                                    |st| st.active_page = ActivePage::Versions,
                                ))
                                .child(nav_row(
                                    "nav-aot",
                                    &IC_BOLT,
                                    "Pre-translate",
                                    None,
                                    s.active_page == ActivePage::PreTranslate,
                                    |st| st.active_page = ActivePage::PreTranslate,
                                )),
                        ),
                )
                .child(footer),
        )
        .child(el().w(1.0).h_full().fill(PAL.border))
}

fn top_action_btn(
    key: &str,
    ic: Option<&'static rune::Icon>,
    label: &str,
    tone: Option<(Color, Color, Color)>,
    on_click: impl Fn(&mut AppState) + 'static,
) -> El {
    let (bg, bd, fg) = tone.unwrap_or((PAL.bg_btn, PAL.border_mid, PAL.ink_2));
    let mut b = row()
        .key(key.to_string())
        .h(28.0)
        .px(10.0)
        .radius(7.0)
        .center()
        .gap(5.0)
        .fill(bg)
        .border(1.0, bd)
        .hover(PAL.bg_hover)
        .press_scale(0.97)
        .hit()
        .on_press(on_click);
    if let Some(i) = ic {
        b = b.child(icon(i, 12.5).color(fg));
    }
    if !label.is_empty() {
        b = b.child(text(label.to_string()).font(TY_SMALL_SEMI).color(fg));
    }
    b
}

fn top_chrome_bar(s: &AppState) -> El {
    let dev = s.current_device();
    let model_name = dev.map(|d| d.model.clone()).unwrap_or_else(|| "iPhone 17 Pro".into());
    let dev_slug = dev.map(|d| d.name.clone()).unwrap_or_else(|| "bloodapple".into());
    let rt_short = dev
        .map(|d| sim_bridge::short_runtime_label(&d.runtime))
        .unwrap_or_else(|| if sim_bridge::is_macos_backend() { "CoreSimulator".into() } else { "iOS 27.2".into() });
    let running = dev.map(|d| d.running).unwrap_or(false);

    let left = row()
        .items_center()
        .gap(8.0)
        .child(
            row()
                .key("crumb-devices")
                .h(26.0)
                .px(7.0)
                .radius(6.0)
                .items_center()
                .gap(4.0)
                .hover(PAL.bg_hover)
                .hit()
                .on_press(|st: &mut AppState| st.active_page = ActivePage::FleetGrid)
                .child(icon(&IC_CHEV_LEFT, 12.0).color(PAL.ink_3))
                .child(text("Devices").font(TY_SMALL).color(PAL.ink_2)),
        )
        .child(text("/").font(TY_SMALL).color(PAL.ink_dim))
        .child(text(model_name).font(TY_TITLE).color(PAL.ink))
        .child(
            row()
                .px(8.0)
                .py(3.0)
                .radius(999.0)
                .items_center()
                .gap(5.0)
                .fill(PAL.bg_card)
                .border(1.0, PAL.border)
                .child(el().size(6.0, 6.0).radius(3.0).fill(if running { PAL.green } else { PAL.ink_3 }))
                .child(
                    text(format!("{dev_slug} · {rt_short} · {}", if running { "Running" } else { "Stopped" }))
                        .font(TY_MONO_TINY)
                        .color(if running { PAL.ink_2 } else { PAL.ink_3 }),
                ),
        );

    let slug_restart = dev_slug.clone();
    let slug_life = dev_slug.clone();
    let share_rt = rt_short.clone();
    let right = row()
        .items_center()
        .gap(6.0)
        .child(top_action_btn("top-restart", Some(&IC_ROT_R), "Restart", None, move |st| {
            st.device_lifecycle(&slug_restart, "restart");
        }))
        .child(top_action_btn(
            "top-start-stop",
            Some(if running { &IC_STOP } else { &IC_PLAY }),
            if running { "Stop" } else { "Start" },
            if running {
                Some((PAL.red_tint, rgba(239, 68, 68, 0.36), PAL.red))
            } else {
                Some((PAL.green_tint, PAL.green_border, PAL.green))
            },
            move |st| st.device_lifecycle(&slug_life, if running { "stop" } else { "start" }),
        ))
        .child(top_action_btn("top-more", Some(&IC_MORE), "", None, |st| {
            st.more_menu_open = !st.more_menu_open;
        }))
        .child(top_action_btn(
            "top-add-phone",
            Some(&IC_PLUS),
            "Add Phone",
            Some((PAL.blue_tint, PAL.blue_border, PAL.blue_bright)),
            |st| st.open_add_modal(),
        ))
        .child(top_action_btn("top-share", Some(&IC_SHARE), "Share", None, move |st| {
            let msg = format!("BloodSim Studio · {} ({}) · {share_rt}", st.selected_device, st.devices.len());
            st.push_toast("Copied device spec", Some(msg));
        }));

    col()
        .key("top-chrome-bar")
        .w_full()
        .child(
            row()
                .w_full()
                .h(46.0)
                .px(16.0)
                .items_center()
                .fill(PAL.bg_top)
                .child(left)
                .child(el().grow(1.0).h_full().window_drag())
                .child(right),
        )
        .child(el().w_full().h(1.0).fill(PAL.border))
}

fn more_popover(s: &AppState) -> Option<El> {
    if !s.more_menu_open {
        return None;
    }
    let slug = s.selected_device.clone();
    let paused = s.telemetry.paused;
    let slug_pause = slug.clone();
    let slug_del = slug.clone();
    let bp_bundle = if sim_bridge::is_macos_backend() {
        "dev.bloodsim.live"
    } else {
        "dev.bloodsim.bloodpulse"
    };

    fn item(key: &str, label: &str, danger: bool, on_click: impl Fn(&mut AppState) + 'static) -> El {
        row()
            .key(key.to_string())
            .w_full()
            .h(28.0)
            .px(10.0)
            .radius(6.0)
            .items_center()
            .hover(if danger { PAL.red_tint } else { PAL.bg_hover })
            .hit()
            .on_press(on_click)
            .child(text(label.to_string()).font(TY_SMALL).color(if danger { PAL.red } else { PAL.ink }))
    }

    let mut menu = col()
        .key("pop-more-menu")
        .anchored_fit("top-more", Side::Bottom, Align::End, 6.0)
        .w(218.0)
        .padding(6.0)
        .gap(2.0)
        .hit()
        .on_press(|_: &mut AppState| {})
        .child(item("m-settings", "Launch iOS Settings", false, |st| {
            st.launch_app("com.apple.Preferences", "Settings")
        }))
        .child(item("m-safari", "Launch Safari", false, |st| {
            st.launch_app("com.apple.mobilesafari", "Safari")
        }))
        .child(item("m-bloodpulse", "Launch BloodPulse", false, move |st| {
            st.launch_app(bp_bundle, "BloodPulse")
        }));

    if sim_bridge::is_macos_backend() {
        menu = menu.child(item("m-simapp", "Open in Simulator.app", false, |st| {
            st.open_in_simulator_app();
        }));
    }

    menu = menu
        .child(el().w_full().h(1.0).my(3.0).fill(PAL.border))
        .child(item(
            "m-pause",
            if paused { "Resume Device (SIGCONT)" } else { "Freeze Device (SIGSTOP)" },
            false,
            move |st| st.device_lifecycle(&slug_pause, if paused { "resume" } else { "pause" }),
        ))
        .child(item("m-delete", "Delete Device Container", true, move |st| {
            st.delete_device_by_name(&slug_del);
        }));

    let card = obsidian_modal(menu, 10.0);

    Some(
        el().key("pop-more-backdrop")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .hit()
            .on_press(|st: &mut AppState| st.more_menu_open = false)
            .child(card),
    )
}

fn develop_page(s: &AppState, k: &Kit) -> El {
    let dev_label = s
        .current_device()
        .map(|d| format!("{} ({})", d.model, d.name))
        .unwrap_or_else(|| "bloodapple".into());
    let rt_short = s
        .current_device()
        .map(|d| sim_bridge::short_runtime_label(&d.runtime))
        .unwrap_or_else(|| "iOS".into());
    let bp_bundle = if sim_bridge::is_macos_backend() {
        "dev.bloodsim.live"
    } else {
        "dev.bloodsim.bloodpulse"
    };
    let dev_title = if sim_bridge::is_macos_backend() {
        "Develop · Native macOS SwiftUI Studio"
    } else {
        "Develop · Zero-Xcode ARM64 SwiftUI Studio"
    };
    let dev_sub = if sim_bridge::is_macos_backend() {
        format!("Target device: {dev_label} · Native xcrun --sdk iphonesimulator swiftc + simctl install/launch")
    } else {
        format!("Target device: {dev_label} · 52-type SwiftUI SDK + live .dylib hot-reload")
    };
    let transport_tag = if sim_bridge::is_macos_backend() { "BMP" } else { "SFBR" };

    col()
        .key("page-develop")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(PAL.bg_stage)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(24.0)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    col()
                        .gap(3.0)
                        .child(text(dev_title).font(TY_PAGE_TITLE).color(PAL.ink))
                        .child(text(dev_sub).font(TY_SMALL).color(PAL.ink_2)),
                )
                .child(
                    row()
                        .key("btn-hot-reload")
                        .h(34.0)
                        .px(16.0)
                        .radius(8.0)
                        .center()
                        .gap(6.0)
                        .fill(PAL.blue)
                        .hover(rgb(59, 130, 246))
                        .press_scale(0.97)
                        .hit()
                        .on_press(|st: &mut AppState| st.run_swift_hot_reload())
                        .child(icon(&IC_BOLT, 13.0).color(Color::WHITE))
                        .child(text("Compile & Hot-Reload to iOS").font(TY_UI_SEMI).color(Color::WHITE)),
                ),
        )
        .child(
            row()
                .w_full()
                .px(12.0)
                .py(8.0)
                .radius(8.0)
                .fill(PAL.bg_card)
                .border(1.0, PAL.border)
                .items_center()
                .justify_between()
                .child(text(s.reload_status.clone()).font(TY_MONO_TINY).color(PAL.green))
                .child(
                    row()
                        .gap(6.0)
                        .child(top_action_btn("dev-launch-bp", None, "Open BloodPulse", None, move |st| {
                            st.launch_app(bp_bundle, "BloodPulse")
                        }))
                        .child(top_action_btn("dev-launch-set", None, "Open Settings", None, |st| {
                            st.launch_app("com.apple.Preferences", "Settings")
                        })),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(18.0)
                .items_start()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .padding(14.0)
                        .radius(10.0)
                        .fill(PAL.bg_root)
                        .border(1.0, PAL.border_mid)
                        .gap(8.0)
                        .child(text("ContentView.swift").font(TY_MONO_TINY).color(PAL.ink_3))
                        .child(
                            TextArea::new(&s.reload_code)
                                .placeholder("Write SwiftUI code to compile & hot-reload…")
                                .width(None)
                                .auto_grow(22, 42)
                                .return_inserts_newline(true)
                                .on_edit(|st: &mut AppState| &mut st.reload_code)
                                .build(k)
                                .key("swift-reload-editor"),
                        ),
                )
                .child({
                    let live_preview = s
                        .current_device()
                        .and_then(|d| s.frames.get(&d.name))
                        .or_else(|| s.frames.values().next());
                    col()
                        .w(284.0)
                        .padding(12.0)
                        .radius(12.0)
                        .fill(PAL.bg_card)
                        .border(1.0, PAL.border_mid)
                        .items_center()
                        .gap(10.0)
                        .child(
                            row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .child(text(format!("Live {rt_short} Preview")).font(TY_SMALL_SEMI).color(PAL.ink))
                                .child(text(transport_tag).font(TY_MONO_TINY).color(PAL.green)),
                        )
                        .child(if let Some(frame) = live_preview {
                            col()
                                .padding(7.0)
                                .radius(36.0)
                                .fill(rgb(9, 9, 11))
                                .border(1.8, rgb(74, 74, 84))
                                .child(
                                    el().size(236.0, 512.0)
                                        .radius(30.0)
                                        .clip_rounded(30.0)
                                        .pixels_fit(&frame.pixels, SurfaceFit::Fill),
                                )
                        } else {
                            col()
                                .size(236.0, 512.0)
                                .radius(30.0)
                                .fill(rgb(12, 12, 15))
                                .border(1.0, PAL.border)
                                .center()
                                .child(text("Boot a device to preview live").font(TY_SMALL).color(PAL.ink_3))
                        })
                }),
        )
}

fn info_card_page(title: &str, subtitle: &str, rows: Vec<(&str, String)>) -> El {
    let mut cards = col().w_full().gap(10.0);
    for (k, v) in rows {
        cards = cards.child(
            row()
                .w_full()
                .px(16.0)
                .py(12.0)
                .radius(10.0)
                .fill(PAL.bg_card)
                .border(1.0, PAL.border)
                .items_center()
                .justify_between()
                .child(text(k.to_string()).font(TY_UI_SEMI).color(PAL.ink))
                .child(text(v).font(TY_MONO).color(PAL.ink_2)),
        );
    }
    col()
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(PAL.bg_stage)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(24.0)
        .gap(16.0)
        .child(
            col()
                .gap(3.0)
                .child(text(title.to_string()).font(TY_PAGE_TITLE).color(PAL.ink))
                .child(text(subtitle.to_string()).font(TY_SMALL).color(PAL.ink_2)),
        )
        .child(cards)
}

fn settings_page(s: &AppState) -> El {
    fn toggle_card(key: &str, title: &str, sub: &str, on: bool, on_click: impl Fn(&mut AppState) + 'static) -> El {
        row()
            .key(key.to_string())
            .w_full()
            .px(16.0)
            .py(12.0)
            .radius(10.0)
            .fill(PAL.bg_card)
            .border(1.0, PAL.border)
            .items_center()
            .justify_between()
            .hover(PAL.bg_hover)
            .hit()
            .on_press(on_click)
            .child(
                col()
                    .gap(2.0)
                    .child(text(title.to_string()).font(TY_UI_SEMI).color(PAL.ink))
                    .child(text(sub.to_string()).font(TY_SMALL).color(PAL.ink_3)),
            )
            .child(
                row()
                    .px(10.0)
                    .py(4.0)
                    .radius(6.0)
                    .fill(if on { PAL.green_tint } else { PAL.bg_card_hi })
                    .border(1.0, if on { PAL.green_border } else { PAL.border })
                    .child(text(if on { "Enabled" } else { "Off" }).font(TY_SMALL_SEMI).color(if on { PAL.green } else { PAL.ink_2 })),
            )
    }

    let stream_title = if sim_bridge::is_macos_backend() {
        "Live CoreSimulator BMP Frame Streaming"
    } else {
        "Live SFBR Shared-Memory Streaming"
    };
    let stream_sub = if sim_bridge::is_macos_backend() {
        "Stream uncompressed BMP frames via xcrun simctl io screenshot directly into Metal Rune Pixels."
    } else {
        "Poll Apple IOSurface SFBR ring directly into GPU Rune Pixels at ~26-30 FPS."
    };

    col()
        .key("page-settings")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(PAL.bg_stage)
        .padding(24.0)
        .gap(14.0)
        .child(text("Studio Settings").font(TY_PAGE_TITLE).color(PAL.ink))
        .child(toggle_card(
            "set-autostream",
            stream_title,
            stream_sub,
            s.auto_stream,
            |st| st.auto_stream = !st.auto_stream,
        ))
        .child(toggle_card(
            "set-stream-res",
            "Native 1:1 Retina Framebuffer Resolution",
            "Disable 2x downscale for full pixel-exact Retina capture (uses slightly more frame bandwidth).",
            s.stream_div == 1,
            |st| st.stream_div = if st.stream_div == 1 { 2 } else { 1 },
        ))
        .child(toggle_card(
            "set-badges",
            "Show Hardware Chassis Telemetry Caption",
            "Display model name, chassis profile, and frame blit latency below the phone.",
            s.show_chassis_badges,
            |st| st.show_chassis_badges = !st.show_chassis_badges,
        ))
}

fn toast_stack(s: &AppState) -> El {
    let mut stack = col()
        .key("toast-stack")
        .absolute(244.0, 62.0)
        .gap(8.0);
    for t in &s.toasts {
        let tid = t.id;
        let mut inner = col()
            .gap(2.0)
            .child(text(t.title.clone()).font(TY_SMALL_SEMI).color(PAL.ink));
        if let Some(ref d) = t.detail {
            inner = inner.child(text(d.clone()).font(TY_TINY).color(PAL.ink_2));
        }
        stack = stack.child(
            obsidian_modal(
                row()
                    .w(300.0)
                    .px(12.0)
                    .py(9.0)
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .child(inner.grow(1.0).min_w(0.0))
                    .child(
                        row()
                            .size(20.0, 20.0)
                            .radius(5.0)
                            .center()
                            .hover(PAL.bg_hover)
                            .hit()
                            .on_press(move |st: &mut AppState| st.dismiss_toast(tid))
                            .child(icon(&IC_CLOSE, 11.0).color(PAL.ink_3)),
                    ),
                9.0,
            ),
        );
    }
    stack
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k: Kit = studio_kit();
    let titlebar_inset = cx.titlebar_inset();

    let center_stage = match s.active_page {
        ActivePage::Devices => row()
            .key("devices-stage-workspace")
            .grow(1.0)
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .child(
                row()
                    .key("phone-center-stage")
                    .grow(1.0)
                    .h_full()
                    .min_w(0.0)
                    .min_h(0.0)
                    .fill(PAL.bg_stage)
                    .center()
                    .gap(18.0)
                    .child(phone_stage_chassis(s))
                    .child(hardware_rail(s)),
            )
            .child(right_inspector(s)),
        ActivePage::FleetGrid => fleet_grid_view(s),
        ActivePage::Develop => develop_page(s, &k),
        ActivePage::Versions => {
            if sim_bridge::is_macos_backend() {
                let mut rt_list: Vec<String> = s
                    .devices
                    .iter()
                    .map(|d| sim_bridge::short_runtime_label(&d.runtime))
                    .collect();
                rt_list.sort();
                rt_list.dedup();
                let summary = if rt_list.is_empty() {
                    "Install iOS Simulator Runtime in Xcode -> Settings -> Components".to_string()
                } else {
                    rt_list.join(" · ")
                };
                info_card_page(
                    "Apple CoreSimulator Runtimes (macOS)",
                    "Native Apple simulator runtimes managed by Xcode and CoreSimulator.",
                    vec![
                        ("Installed Runtimes", summary),
                        ("Available Device Profiles", format!("{} official models from xcrun simctl", s.catalog.len())),
                        ("Configured Simulators", format!("{} CoreSimulator devices ({} booted)", s.devices.len(), s.running_count())),
                        ("Install More Runtimes", "Xcode -> Settings -> Components (or xcodebuild -downloadPlatform iOS)".into()),
                    ],
                )
            } else {
                info_card_page(
                    "Apple Simulator Runtimes",
                    "Installed real Apple .simruntime images shared across all configured devices.",
                    vec![
                        ("iOS 27.2 (24B8117 · arm64)", "Installed · Active on 7 devices (iPhone 13–18 & iPad Pro)".into()),
                        (
                            "iOS 27.2 Duo (24B91016s · iPhone19,4 / V68)",
                            if s.duo_runtime_installed {
                                "Installed · Ready to boot iPhone Duo".into()
                            } else {
                                "Dedicated Apple iPhone Duo build · x86sim runtime fetch 24B91016s (8.3 GB)".into()
                            },
                        ),
                        ("watchOS / tvOS / visionOS", "Catalog listed (85 models) · Optional runtime download".into()),
                        ("Zero-Copy Storage Model", "18 MB per device container via fuse-overlayfs".into()),
                    ],
                )
            }
        }
        ActivePage::PreTranslate => {
            if sim_bridge::is_macos_backend() {
                info_card_page(
                    "Native Apple Silicon / CoreSimulator Execution",
                    "On macOS, iOS Simulator binaries run natively on your host CPU and Apple Metal — zero AOT binary translation needed.",
                    vec![
                        ("Active Device", s.selected_device.clone()),
                        ("Execution Mode", "Native host execution (CoreSimulator + Apple Metal)".into()),
                        ("AOT Translation Overhead", "0 MB · 0% (Native Mach-O execution)".into()),
                        ("SwiftUI Compiler", "xcrun --sdk iphonesimulator swiftc".into()),
                    ],
                )
            } else {
                info_card_page(
                    "ARM64 -> x86_64 AOT Pre-Translation",
                    "Native instruction translation cache accelerating Apple iOS 27.2 Mach-O binaries on Linux.",
                    vec![
                        ("Active Device", s.selected_device.clone()),
                        ("AOT Modules Current", format!("{} / {}", s.telemetry.aot_current, s.telemetry.aot_total)),
                        ("Translated Code Cache", format!("{} MB", s.telemetry.aot_code_mb)),
                        ("Hot Basic Blocks", format!("{}", s.telemetry.aot_hot_blocks)),
                        ("Optimization Preset", "minimal + keyboard on (lowest boot latency)".into()),
                    ],
                )
            }
        }
        ActivePage::Setup => {
            if sim_bridge::is_macos_backend() {
                info_card_page(
                    "Environment & Native Metal GPU Diagnostics",
                    "Zero-Electron, zero-WebView native Rust Rune Metal studio connected directly to Apple CoreSimulator.",
                    vec![
                        ("UI Framework", "anomalyco/rune + rune-kit (Rust 2024 · Apple Metal · #![forbid(unsafe_code)])".into()),
                        ("Simulator Backend", "Native Apple CoreSimulator via xcrun simctl".into()),
                        ("Framebuffer Path", "Uncompressed BMP stream (simctl io screenshot --type=bmp) -> rune::Pixels".into()),
                        ("Touch / HID Path", "Optional idb companion (brew tap facebook/fb && brew install idb-companion)".into()),
                        ("Discovered Simulators", format!("{} Apple CoreSimulator devices", s.devices.len())),
                    ],
                )
            } else {
                info_card_page(
                    "Environment & Native GPU Diagnostics",
                    "Zero-Electron, zero-WebView native Rust Rune GPU studio connected directly to Linux kernel/Unix sockets.",
                    vec![
                        ("UI Framework", "anomalyco/rune + rune-kit (Rust 2024 · #![forbid(unsafe_code)])".into()),
                        ("Core Blood Engine", "BloodSim v1.1.0 (0 std.Unsafe · 0 extern \"C\" · 109 tests)".into()),
                        ("Framebuffer Path", "Direct seqlock SFBR ring -> single-pass BGRA->RGBA -> rune::Pixels".into()),
                        ("Input Path", "Direct UnixStream SIMHID IndigoHID (touch/drag/buttons/keys)".into()),
                        ("Configured Real Devices", format!("{} real Apple iOS 27.2 devices", s.devices.len())),
                    ],
                )
            }
        }
        ActivePage::Settings => settings_page(s),
    };

    let right_shell = col()
        .key("right-workspace-shell")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .child(top_chrome_bar(s))
        .child(center_stage);

    let mut root = el()
        .key("bloodsim-rune-root")
        .w_full()
        .h_full()
        .fill(PAL.bg_root)
        .child(
            row()
                .key("studio-main-row")
                .w_full()
                .h_full()
                .child(left_sidebar(s, titlebar_inset))
                .child(right_shell),
        );

    if let Some(pop) = more_popover(s) {
        root = root.child(pop);
    }
    if let Some(modal) = add_device_modal(s, &k) {
        root = root.child(modal);
    }
    if !s.toasts.is_empty() {
        root = root.child(toast_stack(s));
    }

    root
}
