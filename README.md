# BloodSim v1.0.0 — Zero-Unsafe iOS Simulator in Blood + Direct `x86Sim` Open-Source Port

**BloodSim (`v1.0.0`)** is a **`36,634` LOC**, **zero-`unsafe`**, **zero-C-FFI** iOS Simulator built in **Blood (`v0.0.23`)** as a single **`2.8 MB`** native Linux ELF binary (`bloodsim`).

It unifies two complementary backends under one CLI, Live Interactive Web Cockpit, and 18-tool AI Agent MCP server:
1. **Direct Open-Source Port of [`x86Sim`](https://github.com/x86sim/x86sim)'s Host Protocol Layer (`--backend apple`, `bloodsim apple ...`)** — pure-Blood 1-to-1 port of `x86Sim`'s `ring.rs` (`SIMFB`), `hid.rs` (`SIMHID`), `keymap.rs`, `framecheck.rs`, `rundir.rs`, and `SIMAX` JSON protocol driving Apple's real unmodified **iOS 27.2 (`24B8117`) Simulator Runtime** on Linux x86-64, now supercharged with 4 flagship v1.0.0 pillars:
   - **Zero-Xcode iOS 27.2 SwiftUI ABI SDK Synthesizer (`src/sdk/synth.blood`, `assets/sdk/SwiftUI.swift`)**: 831-line, **52-type** (`26 @frozen`, `21 resilient`, `5 protocols`) ABI-verified SwiftUI SDK (`ViewBuilder` up to 10 children + `if`/`else`, `HStack`, `ZStack`, `Spacer`, `Divider`, `ScrollView`, `NavigationStack`, `Section`, `Toggle` with `@frozen Binding<Bool>`, `ProgressView`, `Circle`/`Capsule`/`RoundedRectangle`, `LinearGradient`, **19 Colors**, **11 Fonts**, **26 View modifiers**) audited against **116,639** unique exported symbols across 7 Apple frameworks (`127 ms`, **0 missing symbols**). Builds rich apps like `examples/HyperPulse.swift` (`152` SwiftUI symbols, `0` missing) into signed ARM64 simulator `.app` bundles in **`1.43 s`**.
   - **Sub-Second Live ARM64 SwiftUI Hot-Reload (`src/reload/hotreload.blood`, `assets/reload/HotReloadHost.swift`)**: Incremental `swift-frontend -Onone` + `ld64.lld -dylib` + pure-Blood `retag_ios_to_simulator` + `rcodesign` + atomic staging pipeline delivering live ARM64 `.dylib` patches in **`~180–203 ms`** host time and **`~2.6–3.6 ms`** in-app `dlopen`+`dlsym` swap on real iOS 27.2 — **zero reinstall, zero relaunch, identical PID, full `@State` preservation**.
   - **AOT Cache Consolidation, FD Headroom & Warm Standby (`src/x86sim/perf.blood`)**: Automated ARM64 AOT consolidation cutting cold boot to `home=true` + `hid_ready=true` from **`55.42 s` → `23.22 s`** (**`2.39×` faster**, `-58.1%`), live `fuse-overlayfs`/`darlingserver` `RLIMIT_NOFILE` FD headroom monitoring (`+674` free FDs post-tuning), live `SFBR` ring latency telemetry, and **`~2 ms`** warm-standby freeze/wake (`0%` idle CPU).
   - **Live Interactive Web Cockpit & 18-Tool MCP Server (`src/hub/{server,html}.blood`, `src/mcp/server.blood`)**: Apple-dark Titanium iPhone 17 Pro cockpit with zero-copy 4 KB `SFBR` header `ETag`/`If-None-Match` **`304 Not Modified`** live streaming (**`0.31 ms`**, `0` bytes when idle), pointer drag-to-swipe cubic ease-out `SIMHID` gestures, batched hardware keyboard capture, interactive green `SIMAX` bounding-box overlay canvas with `@eN` tooltips, live `SIMHID` wire console, and an **18-tool** stdio MCP server (`10 sim_*` + `8 apple_*`).
2. **Pure-Blood Instant Native iPhone 17 Pro Engine (`--backend blood`)** — zero-VM SwiftUI + ARM64/Darwin HLE runtime running the exact same `.swift` apps in **`81 ms`**, featuring a pure-Blood SFNT TrueType `glyf` vector font engine (`Inter`), silky iOS 27 silk-fold mesh wallpapers, real 2-pass Gaussian backdrop-blurred Liquid Glass, **20 bespoke analytic-SDF continuous-squircle Apple icons**, authentic Apple HIG stock apps, and a brushed Natural Titanium **iPhone 17 Pro** hardware chassis (`--frame`).

## Architecture

| Subsystem | Files | Highlights |
|---|---|---|
| **Zero-Xcode SwiftUI SDK Synthesizer** | `src/sdk/{synth,sdk_tests}.blood`, `assets/sdk/SwiftUI.swift`, `examples/HyperPulse.swift` | Streaming O(N) `.tbd` v4/v5 parser (`116,639` unique symbols across 7 frameworks in `127 ms`), **52-type** ABI-verified `SwiftUI.swift` (0 missing symbols), cached `SwiftUI.swiftmodule` + `llvm-nm -u` ABI verification. |
| **Live ARM64 Hot-Reload** | `src/reload/{hotreload,reload_tests}.blood`, `assets/reload/HotReloadHost.swift`, `examples/HotReloadDemo.swift` | `~200 ms` incremental `.dylib` compile + pure-Blood simulator retag + ad-hoc sign + atomic `latest.txt` swap + `~3 ms` in-app `dlopen` preserving SwiftUI `@State` on the exact same PID. |
| **Performance, AOT & Warm Standby** | `src/x86sim/{perf,perf_tests}.blood` | `bloodsim apple perf` dashboard (`--json`), `fuse-overlayfs`/`darlingserver` FD headroom guard, AOT cache health & `aot-update` (`2.39×` boot speedup), `SFBR` latency telemetry, `~2 ms` `pause`/`resume`. |
| **Direct `x86Sim` Protocol Port** | `src/x86sim/{simfb,simhid,keymap,framecheck,bridge,x86sim_tests}.blood` | `SFBR` shared-memory frame ring reader + seqlock retry + rotation/downscale + motion sampling, `SIMHID` wire protocol + 4% edge rule + cubic ease-out swipe + USB HID Page `0x07` keymap, `SIMAX` JSON → `AxNode` + label tapper, `DARLING_VIEW` `sim.env` discovery. |
| **Zero-Xcode ARM64 Build Driver** | `src/build/{driver,build_tests}.blood` | Compiles `.swift` (using expanded 52-type `assets/sdk/SwiftUI.swift` with `swiftui-build.sh` fallback) / `.m` / `.c` / Rust / Blood into full-screen (`UILaunchScreen`) signed ARM64 `PLATFORM_IOSSIMULATOR` `.app` bundles + 9/9 `bloodsim doctor` audit. |
| **Live Web Cockpit & 18-Tool MCP** | `src/hub/{server,html}.blood`, `src/mcp/server.blood` | `ETag`/`If-None-Match` `304` streaming (`0.31 ms`), `/api/apple/{frame.png,seq,status,ax,tap,swipe,type,button,tap-ax,launch}`, Titanium bezel + `SIMAX` canvas overlay + drag-to-swipe + HID keyboard + `SIMHID` wire log, and 18-tool stdio MCP server (`10 sim_*` + `8 apple_*`). |
| **Pure-Blood TrueType & iOS 27 UI** | `src/render/{truetype,ttf_tests,ios_icons,springboard,raster,layout,font}.blood` | Pure SFNT `glyf` quadratic Bézier vector rasterizer, silky Dark/Light wallpapers, 2-pass Gaussian Liquid Glass, 20 continuous-squircle Apple icons, exact `402×874 pt` SpringBoard, Natural Titanium iPhone 17 Pro frame. |
| **Mach-O / Plist / `.app` / `.ipa`** | `src/macho/{macho,plist,bundle,macho_tests}.blood` | 64-bit Mach-O & Fat 32/64 parser, FairPlay detection, `PLATFORM_IOS → PLATFORM_IOSSIMULATOR` retagger, XML + `bplist00` decoder. |
| **ARM64 CPU + Darwin + UIKit HLE** | `src/arm64/{asm,cpu,darwin,arm64_tests}.blood` | Pure-Blood `@overflow(wrap)` AArch64 interpreter (~69–81 MIPS), Darwin `SVC #0x80`, bounded FIFO Mach IPC, HLE `objc_msgSend`/UIKit. |
| **SwiftUI Runtime & Formal Proofs** | `src/swiftui/{state,parser,stock_apps,swiftui_tests}.blood`, `src/verify/{invariants,sim_models_tests}.blood` | Instant SwiftUI parser/runtime + stock apps; exhaustive `pkg/verify` formal proofs (`2,827` states / `34,971` transitions / `49,055` checks in `1 ms`). |

## Build & Verify

```bash
blood check
blood test                       # 105/105 passed (0 failed, 0 unsafe, 0 C FFI)
blood build --release -o bloodsim
./bloodsim --version             # BloodSim v1.0.0
./bloodsim doctor                # 9/9 toolchains OK
./bloodsim sdk audit             # 52/52 types, 40/40 key ABI symbols, 0 missing
./bloodsim sdk synth             # 116,639 unique symbols across 7 frameworks (~127 ms)
./bloodsim bench
./bloodsim verify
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
