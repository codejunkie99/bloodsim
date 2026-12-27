//! Authentic Per-Model Apple Hardware Chassis, Interactive Live SFBR Screen,
//! Multi-Phone Fleet Gallery Grid, and Full 85-Model "+ Add Phone / Device" Modal.

use rune::{Color, Drag, El, Phase, ScrollSpec, SurfaceFit, TextStyle, col, el, icon, row, text};
use rune_kit::{Kit, TextInput};

use crate::sim_bridge::{self, AppleDeviceInfo, ChassisStyle, DeviceCategory};
use crate::state::AppState;
use crate::theme::{
    IC_AX, IC_CAMERA, IC_CLOSE, IC_DOWNLOAD, IC_DUO, IC_HOME, IC_IPAD, IC_KEYBOARD, IC_LAYERS,
    IC_LOCK, IC_PAUSE, IC_PHONE, IC_PLAY, IC_PLUS, IC_ROT_L, IC_ROT_R, IC_STOP, IC_THEME,
    IC_TRASH, IC_VOL_DN, IC_VOL_UP, PAL, TY_MONO_TINY, TY_PAGE_TITLE, TY_SMALL, TY_SMALL_SEMI,
    TY_TINY, TY_TITLE, TY_UI_SEMI, obsidian_modal, rgb, rgba,
};

/// Computes the exact screen (width, height) in Rune points preserving real Apple pixel aspect
/// ratio and authentic physical scale differences across iPhone mini / SE / Duo / Pro / Pro Max / iPad!
fn compute_stage_screen_size(dev: &AppleDeviceInfo, rot: u32, duo_unfolded: bool) -> (f32, f32) {
    let landscape = rot % 180 == 90;
    let (base_w, base_h) = if dev.chassis == ChassisStyle::FoldableDuo && duo_unfolded {
        // Apple devicetype-iphone19,4.json primary-1 inner display: 2007x2853 nativeRotation 270 -> 2853x2007 landscape book
        (2853.0_f32, 2007.0_f32)
    } else {
        (dev.width.max(1) as f32, dev.height.max(1) as f32)
    };
    let (rw, rh) = if landscape { (base_h, base_w) } else { (base_w, base_h) };
    let aspect = rw / rh;

    let (max_w, max_h) = match dev.chassis {
        ChassisStyle::FoldableDuo => {
            if duo_unfolded {
                if landscape { (440.0, 624.0) } else { (612.0, 434.0) }
            } else if landscape {
                (556.0, 382.0)
            } else {
                (394.0, 574.0)
            }
        }
        ChassisStyle::TabletIPad => {
            if landscape {
                (630.0, 440.0)
            } else {
                (454.0, 650.0)
            }
        }
        ChassisStyle::ClassicHomeButton => {
            if landscape {
                (520.0, 300.0)
            } else {
                (304.0, 540.0)
            }
        }
        ChassisStyle::ClassicNotch => {
            // Compact mini silhouette vs Pro Max
            let is_mini = dev.model.to_ascii_lowercase().contains("mini");
            if landscape {
                if is_mini { (560.0, 270.0) } else { (610.0, 290.0) }
            } else if is_mini {
                (292.0, 632.0)
            } else {
                (312.0, 676.0)
            }
        }
        ChassisStyle::AirUltraThin => {
            if landscape {
                (635.0, 295.0)
            } else {
                (316.0, 686.0)
            }
        }
        _ => {
            let is_max = dev.model.to_ascii_lowercase().contains("max")
                || dev.model.to_ascii_lowercase().contains("plus");
            if landscape {
                if is_max { (660.0, 310.0) } else { (620.0, 292.0) }
            } else if is_max {
                (334.0, 724.0)
            } else {
                (318.0, 692.0)
            }
        }
    };

    let mut w = max_h * aspect;
    let mut h = max_h;
    if w > max_w {
        w = max_w;
        h = max_w / aspect;
    }
    (w.round(), h.round())
}

