//! 324px Right Studio Inspector matching x86Sim 1:1 in Native GPU Rune:
//! - Live Memory / CPU / Up for cards + GPU helper sub-row (`mtlvk` + Vulkan driver)
//! - Screen / Processes / Buffers metadata rows
//! - Collapsible INSPECT drawers (Logs, Network, Accessibility, Web Inspector, Performance open by default)
//! - Collapsible DEVICE drawers (Features, GPU, Simulate, Limits, Advanced, Pair)

use rune::{Color, El, ScrollSpec, col, el, icon, row, text};

use crate::sim_bridge;
use crate::state::{AppState, format_mem_mb, format_uptime};
use crate::theme::{
    IC_CHEV_DOWN, IC_CHEV_RIGHT, PAL, TY_METRIC, TY_MONO_TINY, TY_SMALL, TY_TINY,
    TY_UI, TY_UI_SEMI, rgba,
};

fn metric_card(label: &str, value: String, accent: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .px(10.0)
        .py(9.0)
        .radius(8.0)
        .gap(3.0)
        .fill(PAL.bg_card)
        .border(1.0, PAL.border)
        .child(text(label.to_string()).font(TY_TINY).color(PAL.ink_3))
        .child(text(value).font(TY_METRIC).color(accent).truncate())
}

fn kv_row(label: &str, value: String) -> El {
    row()
        .w_full()
        .py(3.0)
        .items_center()
        .justify_between()
        .gap(8.0)
        .child(text(label.to_string()).font(TY_SMALL).color(PAL.ink_3))
        .child(text(value).font(TY_MONO_TINY).color(PAL.ink_2).truncate())
}

fn section_heading(title: &str) -> El {
    row()
        .w_full()
        .pt(12.0)
        .pb(4.0)
        .child(text(title.to_string()).font(TY_TINY).color(PAL.ink_3))
}

fn accordion_header(
    key: &str,
    label: &str,
    badge: Option<String>,
    open: bool,
    on_toggle: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut r = row()
        .key(key.to_string())
        .w_full()
        .h(32.0)
        .px(8.0)
        .radius(7.0)
        .items_center()
        .justify_between()
        .fill(if open { PAL.bg_card } else { Color::TRANSPARENT })
        .hover(PAL.bg_hover)
        .hit()
        .on_press(on_toggle)
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(icon(if open { &IC_CHEV_DOWN } else { &IC_CHEV_RIGHT }, 12.0).color(PAL.ink_3))
                .child(
                    text(label.to_string())
                        .font(if open { TY_UI_SEMI } else { TY_UI })
                        .color(if open { PAL.ink } else { PAL.ink_2 }),
                ),
        );
    if let Some(b) = badge {
        r = r.child(text(b).font(TY_MONO_TINY).color(PAL.ink_3));
    }
    r
}

fn mini_action_btn(key: &str, label: &str, on_click: impl Fn(&mut AppState) + 'static) -> El {
    row()
        .key(key.to_string())
        .h(25.0)
        .px(9.0)
        .radius(6.0)
        .center()
        .fill(PAL.bg_btn)
        .border(1.0, PAL.border_mid)
        .hover(PAL.bg_hover)
        .press_scale(0.96)
        .hit()
        .on_press(on_click)
        .child(text(label.to_string()).font(TY_TINY).color(PAL.ink_2))
}

