# BloodSim v1.2.0 — Zero-Unsafe iOS Simulator in Blood + Native GPU `Rune` Multi-Phone Studio

**BloodSim (`v1.2.0`)** combines a **zero-`unsafe`**, **zero-C-FFI** iOS Simulator core in **Blood (`v0.0.23`)** (`bloodsim`) with a **Native GPU-Rendered `anomalyco/rune` Multi-Phone Desktop Studio** (`rune-app/` → `BloodSim`, Rust 2024, `#![forbid(unsafe_code)]`, **zero Electron, zero WebView, zero browser**).

It drives Apple's **real unmodified iOS 27.2 (`24B8117` / Duo `24B91016s`) ARM64 Simulator Runtime** on Linux x86-64 (via Darling XNU userns + `dynarmic` ARM64→x86-64 JIT/AOT + `vkmtl`/`mtlvk` Metal-to-Vulkan + `SFBR`/`SIMHID`/`SIMAX`) across **multi-phone Apple fleets** and **all 85 official Apple models** (`iPhone 18 Pro Max`, `iPhone 17 Pro`, `iPhone Air`, `iPhone Duo` foldable, `iPhone 16 Plus`, `iPhone 13 mini`, `iPhone SE 3rd gen`, `iPad Pro 11-inch M5`, and more):
1. **Native GPU `anomalyco/rune` Desktop Studio (`rune-app/`, `scripts/run-bloodsim-rune.sh`)**:
   - **Direct `SFBR` → `rune::Pixels` Shared-Memory Streaming** (`rune-app/src/sim_bridge.rs`): Seqlock-safe direct framebuffer reads into native GPU textures with continuous `.on_drag` → `SIMHID` `IndigoHID` touch streaming, hardware button/keyboard forwarding, and live `SIMAX` green overlay boxes.
   - **Authentic Per-Model Hardware Chassis & Multi-Phone Fleet (`rune-app/src/devices.rs`)**: Real physical aspect ratios and bezels for **Dynamic Island** (`iPhone 18 Pro Max` / `17 Pro`), **Ultra-Thin** (`iPhone Air`), **Foldable Book-Spine & Open-Book Inner Display** (`iPhone Duo` `iPhone19,4` / `V68` with live Folded Cover `1398×2034 @3x` ↔ Unfolded Inner `2853×2007 @3x` toggle), **Classic Notch** (`iPhone 13 mini`), **Classic Touch ID Home Button** (`iPhone SE 3rd gen` with clickable circular Home button), and **iPadOS Aluminum Slate** (`iPad Pro 11-inch M5`), plus a live **Fleet Gallery Grid** and searchable **85-Model `+ Add Phone / Device`** modal backed by `devicetypes-a64.json` (18 MB per shared container).
   - **1:1 Obsidian Studio Inspector & Side-by-Side SwiftUI Hot-Reload (`rune-app/src/{inspector,view}.rs`)**: Live `/proc` Memory/CPU/Uptime cards, `mtlvk` Vulkan GPU bridge stats, monochrome silver per-process RAM & CPU bars, `features.json` toggles, GPS presets, FD headroom gauges, and live side-by-side SwiftUI ARM64 hot-reload preview.

### Native GPU `Rune` Studio Showcase

| Live iPhone 17 Pro (`iOS 27.2` via `SFBR`) | Multi-Phone Apple Fleet Grid |
|---|---|
| ![BloodSim Rune Studio](docs/screenshots/bloodsim_rune_studio.png) | ![BloodSim Fleet Grid](docs/screenshots/bloodsim_rune_fleet.png) |