/// Interactive screen surface (live Apple SFBR Pixels + continuous SIMHID drag + SIMAX overlay,
/// or sleek standby view when stopped).
fn screen_surface(s: &AppState, dev: &AppleDeviceInfo, sw: f32, sh: f32, screen_radius: f32) -> El {
    let mut screen = el()
        .key(format!("live-screen-{}", dev.name))
        .size(sw, sh)
        .radius(screen_radius)
        .clip_rounded(screen_radius)
        .fill(rgb(6, 6, 8));

    if let Some(frame) = s.frames.get(&dev.name) {
        let surface = el()
            .key(format!("sfbr-pixels-{}", dev.name))
            .size(sw, sh)
            .pixels_fit(&frame.pixels, SurfaceFit::Fill)
            .hit()
            .on_drag(|st: &mut AppState, d: &mut Drag, _| {
                if d.w <= 1.0 || d.h <= 1.0 {
                    return;
                }
                let sx = (d.start_x / d.w).clamp(0.0, 1.0) as f64;
                let sy = (d.start_y / d.h).clamp(0.0, 1.0) as f64;
                let nx = (d.x / d.w).clamp(0.0, 1.0) as f64;
                let ny = (d.y / d.h).clamp(0.0, 1.0) as f64;
                let phase = match d.phase {
                    Phase::Down => "down",
                    Phase::Move => "move",
                    Phase::Up => "up",
                };
                st.send_touch_gesture(phase, sx, sy, nx, ny);
            });
        screen = screen.child(surface);

        // Optional live SIMAX green bounding boxes overlay
        if s.ax_overlay_on && !s.ax_nodes.is_empty() {
            let (pt_w, pt_h) = dev.pt_dims();
            let scale_x = sw / (pt_w.max(1) as f32);
            let scale_y = sh / (pt_h.max(1) as f32);
            let mut ax_layer = el()
                .key("simax-overlay-layer")
                .absolute(0.0, 0.0)
                .size(sw, sh);
            for node in s.ax_nodes.iter().take(48) {
                if node.w <= 1.0 || node.h <= 1.0 {
                    continue;
                }
                let bx = (node.x * scale_x).clamp(0.0, sw - 4.0);
                let by = (node.y * scale_y).clamp(0.0, sh - 4.0);
                let bw = (node.w * scale_x).clamp(6.0, sw - bx);
                let bh = (node.h * scale_y).clamp(6.0, sh - by);
                ax_layer = ax_layer.child(
                    el().absolute(bx, by)
                        .size(bw, bh)
                        .radius(4.0)
                        .fill(rgba(34, 197, 94, 0.12))
                        .border(1.0, rgba(34, 197, 94, 0.85))
                        .child(
                            row()
                                .absolute(2.0, 1.0)
                                .px(3.0)
                                .py(1.0)
                                .radius(3.0)
                                .fill(rgba(10, 12, 14, 0.85))
                                .child(text(node.ref_id.clone()).font(TY_MONO_TINY).color(PAL.green)),
                        ),
                );
            }
            screen = screen.child(ax_layer);
        }
    } else {
        // Real stopped device standby canvas inside its authentic hardware shell
        let dev_name = dev.name.clone();
        let is_duo = dev.chassis == ChassisStyle::FoldableDuo;
        let (pw, ph) = dev.pt_dims();
        let dev_ic = match dev.chassis {
            ChassisStyle::TabletIPad => &IC_IPAD,
            ChassisStyle::FoldableDuo => &IC_DUO,
            _ => &IC_PHONE,
        };

        let spec_line = if is_duo {
            if s.duo_unfolded {
                "Inner 2853 × 2007 @3x · 951 × 669 pt · A3447 / V68".to_string()
            } else {
                "Cover 1398 × 2034 @3x · 466 × 678 pt · A3447 / V68".to_string()
            }
        } else {
            format!("{} × {} @{}x · {} × {} pt", dev.width, dev.height, dev.scale, pw, ph)
        };

        let rt_short = sim_bridge::short_runtime_label(&dev.runtime);
        let rt_badge = if is_duo && !s.duo_runtime_installed {
            row()
                .px(8.0)
                .py(3.0)
                .radius(6.0)
                .fill(PAL.amber_tint)
                .border(1.0, rgba(245, 158, 11, 0.45))
                .child(text("iOS 27.2 · 24B91016s").font(TY_TINY).color(PAL.amber))
        } else {
            row()
                .px(8.0)
                .py(3.0)
                .radius(6.0)
                .fill(PAL.bg_card)
                .border(1.0, PAL.border)
                .child(text(format!("{rt_short} Ready")).font(TY_TINY).color(PAL.green))
        };

        let hint_col = if is_duo && !s.duo_runtime_installed {
            col()
                .items_center()
                .gap(2.0)
                .child(text("Real Apple iPhone19,4 (V68) profile provisioned on disk.").font(TY_SMALL).color(PAL.ink_3))
                .child(text("Apple ships iPhone Duo on iOS 27.2 build 24B91016s (8.3 GB).").font(TY_SMALL).color(PAL.ink_3))
        } else if sim_bridge::is_macos_backend() {
            col()
                .items_center()
                .gap(2.0)
                .child(text(format!("Native Apple CoreSimulator device ({rt_short}).")).font(TY_SMALL).color(PAL.ink_3))
                .child(text("Click below to boot and stream live Metal pixels.").font(TY_SMALL).color(PAL.ink_3))
        } else {
            col()
                .items_center()
                .gap(2.0)
                .child(text(format!("Real Apple {rt_short} container on disk.")).font(TY_SMALL).color(PAL.ink_3))
                .child(text("Click below to boot and stream live SFBR pixels.").font(TY_SMALL).color(PAL.ink_3))
        };

        let cta_btn = if is_duo && !s.duo_runtime_installed {
            row()
                .key("btn-fetch-duo-runtime")
                .mt(6.0)
                .h(34.0)
                .px(16.0)
                .radius(8.0)
                .center()
                .gap(7.0)
                .fill(PAL.blue)
                .hover(rgb(59, 130, 246))
                .press_scale(0.97)
                .hit()
                .on_press(|st: &mut AppState| st.fetch_duo_runtime())
                .child(icon(&IC_DOWNLOAD, 13.0).color(Color::WHITE))
                .child(text("Fetch iOS 27.2 Duo Runtime (24B91016s)").font(TY_UI_SEMI).color(Color::WHITE))
        } else {
            row()
                .key(format!("btn-boot-stage-{}", dev.name))
                .mt(6.0)
                .h(34.0)
                .px(18.0)
                .radius(8.0)
                .center()
                .gap(7.0)
                .fill(PAL.blue)
                .hover(rgb(59, 130, 246))
                .press_scale(0.97)
                .hit()
                .on_press(move |st: &mut AppState| st.device_lifecycle(&dev_name, "start"))
                .child(icon(&IC_PLAY, 13.0).color(Color::WHITE))
                .child(text(format!("Boot {}", dev.model)).font(TY_UI_SEMI).color(Color::WHITE))
        };

        let standby = col()
            .key(format!("standby-{}", dev.name))
            .size(sw, sh)
            .center()
            .px(24.0)
            .gap(11.0)
            .fill(rgb(13, 13, 16))
            .child(
                row()
                    .size(54.0, 54.0)
                    .radius(15.0)
                    .center()
                    .fill(PAL.bg_card)
                    .border(1.0, PAL.border_mid)
                    .child(icon(dev_ic, 24.0).color(PAL.blue_bright)),
            )
            .child(
                col()
                    .items_center()
                    .gap(4.0)
                    .child(text(dev.model.clone()).font(TY_PAGE_TITLE).color(PAL.ink))
                    .child(text(spec_line).font(TY_MONO_TINY).color(PAL.ink_2)),
            )
            .child(
                row()
                    .gap(6.0)
                    .child(
                        row()
                            .px(8.0)
                            .py(3.0)
                            .radius(6.0)
                            .fill(PAL.bg_card)
                            .border(1.0, PAL.border)
                            .child(text(dev.chassis.badge()).font(TY_TINY).color(PAL.ink_2)),
                    )
                    .child(rt_badge),
            )
            .child(hint_col)
            .child(cta_btn);
        screen = screen.child(standby);
    }

    // Authentic sensor cutouts & foldable center glass crease
    if s.rot % 180 == 0 {
        match dev.chassis {
            ChassisStyle::DynamicIsland | ChassisStyle::AirUltraThin => {
                let pill_w = if dev.chassis == ChassisStyle::AirUltraThin { 76.0 } else { 82.0 };
                screen = screen.child(
                    row()
                        .absolute((sw - pill_w) * 0.5, 11.0)
                        .size(pill_w, 22.0)
                        .radius(11.0)
                        .items_center()
                        .justify_end()
                        .pr(7.0)
                        .fill(rgb(4, 4, 5))
                        .border(0.5, rgba(255, 255, 255, 0.08))
                        .child(
                            el().size(7.0, 7.0)
                                .radius(3.5)
                                .fill(rgb(16, 22, 36))
                                .border(1.0, rgb(32, 42, 66)),
                        ),
                );
            }
            ChassisStyle::FoldableDuo => {
                if s.duo_unfolded {
                    // Subtle vertical center book-fold crease & pinhole camera on right half
                    screen = screen
                        .child(
                            el().absolute(sw * 0.5 - 1.5, 0.0)
                                .size(3.0, sh)
                                .fill(rgba(0, 0, 0, 0.42)),
                        )
                        .child(
                            el().absolute(sw * 0.5 + 0.5, 0.0)
                                .size(1.0, sh)
                                .fill(rgba(255, 255, 255, 0.07)),
                        )
                        .child(
                            el().absolute(sw * 0.75 - 4.0, 12.0)
                                .size(8.0, 8.0)
                                .radius(4.0)
                                .fill(rgb(10, 14, 24))
                                .border(1.0, rgb(36, 44, 68)),
                        );
                } else {
                    // Cover display Dynamic Island pill
                    let pill_w = 80.0;
                    screen = screen.child(
                        row()
                            .absolute((sw - pill_w) * 0.5, 11.0)
                            .size(pill_w, 22.0)
                            .radius(11.0)
                            .items_center()
                            .justify_end()
                            .pr(7.0)
                            .fill(rgb(4, 4, 5))
                            .border(0.5, rgba(255, 255, 255, 0.08))
                            .child(
                                el().size(7.0, 7.0)
                                    .radius(3.5)
                                    .fill(rgb(16, 22, 36))
                                    .border(1.0, rgb(32, 42, 66)),
                            ),
                    );
                }
            }
            ChassisStyle::ClassicNotch => {
                let nw = 112.0;
                screen = screen.child(
                    row()
                        .absolute((sw - nw) * 0.5, 0.0)
                        .size(nw, 21.0)
                        .radius(10.0)
                        .center()
                        .gap(8.0)
                        .fill(rgb(6, 6, 8))
                        .child(el().size(32.0, 3.0).radius(1.5).fill(rgb(36, 36, 42)))
                        .child(el().size(6.0, 6.0).radius(3.0).fill(rgb(20, 28, 46))),
                );
            }
            _ => {}
        }
    }

    screen
}