/// Monochrome silver per-process RAM & CPU bars matching x86Sim Performance drawer 1:1.
fn performance_body(s: &AppState) -> El {
    let mut body = col()
        .key("insp-perf-body")
        .w_full()
        .px(8.0)
        .pt(6.0)
        .pb(10.0)
        .gap(8.0);

    body = body.child(
        row()
            .w_full()
            .gap(6.0)
            .child(
                mini_action_btn("btn-profile-5s", "Profile 5 s", |st: &mut AppState| {
                    st.refresh_telemetry_now(true);
                    let msg = if sim_bridge::is_macos_backend() {
                        "Sampled live CoreSimulator process telemetry"
                    } else {
                        "Sampled live /proc & AOT telemetry"
                    };
                    st.push_toast(msg, None);
                })
                .grow(1.0),
            )
            .child(
                mini_action_btn("btn-screen-updates", "Screen updates", |st: &mut AppState| {
                    st.stream_div = if st.stream_div == 2 { 1 } else { 2 };
                    let q = if st.stream_div == 1 { "Native 1:1" } else { "Fast 2x" };
                    let kind = if sim_bridge::is_macos_backend() { "CoreSim BMP" } else { "SFBR" };
                    st.push_toast(format!("{kind} stream quality -> {q}"), None);
                })
                .grow(1.0),
            ),
    );

    if s.telemetry.processes.is_empty() {
        return body.child(
            col()
                .w_full()
                .gap(2.0)
                .child(text("Device is stopped.").font(TY_SMALL).color(PAL.ink_2))
                .child(text("Boot to inspect live iOS guest processes.").font(TY_SMALL).color(PAL.ink_3)),
        );
    }

    let max_rss = s.telemetry.max_rss_mb.max(1.0);
    let mut rows = col().w_full().gap(5.0);
    for proc in s.telemetry.processes.iter().take(12) {
        let frac = ((proc.rss_mb / max_rss) as f32).clamp(0.04, 1.0);
        let bar_w = (frac * 276.0).round();
        rows = rows.child(
            col()
                .w_full()
                .gap(2.0)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(6.0)
                        .child(text(proc.name.clone()).font(TY_SMALL).color(PAL.ink).truncate())
                        .child(
                            text(format!("{} · {:.1}%", format_mem_mb(proc.rss_mb), proc.cpu_pct))
                                .font(TY_MONO_TINY)
                                .color(PAL.ink_2),
                        ),
                )
                .child(
                    el().w_full()
                        .h(4.0)
                        .radius(2.0)
                        .fill(PAL.bar_bg)
                        .child(el().size(bar_w, 4.0).radius(2.0).fill(PAL.bar_fg)),
                ),
        );
    }

    body.child(rows)
}

fn logs_body(s: &AppState) -> El {
    let mut body = col().w_full().px(8.0).py(6.0).gap(4.0);
    if s.telemetry.logs.is_empty() {
        let empty = if sim_bridge::is_macos_backend() {
            "No recent CoreSimulator system.log entries yet."
        } else {
            "No recent iOS or mtlvk logs yet."
        };
        return body.child(text(empty).font(TY_SMALL).color(PAL.ink_3));
    }
    for line in s.telemetry.logs.iter().rev().take(10) {
        body = body.child(text(line.clone()).font(TY_MONO_TINY).color(PAL.ink_2).truncate());
    }
    body
}

fn network_body(s: &AppState) -> El {
    let frame_info = s
        .current_device()
        .and_then(|d| s.frames.get(&d.name))
        .map(|f| format!("seq #{} · {}×{} ({:.1} ms)", f.seq, f.out_w, f.out_h, f.blit_ms))
        .unwrap_or_else(|| "Idle".to_string());
    if sim_bridge::is_macos_backend() {
        return col()
            .w_full()
            .px(8.0)
            .py(6.0)
            .gap(4.0)
            .child(kv_row("CoreSim BMP", frame_info))
            .child(kv_row("Transport", "xcrun simctl io screenshot --type=bmp".into()))
            .child(kv_row("HID Touch", "idb IndigoHID / Simulator.app".into()));
    }
    col()
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(4.0)
        .child(kv_row("SFBR Ring", frame_info))
        .child(kv_row("Submits", format!("{}", s.telemetry.sfbr_submits)))
        .child(kv_row("Copied", format!("{}", s.telemetry.sfbr_copied)))
        .child(kv_row("SIMHID", "Unix socket · direct IndigoHID".into()))
}