| iPhone Duo — Folded Cover (`1398×2034 @3x`) | iPhone Duo — Unfolded Inner (`2853×2007 @3x`) |
|---|---|
| ![iPhone Duo Folded](docs/screenshots/bloodsim_rune_duo_folded.png) | ![iPhone Duo Unfolded](docs/screenshots/bloodsim_rune_duo_unfolded.png) |
2. **Direct Open-Source Port of [`x86Sim`](https://github.com/x86sim/x86sim)'s Host Protocol Layer (`--backend apple`, `bloodsim apple ...`)** — pure-Blood 1-to-1 port of `x86Sim`'s `ring.rs` (`SIMFB`), `hid.rs` (`SIMHID`), `keymap.rs`, `framecheck.rs`, `rundir.rs`, and `SIMAX` JSON protocol:
   - **Zero-Xcode iOS 27.2 SwiftUI ABI SDK Synthesizer (`src/sdk/synth.blood`, `assets/sdk/SwiftUI.swift`)**: 831-line, **52-type** (`26 @frozen`, `21 resilient`, `5 protocols`) ABI-verified SwiftUI SDK audited against **116,639** unique exported symbols across 7 Apple frameworks (`127 ms`, **0 missing symbols**).
   - **Sub-Second Live ARM64 SwiftUI Hot-Reload (`src/reload/hotreload.blood`, `assets/reload/HotReloadHost.swift`)**: Incremental `swift-frontend -Onone` + `ld64.lld -dylib` + pure-Blood `retag_ios_to_simulator` + `rcodesign` + atomic staging delivering live ARM64 `.dylib` patches in **`~188 ms`** host time and **`~2.5 ms`** in-app `dlopen`+`dlsym` swap on real iOS 27.2 (**identical PID, full `@State` preservation**).
   - **AOT Cache Consolidation, FD Headroom, Live Process/GPU Profiler & Warm Standby (`src/x86sim/perf.blood`)**: Automated ARM64 AOT consolidation cutting cold boot from **`55.42 s` → `23.22 s`** (**`2.39×` faster**), live FD headroom monitoring, live `/proc` + `mtlvk` profiling, and **`~2 ms`** warm-standby freeze/wake (`0%` idle CPU).
   - **Multi-Phone Web Hub & 18-Tool MCP Server (`src/hub/{server,html}.blood`, `src/mcp/server.blood`)**: Multi-device discovery/creation/switching endpoints (`/api/apple/{devices,models,device/create,device/delete,device/select}`), zero-PNG `frame.rgba` streaming (`17 ms`, `0.4 ms` `304`), and 18-tool stdio MCP server.
3. **Pure-Blood Instant Native iPhone 17 Pro Engine (`--backend blood`)** — zero-VM SwiftUI + ARM64/Darwin HLE runtime running `.swift` apps in **`81 ms`** for offline/CI headless rendering.

## Architecture

| Subsystem | Files | Highlights |
|---|---|---|
| **Native GPU `Rune` Desktop Studio** | `rune-app/src/{main,view,devices,inspector,state,sim_bridge,desktop,theme}.rs`, `scripts/run-bloodsim-rune.sh` | Zero-Electron, zero-WebView, `#![forbid(unsafe_code)]` Rust 2024 GPU app built on `anomalyco/rune` + `rune-kit`; direct `SFBR`→`rune::Pixels`, continuous `SIMHID` drag, authentic per-model chassis (Dynamic Island / Air / Notch / Touch ID SE / iPad Pro), Fleet Grid, 85-model `+ Add Phone` modal, live `/proc`+`mtlvk` Inspector, side-by-side SwiftUI Develop preview. |
| **Zero-Xcode SwiftUI SDK Synthesizer** | `src/sdk/{synth,sdk_tests}.blood`, `assets/sdk/SwiftUI.swift`, `examples/HyperPulse.swift` | Streaming O(N) `.tbd` v4/v5 parser (`116,639` unique symbols across 7 frameworks in `127 ms`), **52-type** ABI-verified `SwiftUI.swift` (0 missing symbols), cached `SwiftUI.swiftmodule` + `llvm-nm -u` ABI verification. |
| **Live ARM64 Hot-Reload** | `src/reload/{hotreload,reload_tests}.blood`, `assets/reload/HotReloadHost.swift`, `examples/HotReloadDemo.swift` | `~188 ms` incremental `.dylib` compile + pure-Blood simulator retag + ad-hoc sign + atomic `latest.txt` swap + `~2.5 ms` in-app `dlopen` preserving SwiftUI `@State` on the exact same PID. |
| **Performance, Telemetry, AOT & Warm Standby** | `src/x86sim/{perf,perf_tests}.blood` | `bloodsim apple perf`, live `/proc` per-process RAM/CPU profiler, live `mtlvk` Vulkan GPU bridge stats, `features.json`, `system.log`+`mtlvk.log` tail, FD headroom guard, `aot-update` (`2.39×` boot speedup), `~2 ms` `pause`/`resume`. |
| **Direct `x86Sim` Protocol Port & Multi-Phone Bridge** | `src/x86sim/{simfb,simhid,keymap,framecheck,bridge,x86sim_tests}.blood` | Multi-device discovery (`width`, `height`, `scale`), device creation/deletion (`create_device`, `delete_device`, 85-model `devicetypes-a64.json`), single-pass `SFBR` ring reader, `SIMHID` touch/swipe/keymap, `SIMAX` JSON tree. |
| **Zero-Xcode ARM64 Build Driver** | `src/build/{driver,build_tests}.blood` | Compiles `.swift` (using expanded 52-type `assets/sdk/SwiftUI.swift`) / `.m` / `.c` / Rust / Blood into full-screen (`UILaunchScreen`) signed ARM64 `PLATFORM_IOSSIMULATOR` `.app` bundles + 9/9 `bloodsim doctor` audit. |
| **Multi-Phone Web Hub & 18-Tool MCP** | `src/hub/{server,html}.blood`, `src/mcp/server.blood`, `scripts/run-bloodsim-local.sh` | Zero-PNG `frame.rgba` (`17 ms`) + `304` (`0.4 ms`), multi-phone sidebar switcher & `+ Add Phone` modal, live `touch`/`tap`/`swipe`/`type`/`button`/`tap-ax`/`launch`/`processes`/`perf`/`logs`/`features`/`pause`/`resume`/`reload`, and 18-tool stdio MCP server. |
| **Pure-Blood TrueType & iOS 27 UI** | `src/render/{truetype,ttf_tests,ios_icons,springboard,raster,layout,font}.blood` | Pure SFNT `glyf` quadratic Bézier vector rasterizer, silky Dark/Light wallpapers, 2-pass Gaussian Liquid Glass, 20 continuous-squircle Apple icons, exact `402×874 pt` SpringBoard, Natural Titanium iPhone 17 Pro frame. |
| **Mach-O / Plist / `.app` / `.ipa`** | `src/macho/{macho,plist,bundle,macho_tests}.blood` | 64-bit Mach-O & Fat 32/64 parser, FairPlay detection, `PLATFORM_IOS → PLATFORM_IOSSIMULATOR` retagger, XML + `bplist00` decoder. |
| **ARM64 CPU + Darwin + UIKit HLE** | `src/arm64/{asm,cpu,darwin,arm64_tests}.blood` | Pure-Blood `@overflow(wrap)` AArch64 interpreter (~69–81 MIPS), Darwin `SVC #0x80`, bounded FIFO Mach IPC, HLE `objc_msgSend`/UIKit. |
| **SwiftUI Runtime & Formal Proofs** | `src/swiftui/{state,parser,stock_apps,swiftui_tests}.blood`, `src/verify/{invariants,sim_models_tests}.blood` | Instant SwiftUI parser/runtime + stock apps; exhaustive `pkg/verify` formal proofs (`2,827` states / `34,971` transitions / `49,055` checks in `1 ms`). |

## Build & Verify

```bash
# 1. Native GPU Rune Multi-Phone Desktop Studio
cd rune-app && cargo test        # Headless Rune Runtime multi-phone UI tests (0 unsafe)
./scripts/run-bloodsim-rune.sh   # Build release & launch native GPU BloodSim Studio

# 2. Pure-Blood Core Engine & Web Hub
blood check
blood test                       # 109/109 passed (0 failed, 0 unsafe, 0 C FFI)
blood build --release -o bloodsim
./bloodsim doctor                # 9/9 toolchains OK
./bloodsim sdk audit             # 52/52 types, 40/40 key ABI symbols, 0 missing
./scripts/run-bloodsim-local.sh  # Boot real Apple iOS 27.2 + open BloodSim Web Hub
```

## CLI Quick Reference

```bash
# One-command expanded-SDK build -> convert -> install -> launch -> AX tap -> framed capture on REAL Apple iOS 27.2
./bloodsim apple run bloodapple examples/HyperPulse.swift \
  --bundle-id com.bloodsim.hyperpulse \
  --tap "Boost Pulse" --tap "Boost Pulse" \
  --screenshot docs/screenshots/apple_hyperpulse_live.png --frame

# Sub-second (~200 ms) live ARM64 SwiftUI hot-reload on a running iOS 27.2 app (zero relaunch, preserves @State)
./bloodsim apple reload bloodapple /tmp/patch.swift
./bloodsim apple watch bloodapple /tmp/patch.swift

# Performance dashboard, FD headroom, AOT cache maintenance, and ~2 ms warm standby
./bloodsim apple perf bloodapple
./bloodsim apple perf bloodapple --json
./bloodsim apple aot-update bloodapple
./bloodsim apple pause bloodapple
./bloodsim apple resume bloodapple

# Zero-Xcode Apple SDK ABI audit & 7-framework synthesis
./bloodsim sdk audit
./bloodsim sdk synth

# Direct Blood port of x86Sim driving real Apple iOS 27.2
./bloodsim apple list
./bloodsim apple launch bloodapple com.apple.Preferences
./bloodsim apple tap bloodapple "General"
./bloodsim apple ax bloodapple
./bloodsim apple screenshot bloodapple apple_live.png --frame --div 2

# Pure-Blood instant iPhone 17 Pro screenshots (81 ms, zero VM, Natural Titanium chassis)
./bloodsim run examples/BloodPulseApple.swift --tap "Boost Pulse +1" --screenshot pulse.png --frame
./bloodsim screenshot default docs/screenshots/springboard_dark_framed.png --app com.apple.springboard --appearance dark --frame
./bloodsim screenshot default docs/screenshots/calculator_framed.png --app com.apple.calculator --frame

# Live Interactive Web Simulator Cockpit & 18-Tool AI Agent MCP Server
./bloodsim serve --port 7480 --device default --swift examples/SwiftPulse.swift
./bloodsim mcp --device default
```

## License & Assets
- Bundled UI typography uses SIL OFL-licensed `Inter` (`assets/fonts/OFL-Inter.txt`). No Apple copyrighted binaries or system fonts are redistributed in this repository; Apple runtime frames are read dynamically from the local machine's `x86Sim` runtime when `--backend apple` is used.