/// Renders the selected Apple device inside its authentic per-model hardware chassis
/// (iPhone 18 Pro Max / 17 Pro Titanium, iPhone Air Ultra-Thin, iPhone 13 mini Notch,
/// iPhone SE 3rd gen Touch ID Home Button, iPhone Duo Foldable Cover & Inner Book, iPad Pro 11" M5).
pub fn phone_stage_chassis(s: &AppState) -> El {
    let Some(dev) = s.current_device() else {
        return col()
            .center()
            .gap(8.0)
            .child(text("No Apple devices found").font(TY_TITLE).color(PAL.ink))
            .child(text("Click + Add Phone to create an iOS 27.2 device.").font(TY_SMALL).color(PAL.ink_3));
    };

    let (sw, sh) = compute_stage_screen_size(dev, s.rot, s.duo_unfolded);
    let chassis = dev.chassis;

    let (outer_r, screen_r, bezel_x, rim_col, shell_col) = match chassis {
        ChassisStyle::AirUltraThin => (44.0, 38.0, 7.0, rgb(92, 92, 104), rgb(10, 10, 12)),
        ChassisStyle::ClassicHomeButton => (36.0, 4.0, 11.0, rgb(68, 68, 76), rgb(11, 11, 13)),
        ChassisStyle::ClassicNotch => (42.0, 34.0, 9.0, rgb(62, 62, 70), rgb(9, 9, 11)),
        ChassisStyle::FoldableDuo => {
            if s.duo_unfolded {
                (28.0, 20.0, 11.0, rgb(94, 94, 108), rgb(10, 10, 12))
            } else {
                (34.0, 26.0, 9.0, rgb(94, 94, 108), rgb(10, 10, 12))
            }
        }
        ChassisStyle::TabletIPad => (24.0, 14.0, 14.0, rgb(86, 86, 98), rgb(12, 12, 14)),
        _ => (48.0, 39.0, 10.0, rgb(74, 74, 84), rgb(9, 9, 11)),
    };

    let screen = screen_surface(s, dev, sw, sh, screen_r);

    let body = match chassis {
        ChassisStyle::ClassicHomeButton => {
            // Authentic iPhone SE (3rd generation) forehead speaker + clickable Touch ID Home button chin!
            let forehead = row()
                .w(sw)
                .h(46.0)
                .center()
                .gap(10.0)
                .child(el().size(7.0, 7.0).radius(3.5).fill(rgb(26, 34, 52)).border(1.0, rgb(42, 50, 72)))
                .child(el().size(44.0, 4.0).radius(2.0).fill(rgb(36, 36, 42)));

            let chin = row()
                .w(sw)
                .h(54.0)
                .center()
                .child(
                    row()
                        .key("btn-touchid-home")
                        .size(38.0, 38.0)
                        .radius(19.0)
                        .center()
                        .fill(rgb(14, 14, 17))
                        .border(2.0, rgb(78, 78, 88))
                        .hover(rgb(26, 26, 32))
                        .press_scale(0.92)
                        .hit()
                        .on_press(|st: &mut AppState| st.send_button("home"))
                        .child(el().size(30.0, 30.0).radius(15.0).border(1.0, rgba(255, 255, 255, 0.08))),
                );

            col()
                .key("chassis-se")
                .px(bezel_x)
                .py(6.0)
                .radius(outer_r)
                .fill(shell_col)
                .border(2.0, rim_col)
                .shadow(22.0, 64.0, rgba(0, 0, 0, 0.78))
                .items_center()
                .child(forehead)
                .child(screen)
                .child(chin)
        }
        ChassisStyle::FoldableDuo => {
            if s.duo_unfolded {
                // Authentic unfolded iPhone Duo open-book dual-panel chassis with top/bottom titanium hinge bridges!
                let hinge_cap = || {
                    row()
                        .size(44.0, 5.0)
                        .radius(2.5)
                        .fill(rgb(82, 82, 94))
                        .border(1.0, rgb(120, 120, 134))
                };
                col()
                    .key("chassis-duo-unfolded")
                    .items_center()
                    .child(hinge_cap())
                    .child(
                        col()
                            .padding(bezel_x)
                            .radius(outer_r)
                            .fill(shell_col)
                            .border(2.0, rim_col)
                            .shadow(26.0, 72.0, rgba(0, 0, 0, 0.82))
                            .items_center()
                            .child(screen),
                    )
                    .child(hinge_cap())
            } else {
                // Authentic folded iPhone Duo cover display with brushed titanium left book-fold hinge spine!
                let spine_h = sh + bezel_x * 2.0 - 16.0;
                let hinge_spine = col()
                    .size(11.0, spine_h)
                    .mt(8.0)
                    .radius(5.0)
                    .fill(rgb(44, 44, 52))
                    .border(1.0, rgb(96, 96, 110))
                    .justify_between()
                    .items_center()
                    .py(18.0)
                    .child(el().size(5.0, 38.0).radius(2.5).fill(rgb(74, 74, 86)))
                    .child(el().size(2.0, 160.0).radius(1.0).fill(rgba(255, 255, 255, 0.14)))
                    .child(el().size(5.0, 38.0).radius(2.5).fill(rgb(74, 74, 86)));

                row()
                    .key("chassis-duo-folded")
                    .items_start()
                    .child(hinge_spine)
                    .child(
                        col()
                            .padding(bezel_x)
                            .radius(outer_r)
                            .fill(shell_col)
                            .border(2.0, rim_col)
                            .shadow(24.0, 68.0, rgba(0, 0, 0, 0.80))
                            .items_center()
                            .child(screen),
                    )
            }
        }
        ChassisStyle::TabletIPad => {
            // Sleek uniform iPad Pro aluminum slate bezel with front camera dot
            col()
                .key("chassis-ipad")
                .padding(bezel_x)
                .radius(outer_r)
                .fill(shell_col)
                .border(2.0, rim_col)
                .shadow(22.0, 64.0, rgba(0, 0, 0, 0.78))
                .items_center()
                .child(
                    el().absolute((sw + bezel_x * 2.0) * 0.5 - 3.0, 4.5)
                        .size(6.0, 6.0)
                        .radius(3.0)
                        .fill(rgb(28, 36, 54)),
                )
                .child(screen)
        }
        _ => {
            // Modern edge-to-edge titanium / aluminum iPhone chassis
            col()
                .key("chassis-iphone")
                .padding(bezel_x)
                .radius(outer_r)
                .fill(shell_col)
                .border(if chassis == ChassisStyle::AirUltraThin { 2.2 } else { 2.0 }, rim_col)
                .shadow(24.0, 68.0, rgba(0, 0, 0, 0.80))
                .items_center()
                .child(screen)
        }
    };

    // Subtle side hardware buttons (Volume / Action on left, Power / Touch ID on right)
    let left_buttons = if chassis == ChassisStyle::FoldableDuo && !s.duo_unfolded {
        // Left side is the titanium book-fold hinge spine
        el()
    } else {
        col()
            .gap(8.0)
            .mt(if chassis == ChassisStyle::TabletIPad || chassis == ChassisStyle::FoldableDuo {
                44.0
            } else {
                96.0
            })
            .child(el().size(3.0, 22.0).radius(1.5).fill(rgb(56, 56, 64)))
            .child(el().size(3.0, 42.0).radius(1.5).fill(rgb(56, 56, 64)))
            .child(el().size(3.0, 42.0).radius(1.5).fill(rgb(56, 56, 64)))
    };

    let right_button = col()
        .mt(if chassis == ChassisStyle::TabletIPad || chassis == ChassisStyle::FoldableDuo {
            54.0
        } else {
            132.0
        })
        .child(el().size(3.0, 58.0).radius(1.5).fill(rgb(56, 56, 64)));

    let chassis_with_buttons = row()
        .items_start()
        .child(left_buttons)
        .child(body)
        .child(right_button);

    let mut wrap = col()
        .key("stage-chassis-wrap")
        .items_center()
        .gap(12.0);

    // Live Fold / Unfold hardware toggle right above iPhone Duo!
    if chassis == ChassisStyle::FoldableDuo {
        let mode_pill = |key: &str, label: &str, active: bool, unfold: bool| {
            row()
                .key(key.to_string())
                .h(27.0)
                .px(12.0)
                .radius(7.0)
                .center()
                .fill(if active { PAL.blue_tint } else { Color::TRANSPARENT })
                .border(1.0, if active { PAL.blue_border } else { Color::TRANSPARENT })
                .hover(if active { PAL.blue_tint } else { PAL.bg_hover })
                .press_scale(0.97)
                .hit()
                .on_press(move |st: &mut AppState| st.duo_unfolded = unfold)
                .child(
                    text(label.to_string())
                        .font(if active { TY_SMALL_SEMI } else { TY_SMALL })
                        .color(if active { PAL.blue_bright } else { PAL.ink_2 }),
                )
        };
        wrap = wrap.child(
            row()
                .key("duo-fold-toggle")
                .padding(3.0)
                .gap(3.0)
                .radius(10.0)
                .fill(PAL.bg_pill)
                .border(1.0, PAL.border_mid)
                .child(mode_pill("duo-mode-folded", "Cover Display · 466×678pt", !s.duo_unfolded, false))
                .child(mode_pill("duo-mode-unfolded", "Unfolded Inner · 951×669pt", s.duo_unfolded, true)),
        );
    }

    wrap = wrap.child(chassis_with_buttons);

    if s.show_chassis_badges {
        let rt_short = sim_bridge::short_runtime_label(&dev.runtime);
        let frame_info = s
            .frames
            .get(&dev.name)
            .map(|f| {
                if sim_bridge::is_macos_backend() {
                    format!("CoreSim #{} · {:.1} ms", f.seq, f.blit_ms)
                } else {
                    format!("SFBR seq #{} · {:.1} ms blit", f.seq, f.blit_ms)
                }
            })
            .unwrap_or_else(|| {
                if chassis == ChassisStyle::FoldableDuo && !s.duo_runtime_installed {
                    "Provisioned · iOS 27.2 Duo (24B91016s)".to_string()
                } else if sim_bridge::is_macos_backend() {
                    format!("Shutdown · {rt_short} CoreSimulator")
                } else {
                    format!("Stopped · {rt_short} container")
                }
            });
        wrap = wrap.child(
            row()
                .gap(8.0)
                .items_center()
                .child(text(dev.model.clone()).font(TY_SMALL_SEMI).color(PAL.ink_2))
                .child(text("·").font(TY_SMALL).color(PAL.ink_dim))
                .child(text(dev.chassis.badge()).font(TY_TINY).color(PAL.ink_3))
                .child(text("·").font(TY_SMALL).color(PAL.ink_dim))
                .child(text(frame_info).font(TY_MONO_TINY).color(PAL.ink_3)),
        );
    }

    wrap
}