fn accessibility_body(s: &AppState) -> El {
    let mut body = col().w_full().px(8.0).py(6.0).gap(6.0);
    let btn_label = if sim_bridge::is_macos_backend() { "Read AX Tree" } else { "Read SIMAX Tree" };
    body = body.child(
        row()
            .w_full()
            .gap(6.0)
            .child(
                mini_action_btn("btn-ax-refresh", btn_label, |st: &mut AppState| {
                    st.refresh_ax_tree();
                })
                .grow(1.0),
            )
            .child(
                mini_action_btn(
                    "btn-ax-toggle",
                    if s.ax_overlay_on { "Overlay: ON" } else { "Overlay: OFF" },
                    |st: &mut AppState| st.toggle_ax_overlay(),
                )
                .grow(1.0),
            ),
    );

    if s.ax_nodes.is_empty() {
        let hint = if sim_bridge::is_macos_backend() {
            "Click 'Read AX Tree' to inspect live UIKit / SwiftUI elements via idb ui describe-all."
        } else {
            "Click 'Read SIMAX Tree' to query live UIKit / SwiftUI elements directly via Unix socket."
        };
        body = body.child(text(hint).font(TY_SMALL).color(PAL.ink_3));
    } else {
        for n in s.ax_nodes.iter().take(10) {
            let lbl = if n.label.is_empty() { n.role.clone() } else { n.label.clone() };
            body = body.child(
                row()
                    .w_full()
                    .justify_between()
                    .gap(6.0)
                    .child(text(format!("{} {}", n.ref_id, lbl)).font(TY_MONO_TINY).color(PAL.ink_2).truncate())
                    .child(text(n.role.clone()).font(TY_TINY).color(PAL.ink_3)),
            );
        }
    }
    body
}

fn features_body(s: &AppState) -> El {
    let mut body = col().w_full().px(8.0).py(6.0).gap(5.0);
    if s.telemetry.features.is_empty() {
        let fallback = if sim_bridge::is_macos_backend() {
            "Native CoreSimulator · Apple Metal"
        } else {
            "features.json preset: minimal + keyboard"
        };
        return body.child(text(fallback).font(TY_SMALL).color(PAL.ink_3));
    }
    for (name, on) in s.telemetry.features.iter().take(12) {
        let fname = name.clone();
        let next = !*on;
        body = body.child(
            row()
                .key(format!("feat-{name}"))
                .w_full()
                .h(24.0)
                .px(6.0)
                .radius(5.0)
                .items_center()
                .justify_between()
                .hover(PAL.bg_hover)
                .hit()
                .on_press(move |st: &mut AppState| st.toggle_feature(&fname, next))
                .child(text(name.clone()).font(TY_SMALL).color(PAL.ink_2))
                .child(
                    row()
                        .px(6.0)
                        .py(1.0)
                        .radius(4.0)
                        .fill(if *on { PAL.green_tint } else { PAL.bg_card_hi })
                        .child(
                            text(if *on { "ON" } else { "OFF" })
                                .font(TY_TINY)
                                .color(if *on { PAL.green } else { PAL.ink_3 }),
                        ),
                ),
        );
    }
    body
}

fn gpu_body(s: &AppState) -> El {
    let g = &s.telemetry.gpu;
    if sim_bridge::is_macos_backend() {
        return col()
            .w_full()
            .px(8.0)
            .py(6.0)
            .gap(4.0)
            .child(kv_row("Renderer", "Apple Metal (Native)".into()))
            .child(kv_row("Studio UI", "anomalyco/rune Metal GPU".into()))
            .child(kv_row("Simulator", "CoreSimulator Metal Guest".into()));
    }
    col()
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(4.0)
        .child(kv_row("Renderer", if g.name.is_empty() { "llvmpipe".into() } else { g.name.clone() }))
        .child(kv_row("mtlvk PID", if g.pid > 0 { format!("{}", g.pid) } else { "—".into() }))
        .child(kv_row("Helper RSS", format_mem_mb(g.rss_mb)))
        .child(kv_row("Direct Buffers", format!("{}", g.direct_buffers)))
        .child(kv_row("Textures", format!("{} / {}", g.texture_used, g.texture_max.max(65535))))
        .child(kv_row("Samplers", format!("{} / {}", g.sampler_used, g.sampler_max.max(3999))))
}