/// Floating 3-pill vertical hardware toolbar beside the phone stage (exact x86Sim 1:1 match).
pub fn hardware_rail(s: &AppState) -> El {
    let pill_btn = |key: &str, ic: &'static rune::Icon, active_col: Option<Color>, tip: &str| {
        let is_on = active_col.is_some();
        let fg = active_col.unwrap_or(PAL.ink_2);
        row()
            .key(key.to_string())
            .size(30.0, 30.0)
            .radius(8.0)
            .center()
            .role("button")
            .label(tip.to_string())
            .help(tip.to_string())
            .fill(if is_on { rgba(59, 130, 246, 0.16) } else { Color::TRANSPARENT })
            .hover(PAL.bg_hover)
            .press_scale(0.93)
            .hit()
            .child(icon(ic, 14.5).color(fg))
    };

    let pill_box = |key: &str| {
        col()
            .key(key.to_string())
            .padding(4.0)
            .gap(2.0)
            .radius(13.0)
            .fill(PAL.bg_pill)
            .border(1.0, PAL.border_mid)
            .shadow(6.0, 20.0, rgba(0, 0, 0, 0.45))
    };

    let paused = s.telemetry.paused;
    let cur_name = s.selected_device.clone();

    let pill_hw = pill_box("rail-pill-hw")
        .child(pill_btn("hw-home", &IC_HOME, None, "Home (⌘H)").on_press(|st: &mut AppState| st.send_button("home")))
        .child(pill_btn("hw-lock", &IC_LOCK, None, "Lock / Wake").on_press(|st: &mut AppState| st.send_button("lock")))
        .child(pill_btn("hw-vol-up", &IC_VOL_UP, None, "Volume Up").on_press(|st: &mut AppState| st.send_button("vol_up")))
        .child(pill_btn("hw-vol-dn", &IC_VOL_DN, None, "Volume Down").on_press(|st: &mut AppState| st.send_button("vol_down")))
        .child(pill_btn("hw-switcher", &IC_LAYERS, None, "App Switcher").on_press(|st: &mut AppState| st.send_app_switcher()));

    let pill_view = pill_box("rail-pill-view")
        .child(pill_btn("hw-rot-l", &IC_ROT_L, None, "Rotate Left").on_press(|st: &mut AppState| st.rotate_screen(true)))
        .child(pill_btn("hw-rot-r", &IC_ROT_R, None, "Rotate Right").on_press(|st: &mut AppState| st.rotate_screen(false)))
        .child(
            pill_btn(
                "hw-kb",
                &IC_KEYBOARD,
                if s.kb_capture_on { Some(PAL.blue_bright) } else { None },
                "Hardware Keyboard Capture (⌘K)",
            )
            .on_press(|st: &mut AppState| {
                st.kb_capture_on = !st.kb_capture_on;
                let msg = if st.kb_capture_on { "Keyboard forwarding ON" } else { "Keyboard forwarding OFF" };
                st.push_toast(msg, None);
            }),
        )
        .child(
            pill_btn(
                "hw-ax",
                &IC_AX,
                if s.ax_overlay_on { Some(PAL.green) } else { None },
                "SIMAX Accessibility Overlay",
            )
            .on_press(|st: &mut AppState| st.toggle_ax_overlay()),
        );

    let pill_cap = pill_box("rail-pill-cap")
        .child(
            pill_btn(
                "hw-pause",
                if paused { &IC_PLAY } else { &IC_PAUSE },
                if paused { Some(PAL.amber) } else { None },
                if paused { "Resume Device" } else { "Freeze Device (SIGSTOP)" },
            )
            .on_press(move |st: &mut AppState| {
                st.device_lifecycle(&cur_name, if paused { "resume" } else { "pause" });
            }),
        )
        .child(pill_btn("hw-shot", &IC_CAMERA, None, "Save Retina PNG Screenshot").on_press(|st: &mut AppState| st.capture_screenshot()))
        .child(
            pill_btn(
                "hw-theme",
                &IC_THEME,
                if !s.dark_appearance { Some(PAL.amber) } else { None },
                "Toggle iOS Dark / Light Mode",
            )
            .on_press(|st: &mut AppState| st.toggle_appearance()),
        );

    col()
        .key("stage-hardware-rail")
        .gap(10.0)
        .items_center()
        .child(pill_hw)
        .child(pill_view)
        .child(pill_cap)
}

/// Multi-Phone Fleet Gallery Grid showing all real configured Apple devices side-by-side.
pub fn fleet_grid_view(s: &AppState) -> El {
    let fleet_sub = if sim_bridge::is_macos_backend() {
        format!(
            "{} Apple CoreSimulator devices · {} booted · {} official models available",
            s.devices.len(),
            s.running_count(),
            s.catalog.len()
        )
    } else {
        format!(
            "{} real iOS 27.2 containers on disk · {} running · {} Apple models available",
            s.devices.len(),
            s.running_count(),
            s.catalog.len()
        )
    };
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            col()
                .gap(3.0)
                .child(text("Apple Device Fleet").font(TY_PAGE_TITLE).color(PAL.ink))
                .child(text(fleet_sub).font(TY_SMALL).color(PAL.ink_2)),
        )
        .child(
            row()
                .key("fleet-btn-add")
                .h(32.0)
                .px(14.0)
                .radius(8.0)
                .center()
                .gap(6.0)
                .fill(PAL.blue)
                .hover(rgb(59, 130, 246))
                .press_scale(0.97)
                .hit()
                .on_press(|st: &mut AppState| st.open_add_modal())
                .child(icon(&IC_PLUS, 13.0).color(Color::WHITE))
                .child(text("Add Phone / Device").font(TY_UI_SEMI).color(Color::WHITE)),
        );

    let mut cards: Vec<El> = Vec::new();
    for dev in &s.devices {
        let is_sel = dev.name == s.selected_device;
        let name_open = dev.name.clone();
        let name_life = dev.name.clone();
        let name_del = dev.name.clone();
        let running = dev.running;
        let (pw, ph) = dev.pt_dims();
        let rt_short = sim_bridge::short_runtime_label(&dev.runtime);

        // Mini scaled silhouette preview matching each model's true proportions!
        let (mw, mh, mr) = match dev.chassis {
            ChassisStyle::TabletIPad => (98.0, 140.0, 8.0),
            ChassisStyle::FoldableDuo => (86.0, 126.0, 10.0),
            ChassisStyle::ClassicHomeButton => (68.0, 126.0, 11.0),
            ChassisStyle::ClassicNotch => (64.0, 132.0, 13.0),
            ChassisStyle::AirUltraThin => (66.0, 140.0, 14.0),
            _ => (70.0, 144.0, 15.0),
        };

        let preview = if let Some(frame) = s.frames.get(&dev.name) {
            el().size(mw, mh)
                .radius(mr)
                .clip_rounded(mr)
                .border(2.0, if is_sel { PAL.blue_bright } else { rgb(72, 72, 82) })
                .pixels_fit(&frame.pixels, SurfaceFit::Fill)
        } else {
            let mut mini = col()
                .size(mw, mh)
                .radius(mr)
                .fill(rgb(12, 12, 15))
                .border(2.0, if is_sel { PAL.blue_bright } else { rgb(60, 60, 68) })
                .center()
                .gap(4.0);
            if dev.chassis == ChassisStyle::DynamicIsland || dev.chassis == ChassisStyle::AirUltraThin {
                mini = mini.child(el().absolute((mw - 24.0) * 0.5, 5.0).size(24.0, 6.0).radius(3.0).fill(rgb(4, 4, 6)));
            } else if dev.chassis == ChassisStyle::FoldableDuo {
                mini = mini
                    .child(el().absolute((mw - 22.0) * 0.5, 5.0).size(22.0, 5.0).radius(2.5).fill(rgb(4, 4, 6)))
                    .child(el().absolute(0.0, 10.0).size(4.0, mh - 20.0).radius(2.0).fill(rgb(76, 76, 88)));
            } else if dev.chassis == ChassisStyle::ClassicHomeButton {
                mini = mini.child(
                    el().absolute((mw - 14.0) * 0.5, mh - 18.0)
                        .size(14.0, 14.0)
                        .radius(7.0)
                        .border(1.2, rgb(76, 76, 86)),
                );
            }
            let ic = match dev.chassis {
                ChassisStyle::TabletIPad => &IC_IPAD,
                ChassisStyle::FoldableDuo => &IC_DUO,
                _ => &IC_PHONE,
            };
            mini.child(icon(ic, 20.0).color(PAL.ink_3))
                .child(text(dev.chassis.badge()).font(TextStyle::new(8.5, 600.0)).color(PAL.ink_3))
        };

        let status_pill = row()
            .px(7.0)
            .py(2.0)
            .radius(999.0)
            .items_center()
            .gap(5.0)
            .fill(if running { PAL.green_tint } else { PAL.bg_card_hi })
            .border(1.0, if running { PAL.green_border } else { PAL.border })
            .child(el().size(6.0, 6.0).radius(3.0).fill(if running { PAL.green } else { PAL.ink_3 }))
            .child(
                text(if running { "Running" } else { "Stopped" })
                    .font(TY_TINY)
                    .color(if running { PAL.green } else { PAL.ink_2 }),
            );

        let card = col()
            .key(format!("fleet-card-{}", dev.name))
            .grow(1.0)
            .min_w(260.0)
            .padding(16.0)
            .gap(12.0)
            .radius(12.0)
            .fill(PAL.bg_card)
            .border(1.0, if is_sel { PAL.blue_border } else { PAL.border_mid })
            .child(
                row()
                    .w_full()
                    .items_start()
                    .justify_between()
                    .child(
                        col()
                            .gap(2.0)
                            .child(text(dev.model.clone()).font(TY_TITLE).color(PAL.ink))
                            .child(text(format!("{} · {rt_short}", dev.name)).font(TY_MONO_TINY).color(PAL.ink_3)),
                    )
                    .child(status_pill),
            )
            .child(
                row()
                    .w_full()
                    .h(156.0)
                    .radius(9.0)
                    .fill(PAL.bg_stage)
                    .border(1.0, PAL.border)
                    .center()
                    .child(preview),
            )
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(
                        text(format!("{}×{} @{}x ({}×{}pt)", dev.width, dev.height, dev.scale, pw, ph))
                            .font(TY_MONO_TINY)
                            .color(PAL.ink_2),
                    )
                    .child(
                        row()
                            .px(6.0)
                            .py(2.0)
                            .radius(5.0)
                            .fill(PAL.bg_card_hi)
                            .child(text(dev.chassis.badge()).font(TY_TINY).color(PAL.ink_2)),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(6.0)
                    .child(
                        row()
                            .key(format!("fleet-open-{}", dev.name))
                            .grow(1.0)
                            .h(30.0)
                            .radius(7.0)
                            .center()
                            .fill(if is_sel { PAL.blue_tint } else { PAL.bg_btn })
                            .border(1.0, if is_sel { PAL.blue_border } else { PAL.border_mid })
                            .hover(PAL.bg_hover)
                            .press_scale(0.97)
                            .hit()
                            .on_press(move |st: &mut AppState| st.select_device(&name_open))
                            .child(
                                text(if is_sel { "Inspecting" } else { "Open Stage" })
                                    .font(TY_SMALL_SEMI)
                                    .color(if is_sel { PAL.blue_bright } else { PAL.ink }),
                            ),
                    )
                    .child(
                        row()
                            .key(format!("fleet-life-{}", dev.name))
                            .h(30.0)
                            .px(10.0)
                            .radius(7.0)
                            .center()
                            .gap(5.0)
                            .fill(if running { PAL.red_tint } else { PAL.green_tint })
                            .border(1.0, if running { rgba(239, 68, 68, 0.4) } else { PAL.green_border })
                            .press_scale(0.96)
                            .hit()
                            .on_press(move |st: &mut AppState| {
                                st.device_lifecycle(&name_life, if running { "stop" } else { "start" });
                            })
                            .child(icon(if running { &IC_STOP } else { &IC_PLAY }, 11.5).color(if running { PAL.red } else { PAL.green }))
                            .child(
                                text(if running { "Stop" } else { "Boot" })
                                    .font(TY_SMALL_SEMI)
                                    .color(if running { PAL.red } else { PAL.green }),
                            ),
                    )
                    .child(
                        row()
                            .key(format!("fleet-del-{}", dev.name))
                            .size(30.0, 30.0)
                            .radius(7.0)
                            .center()
                            .fill(PAL.bg_btn)
                            .border(1.0, PAL.border_mid)
                            .hover(PAL.red_tint)
                            .press_scale(0.95)
                            .hit()
                            .on_press(move |st: &mut AppState| st.delete_device_by_name(&name_del))
                            .child(icon(&IC_TRASH, 13.0).color(PAL.ink_2)),
                    ),
            );
        cards.push(card);
    }

    // "+ Add Phone / Device" card
    cards.push(
        col()
            .key("fleet-card-add")
            .grow(1.0)
            .min_w(260.0)
            .h(292.0)
            .padding(20.0)
            .radius(12.0)
            .center()
            .gap(10.0)
            .fill(rgba(22, 22, 26, 0.55))
            .border(1.0, PAL.border_hi)
            .hover(PAL.bg_card)
            .press_scale(0.985)
            .hit()
            .on_press(|st: &mut AppState| st.open_add_modal())
            .child(
                row()
                    .size(44.0, 44.0)
                    .radius(22.0)
                    .center()
                    .fill(PAL.blue_tint)
                    .border(1.0, PAL.blue_border)
                    .child(icon(&IC_PLUS, 18.0).color(PAL.blue_bright)),
            )
            .child(text("Add Another Phone or iPad").font(TY_TITLE).color(PAL.ink))
            .child(
                text(format!(
                    "Choose from all {} official Apple models\n(iPhone, Air, mini, SE, Duo, iPad Pro)",
                    s.catalog.len()
                ))
                .font(TY_SMALL)
                .color(PAL.ink_3),
            ),
    );

    // Chunk into clean 3-column rows
    let mut grid = col().w_full().gap(14.0);
    for chunk in cards.chunks(3) {
        let mut r = row().w_full().gap(14.0);
        for c in chunk {
            r = r.child(c.clone());
        }
        // Pad incomplete row so cards stay uniform width
        for _ in chunk.len()..3 {
            r = r.child(el().grow(1.0).min_w(260.0));
        }
        grid = grid.child(r);
    }

    col()
        .key("page-fleet-grid")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(PAL.bg_stage)
        .scroll(ScrollSpec { stick_bottom: false })
        .padding(24.0)
        .gap(18.0)
        .child(header)
        .child(grid)
}