fn simulate_body() -> El {
    col()
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(6.0)
        .child(text("GPS Location Presets").font(TY_TINY).color(PAL.ink_3))
        .child(
            row()
                .w_full()
                .gap(5.0)
                .child(mini_action_btn("gps-sf", "San Francisco", |st| st.set_location(37.7749, -122.4194, "San Francisco")).grow(1.0))
                .child(mini_action_btn("gps-ap", "Apple Park", |st| st.set_location(37.3346, -122.0090, "Apple Park")).grow(1.0)),
        )
        .child(
            row()
                .w_full()
                .gap(5.0)
                .child(mini_action_btn("gps-tyo", "Tokyo", |st| st.set_location(35.6762, 139.6503, "Tokyo")).grow(1.0))
                .child(mini_action_btn("gps-ldn", "London", |st| st.set_location(51.5072, -0.1276, "London")).grow(1.0)),
        )
        .child(text("Hardware & Quick Apps").font(TY_TINY).color(PAL.ink_3))
        .child(
            row()
                .w_full()
                .gap(5.0)
                .child(mini_action_btn("sim-shake", "Shake", |st| st.send_shake()).grow(1.0))
                .child(mini_action_btn("sim-theme", "Dark / Light", |st| st.toggle_appearance()).grow(1.0)),
        )
        .child(
            row()
                .w_full()
                .gap(5.0)
                .child(mini_action_btn("sim-app-settings", "Settings", |st| st.launch_app("com.apple.Preferences", "Settings")).grow(1.0))
                .child(mini_action_btn("sim-app-safari", "Safari", |st| st.launch_app("com.apple.mobilesafari", "Safari")).grow(1.0)),
        )
}

fn limits_body(s: &AppState) -> El {
    let gauge = |label: &str, used: u64, max: u64| {
        let m = max.max(1);
        let pct = ((used as f32) / (m as f32)).clamp(0.0, 1.0);
        let col_bar = if pct > 0.85 { PAL.red } else if pct > 0.65 { PAL.amber } else { PAL.green };
        col()
            .w_full()
            .gap(3.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(text(label.to_string()).font(TY_SMALL).color(PAL.ink_2))
                    .child(text(format!("{used} / {m} FDs")).font(TY_MONO_TINY).color(PAL.ink_3)),
            )
            .child(
                el().w_full()
                    .h(4.0)
                    .radius(2.0)
                    .fill(PAL.bar_bg)
                    .child(el().size((pct * 276.0).max(4.0), 4.0).radius(2.0).fill(col_bar)),
            )
    };

    col()
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(8.0)
        .child(gauge("fuse-overlayfs FDs", s.telemetry.fuse_used_fds, s.telemetry.fuse_max_fds.max(1024)))
        .child(gauge("darlingserver FDs", s.telemetry.darling_used_fds, s.telemetry.darling_max_fds.max(4096)))
}

fn advanced_body(s: &AppState) -> El {
    if sim_bridge::is_macos_backend() {
        let udid = s
            .current_device()
            .map(|d| d.udid.clone())
            .unwrap_or_else(|| "—".into());
        return col()
            .w_full()
            .px(8.0)
            .py(6.0)
            .gap(6.0)
            .child(kv_row("UDID", udid))
            .child(kv_row("Execution", "Native ARM64 / CoreSimulator".into()))
            .child(mini_action_btn("btn-open-simapp", "Open in Simulator.app", |st| {
                st.open_in_simulator_app();
            }));
    }
    col()
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(6.0)
        .child(kv_row("AOT Modules", format!("{} / {}", s.telemetry.aot_current, s.telemetry.aot_total)))
        .child(kv_row("AOT Image", format!("{} MB", s.telemetry.aot_code_mb)))
        .child(kv_row("Hot Blocks", format!("{}", s.telemetry.aot_hot_blocks)))
        .child(mini_action_btn("btn-refresh-aot", "Query AOT Cache Status", |st| {
            st.refresh_telemetry_now(true);
        }))
}

fn pair_body(s: &AppState) -> El {
    let dev = s.selected_device.clone();
    if sim_bridge::is_macos_backend() {
        let udid = s
            .current_device()
            .map(|d| d.udid.clone())
            .filter(|u| !u.is_empty())
            .unwrap_or(dev);
        return col()
            .w_full()
            .px(8.0)
            .py(6.0)
            .gap(6.0)
            .child(text("xcrun simctl list devices").font(TY_MONO_TINY).color(PAL.ink_2))
            .child(
                text(format!("xcrun simctl boot {udid}"))
                    .font(TY_MONO_TINY)
                    .color(PAL.ink_3)
                    .truncate(),
            );
    }
    col()
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(6.0)
        .child(
            text(format!("bloodsim apple status {dev}"))
                .font(TY_MONO_TINY)
                .color(PAL.ink_2),
        )
        .child(
            text(format!("x86sim mcp --device {dev}"))
                .font(TY_MONO_TINY)
                .color(PAL.ink_3),
        )
}

/// Complete 324px Right Studio Inspector matching x86Sim 1:1.
pub fn right_inspector(s: &AppState) -> El {
    let t = &s.telemetry;
    let dev_opt = s.current_device();

    let mem_str = if t.running { format_mem_mb(t.total_rss_mb) } else { "—".to_string() };
    let cpu_str = if t.running { format!("{:.1}%", t.total_cpu_pct) } else { "—".to_string() };
    let up_str = if t.running { format_uptime(t.uptime_sec) } else { "Stopped".to_string() };

    let gpu_line = if sim_bridge::is_macos_backend() {
        if t.running {
            "Apple Metal · Native CoreSimulator GPU".to_string()
        } else {
            let rt = dev_opt
                .map(|d| sim_bridge::short_runtime_label(&d.runtime))
                .unwrap_or_else(|| "CoreSimulator".into());
            format!("CoreSimulator shutdown ({rt} · ready to boot)")
        }
    } else if t.gpu.found && t.running {
        let gname = if t.gpu.name.is_empty() { "llvmpipe (LLVM)" } else { &t.gpu.name };
        format!("+ {} GPU helper · {gname}", format_mem_mb(t.gpu.rss_mb))
    } else if t.running {
        "GPU helper · Vulkan / llvmpipe bridge".to_string()
    } else {
        "Container idle on disk (18 MB · shared iOS 27.2)".to_string()
    };

    let screen_str = dev_opt
        .map(|d| {
            if d.chassis == crate::sim_bridge::ChassisStyle::FoldableDuo {
                if s.duo_unfolded {
                    "2853×2007 @3x (951×669pt) · Inner".to_string()
                } else {
                    "1398×2034 @3x (466×678pt) · Cover".to_string()
                }
            } else {
                let (pw, ph) = d.pt_dims();
                format!("{}×{} @{}x ({pw}×{ph}pt)", d.width, d.height, d.scale)
            }
        })
        .unwrap_or_else(|| "—".to_string());

    let proc_str = if t.running {
        format!("{} guest processes", t.process_count)
    } else {
        "Stopped".to_string()
    };

    let buf_str = if sim_bridge::is_macos_backend() {
        if t.running {
            "Apple Metal IOSurface · BMP stream".to_string()
        } else {
            "Idle".to_string()
        }
    } else if t.gpu.found && t.running {
        format!(
            "{} direct · tex {} · smp {}",
            t.gpu.direct_buffers, t.gpu.texture_used, t.gpu.sampler_used
        )
    } else {
        "0 direct".to_string()
    };

    let mut content = col()
        .w_full()
        .padding(14.0)
        .gap(6.0)
        .child(
            row()
                .w_full()
                .gap(7.0)
                .child(metric_card("Memory", mem_str, PAL.ink))
                .child(metric_card("CPU", cpu_str, PAL.ink))
                .child(metric_card("Up for", up_str, if t.running { PAL.green } else { PAL.ink_2 })),
        )
        .child(
            row()
                .w_full()
                .px(8.0)
                .py(5.0)
                .radius(6.0)
                .fill(rgba(255, 255, 255, 0.025))
                .border(1.0, PAL.border)
                .child(text(gpu_line).font(TY_MONO_TINY).color(PAL.ink_2).truncate()),
        )
        .child(
            col()
                .w_full()
                .py(6.0)
                .gap(2.0)
                .child(kv_row("Screen", screen_str))
                .child(kv_row("Processes", proc_str))
                .child(kv_row("Buffers", buf_str)),
        )
        .child(el().w_full().h(1.0).fill(PAL.border))
        .child(section_heading("INSPECT"))
        .child(accordion_header(
            "acc-logs",
            "Logs",
            Some(format!("{}", t.logs.len())),
            s.logs_open,
            |st| st.logs_open = !st.logs_open,
        ));

    if s.logs_open {
        content = content.child(logs_body(s));
    }

    content = content.child(accordion_header(
        "acc-network",
        "Network",
        None,
        s.net_open,
        |st| st.net_open = !st.net_open,
    ));
    if s.net_open {
        content = content.child(network_body(s));
    }

    content = content.child(accordion_header(
        "acc-ax",
        "Accessibility",
        if s.ax_nodes.is_empty() { None } else { Some(format!("{}", s.ax_nodes.len())) },
        s.ax_open,
        |st| {
            st.ax_open = !st.ax_open;
            if st.ax_open && st.ax_nodes.is_empty() {
                st.refresh_ax_tree();
            }
        },
    ));
    if s.ax_open {
        content = content.child(accessibility_body(s));
    }

    content = content.child(accordion_header(
        "acc-webinsp",
        "Web Inspector",
        None,
        s.webinsp_open,
        |st| st.webinsp_open = !st.webinsp_open,
    ));
    if s.webinsp_open {
        content = content.child(
            col()
                .w_full()
                .px(8.0)
                .py(6.0)
                .child(
                    text("WebKit remote inspector attaches when Safari or WKWebView is foregrounded.")
                        .font(TY_SMALL)
                        .color(PAL.ink_3),
                ),
        );
    }

    content = content.child(accordion_header(
        "acc-perf",
        "Performance",
        if t.running { Some(format!("{} procs", t.process_count)) } else { None },
        s.perf_open,
        |st| st.perf_open = !st.perf_open,
    ));
    if s.perf_open {
        content = content.child(performance_body(s));
    }

    content = content
        .child(el().w_full().h(1.0).fill(PAL.border))
        .child(section_heading("DEVICE"))
        .child(accordion_header(
            "acc-features",
            "Features",
            Some(format!("{}", t.features.len())),
            s.features_open,
            |st| st.features_open = !st.features_open,
        ));
    if s.features_open {
        content = content.child(features_body(s));
    }

    content = content.child(accordion_header(
        "acc-gpu",
        "GPU",
        if t.gpu.found { Some("mtlvk".into()) } else { None },
        s.gpu_open,
        |st| st.gpu_open = !st.gpu_open,
    ));
    if s.gpu_open {
        content = content.child(gpu_body(s));
    }

    content = content.child(accordion_header(
        "acc-sim",
        "Simulate",
        None,
        s.sim_open,
        |st| st.sim_open = !st.sim_open,
    ));
    if s.sim_open {
        content = content.child(simulate_body());
    }

    content = content.child(accordion_header(
        "acc-limits",
        "Limits",
        if t.fuse_max_fds > 0 {
            Some(format!("{}/{}", t.fuse_used_fds, t.fuse_max_fds))
        } else {
            None
        },
        s.limits_open,
        |st| st.limits_open = !st.limits_open,
    ));
    if s.limits_open {
        content = content.child(limits_body(s));
    }

    content = content.child(accordion_header(
        "acc-adv",
        "Advanced",
        None,
        s.adv_open,
        |st| {
            st.adv_open = !st.adv_open;
            if st.adv_open && st.telemetry.aot_total == 0 {
                st.refresh_telemetry_now(true);
            }
        },
    ));
    if s.adv_open {
        content = content.child(advanced_body(s));
    }

    content = content.child(accordion_header(
        "acc-pair",
        "Pair",
        None,
        s.pair_open,
        |st| st.pair_open = !st.pair_open,
    ));
    if s.pair_open {
        content = content.child(pair_body(s));
    }

    row()
        .key("right-inspector")
        .w(324.0)
        .h_full()
        .child(el().w(1.0).h_full().fill(PAL.border))
        .child(
            col()
                .w(323.0)
                .h_full()
                .min_h(0.0)
                .fill(PAL.bg_side)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(content),
        )
}