/// Full Apple Device Catalog "+ Add Phone / Device" Modal.
pub fn add_device_modal(s: &AppState, k: &Kit) -> Option<El> {
    if !s.add_modal_open {
        return None;
    }

    let query = s.catalog_search.text.trim().to_ascii_lowercase();
    let cats = [
        DeviceCategory::All,
        DeviceCategory::IPhone,
        DeviceCategory::IPad,
        DeviceCategory::Watch,
        DeviceCategory::AppleTV,
        DeviceCategory::VisionPro,
    ];

    let mut tab_row = row().w_full().gap(6.0);
    for cat in cats {
        let active = s.catalog_cat == cat;
        let cnt = s
            .catalog
            .iter()
            .filter(|m| cat == DeviceCategory::All || m.category == cat)
            .count();
        tab_row = tab_row.child(
            row()
                .key(format!("cat-tab-{}", cat.label()))
                .h(28.0)
                .px(10.0)
                .radius(7.0)
                .center()
                .gap(5.0)
                .fill(if active { PAL.blue_tint } else { PAL.bg_card })
                .border(1.0, if active { PAL.blue_border } else { PAL.border })
                .hover(PAL.bg_hover)
                .press_scale(0.97)
                .hit()
                .on_press(move |st: &mut AppState| st.catalog_cat = cat)
                .child(
                    text(cat.label())
                        .font(if active { TY_SMALL_SEMI } else { TY_SMALL })
                        .color(if active { PAL.blue_bright } else { PAL.ink_2 }),
                )
                .child(text(format!("{cnt}")).font(TY_TINY).color(PAL.ink_3)),
        );
    }

    let filtered: Vec<_> = s
        .catalog
        .iter()
        .filter(|m| s.catalog_cat == DeviceCategory::All || m.category == s.catalog_cat)
        .filter(|m| {
            query.is_empty()
                || m.name.to_ascii_lowercase().contains(&query)
                || m.identifier.to_ascii_lowercase().contains(&query)
                || m.chassis.badge().to_ascii_lowercase().contains(&query)
        })
        .collect();

    let mut list_col = col().w_full().gap(8.0);
    for chunk in filtered.chunks(2) {
        let mut r = row().w_full().gap(8.0);
        for m in chunk {
            let selected = s.selected_catalog_model == m.name;
            let mname = m.name.clone();
            let is_duo = m.chassis == ChassisStyle::FoldableDuo;
            let ic = match m.chassis {
                ChassisStyle::TabletIPad => &IC_IPAD,
                ChassisStyle::FoldableDuo => &IC_DUO,
                _ => &IC_PHONE,
            };
            let card = row()
                .key(format!("cat-model-{}", m.name))
                .grow(1.0)
                .min_w(0.0)
                .px(12.0)
                .py(10.0)
                .radius(9.0)
                .items_center()
                .justify_between()
                .gap(8.0)
                .fill(if selected { PAL.blue_tint } else { PAL.bg_card })
                .border(1.0, if selected { PAL.blue_border } else { PAL.border })
                .hover(if selected { PAL.blue_tint } else { PAL.bg_hover })
                .press_scale(0.985)
                .hit()
                .on_press(move |st: &mut AppState| st.pick_catalog_model(&mname))
                .child(
                    row()
                        .items_center()
                        .gap(9.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(icon(ic, 15.0).color(if selected { PAL.blue_bright } else { PAL.ink_2 }))
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(2.0)
                                .child(
                                    text(m.name.clone())
                                        .font(TY_UI_SEMI)
                                        .color(if selected { Color::WHITE } else { PAL.ink })
                                        .truncate(),
                                )
                                .child(
                                    text(format!(
                                        "{} · {}×{} @{}x",
                                        m.identifier,
                                        m.width,
                                        m.height,
                                        m.scale,
                                    ))
                                    .font(TY_MONO_TINY)
                                    .color(PAL.ink_3)
                                    .truncate(),
                                ),
                        ),
                )
                .child(
                    row()
                        .px(7.0)
                        .py(3.0)
                        .radius(5.0)
                        .fill(if m.ios27_ready {
                            PAL.green_tint
                        } else if is_duo {
                            PAL.amber_tint
                        } else {
                            PAL.bg_card_hi
                        })
                        .border(
                            1.0,
                            if m.ios27_ready {
                                PAL.green_border
                            } else if is_duo {
                                rgba(245, 158, 11, 0.45)
                            } else {
                                PAL.border
                            },
                        )
                        .child(
                            text(m.runtime_note.clone())
                                .font(TY_TINY)
                                .color(if m.ios27_ready {
                                    PAL.green
                                } else if is_duo {
                                    PAL.amber
                                } else {
                                    PAL.ink_3
                                }),
                        ),
                );
            r = r.child(card);
        }
        if chunk.len() == 1 {
            r = r.child(el().grow(1.0).min_w(0.0));
        }
        list_col = list_col.child(r);
    }

    let sel_ready = s
        .catalog
        .iter()
        .find(|m| m.name == s.selected_catalog_model)
        .map(|m| m.ios27_ready)
        .unwrap_or(true);

    let modal_sub = if sim_bridge::is_macos_backend() {
        format!("{} official Apple profiles loaded from Xcode CoreSimulator (xcrun simctl)", s.catalog.len())
    } else {
        format!("{} official Apple profiles loaded from devicetypes-a64.json · shares iOS 27.2.simruntime", s.catalog.len())
    };
    let create_cta = if sel_ready {
        if sim_bridge::is_macos_backend() { "Create Simulator" } else { "Create iOS 27.2 Device" }
    } else {
        "Runtime Required"
    };

    let panel = obsidian_modal(
        col()
            .key("modal-add-device")
            .w(780.0)
            .h(580.0)
            .padding(18.0)
            .gap(12.0)
            .hit()
            .on_press(|_: &mut AppState| {})
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(
                        col()
                            .gap(2.0)
                            .child(text("Add Real Apple Device").font(TY_PAGE_TITLE).color(PAL.ink))
                            .child(text(modal_sub).font(TY_SMALL).color(PAL.ink_2)),
                    )
                    .child(
                        row()
                            .key("btn-close-add-modal")
                            .size(28.0, 28.0)
                            .radius(7.0)
                            .center()
                            .fill(PAL.bg_card)
                            .border(1.0, PAL.border_mid)
                            .hover(PAL.bg_hover)
                            .hit()
                            .on_press(|st: &mut AppState| st.add_modal_open = false)
                            .child(icon(&IC_CLOSE, 13.0).color(PAL.ink_2)),
                    ),
            )
            .child(
                TextInput::new(&s.catalog_search)
                    .placeholder("Search iPhone 18 Pro, Air, mini, SE, iPad Pro, Watch, Apple TV…")
                    .width(None)
                    .on_edit(|st: &mut AppState| &mut st.catalog_search)
                    .build(k)
                    .key("add-device-search"),
            )
            .child(tab_row)
            .child(
                col()
                    .key("catalog-scroll")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(list_col),
            )
            .child(el().w_full().h(1.0).fill(PAL.border))
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .child(
                        row()
                            .grow(1.0)
                            .min_w(0.0)
                            .items_center()
                            .gap(10.0)
                            .child(text("Device name").font(TY_SMALL_SEMI).color(PAL.ink_2))
                            .child(
                                col()
                                    .w(210.0)
                                    .child(
                                        TextInput::new(&s.new_device_name)
                                            .placeholder("e.g. iphone18pro")
                                            .width(None)
                                            .on_edit(|st: &mut AppState| &mut st.new_device_name)
                                            .on_submit(|st: &mut AppState, _| st.create_selected_device())
                                            .build(k)
                                            .key("add-device-name-input"),
                                    ),
                            )
                            .child(
                                text(format!("Model: {}", s.selected_catalog_model))
                                    .font(TY_SMALL)
                                    .color(PAL.ink_3)
                                    .truncate(),
                            ),
                    )
                    .child(
                        row()
                            .key("btn-confirm-create-device")
                            .h(34.0)
                            .px(16.0)
                            .radius(8.0)
                            .center()
                            .gap(6.0)
                            .fill(if sel_ready { PAL.blue } else { PAL.bg_card_hi })
                            .border(1.0, if sel_ready { PAL.blue_border } else { PAL.border_mid })
                            .hover(if sel_ready { rgb(59, 130, 246) } else { PAL.bg_hover })
                            .press_scale(0.97)
                            .hit()
                            .on_press(|st: &mut AppState| st.create_selected_device())
                            .child(icon(&IC_PLUS, 13.0).color(if sel_ready { Color::WHITE } else { PAL.ink_2 }))
                            .child(
                                text(create_cta)
                                    .font(TY_UI_SEMI)
                                    .color(if sel_ready { Color::WHITE } else { PAL.ink_2 }),
                            ),
                    ),
            ),
        14.0,
    );

    Some(
        col()
            .key("modal-add-backdrop")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .center()
            .fill(rgba(0, 0, 0, 0.62))
            .backdrop_blur(4.0)
            .hit()
            .on_press(|st: &mut AppState| st.add_modal_open = false)
            .child(panel),
    )
}
