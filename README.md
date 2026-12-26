# BloodSim v1.1.0 — Zero-Unsafe iOS Simulator in Blood + Direct `x86Sim` Live Studio

**BloodSim (`v1.1.0`)** is a **~38k LOC**, **zero-`unsafe`**, **zero-C-FFI** iOS Simulator & Live Studio Hub built in **Blood (`v0.0.23`)** as a single **`2.9 MB`** native Linux ELF binary (`bloodsim`).

It drives Apple's **real unmodified iOS 27.2 (`24B8117`) ARM64 Simulator Runtime** on Linux x86-64 (via Darling XNU userns + `dynarmic` ARM64→x86-64 JIT/AOT + `vkmtl`/`mtlvk` Metal-to-Vulkan + `SFBR`/`SIMHID`/`SIMAX`) under one CLI, Live 3-Pane Obsidian Studio Hub, and 18-tool AI Agent MCP server:
1. **Direct Open-Source Port of [`x86Sim`](https://github.com/x86sim/x86sim)'s Host Protocol Layer (`--backend apple`, `bloodsim apple ...`)** — pure-Blood 1-to-1 port of `x86Sim`'s `ring.rs` (`SIMFB`), `hid.rs` (`SIMHID`), `keymap.rs`, `framecheck.rs`, `rundir.rs`, and `SIMAX` JSON protocol:
   - **Zero-Xcode iOS 27.2 SwiftUI ABI SDK Synthesizer (`src/sdk/synth.blood`, `assets/sdk/SwiftUI.swift`)**: 831-line, **52-type** (`26 @frozen`, `21 resilient`, `5 protocols`) ABI-verified SwiftUI SDK audited against **116,639** unique exported symbols across 7 Apple frameworks (`127 ms`, **0 missing symbols**). Builds rich apps like `examples/HyperPulse.swift` (`152` SwiftUI symbols, `0` missing) into signed ARM64 simulator `.app` bundles in **`1.36 s`**.
   - **Sub-Second Live ARM64 SwiftUI Hot-Reload (`src/reload/hotreload.blood`, `assets/reload/HotReloadHost.swift`)**: Incremental `swift-frontend -Onone` + `ld64.lld -dylib` + pure-Blood `retag_ios_to_simulator` + `rcodesign` + atomic staging pipeline delivering live ARM64 `.dylib` patches in **`~188 ms`** host time and **`~2.5 ms`** in-app `dlopen`+`dlsym` swap on real iOS 27.2 — **zero reinstall, zero relaunch, identical PID, full `@State` preservation**.
   - **AOT Cache Consolidation, FD Headroom, Live Process/GPU Profiler & Warm Standby (`src/x86sim/perf.blood`)**: Automated ARM64 AOT consolidation cutting cold boot from **`55.42 s` → `23.22 s`** (**`2.39×` faster**), live `fuse-overlayfs`/`darlingserver` FD headroom monitoring, live Linux `/proc` per-process RAM/CPU profiler, live `mtlvk` Metal-to-Vulkan GPU telemetry (`mtlvk.gpu` + `mtlvk.sock.state`), real `system.log` + `mtlvk.log` tailing, `features.json` inspection, and **`~2 ms`** warm-standby freeze/wake (`0%` idle CPU).
   - **Live 3-Pane Obsidian Studio Hub & 18-Tool MCP Server (`src/hub/{server,html}.blood`, `src/mcp/server.blood`)**: Auto-connects directly to real running Apple iOS 27.2 (`SFBR` + `SIMHID`) with **zero-PNG single-pass raw RGBA `<canvas>` streaming** (`GET /api/apple/frame.rgba?div=2` in **`17–27 ms`**; **`0.406 ms` `304 Not Modified`** when unchanged), **live continuous `SIMHID` touch streaming** (`POST /api/apple/touch` `down`/`move`/`up`), floating 3-pill vertical hardware rail, real per-process Memory/CPU bar table, live `SIMAX` overlay, `Develop` ARM64 hot-reload studio, and an **18-tool** stdio MCP server (`10 sim_*` + `8 apple_*`). Launch locally on any Vulkan Linux PC via `scripts/run-bloodsim-local.sh`.
2. **Pure-Blood Instant Native iPhone 17 Pro Engine (`--backend blood`)** — zero-VM SwiftUI + ARM64/Darwin HLE runtime running `.swift` apps in **`81 ms`** for offline/CI headless rendering.

## Architecture

| Subsystem | Files | Highlights |
|---|---|---|
| **Zero-Xcode SwiftUI SDK Synthesizer** | `src/sdk/{synth,sdk_tests}.blood`, `assets/sdk/SwiftUI.swift`, `examples/HyperPulse.swift` | Streaming O(N) `.tbd` v4/v5 parser (`116,639` unique symbols across 7 frameworks in `127 ms`), **52-type** ABI-verified `SwiftUI.swift` (0 missing symbols), cached `SwiftUI.swiftmodule` + `llvm-nm -u` ABI verification. |
| **Live ARM64 Hot-Reload** | `src/reload/{hotreload,reload_tests}.blood`, `assets/reload/HotReloadHost.swift`, `examples/HotReloadDemo.swift` | `~188 ms` incremental `.dylib` compile + pure-Blood simulator retag + ad-hoc sign + atomic `latest.txt` swap + `~2.5 ms` in-app `dlopen` preserving SwiftUI `@State` on the exact same PID. |
| **Performance, Telemetry, AOT & Warm Standby** | `src/x86sim/{perf,perf_tests}.blood` | `bloodsim apple perf`, live `/proc` per-process RAM/CPU profiler, live `mtlvk` Vulkan GPU bridge stats, `features.json`, `system.log`+`mtlvk.log` tail, FD headroom guard, `aot-update` (`2.39×` boot speedup), `~2 ms` `pause`/`resume`. |
| **Direct `x86Sim` Protocol Port** | `src/x86sim/{simfb,simhid,keymap,framecheck,bridge,x86sim_tests}.blood` | Single-pass `SFBR` shared-memory frame ring reader + seqlock retry + rotation/downscale + motion sampling, `SIMHID` wire protocol + live `touch down/move/up` + cubic ease-out swipe + USB HID Page `0x07` keymap, `SIMAX` JSON → `AxNode` + label tapper, `DARLING_VIEW` `sim.env` discovery. |
| **Zero-Xcode ARM64 Build Driver** | `src/build/{driver,build_tests}.blood` | Compiles `.swift` (using expanded 52-type `assets/sdk/SwiftUI.swift`) / `.m` / `.c` / Rust / Blood into full-screen (`UILaunchScreen`) signed ARM64 `PLATFORM_IOSSIMULATOR` `.app` bundles + 9/9 `bloodsim doctor` audit. |
| **Live Studio Hub & 18-Tool MCP** | `src/hub/{server,html}.blood`, `src/mcp/server.blood`, `scripts/run-bloodsim-local.sh` | Zero-PNG `frame.rgba` (`17 ms`) + `304` (`0.4 ms`), live `touch`/`tap`/`swipe`/`type`/`button`/`tap-ax`/`launch`/`processes`/`perf`/`logs`/`features`/`pause`/`resume`/`reload`, 3-pane obsidian Studio UI, and 18-tool stdio MCP server. |
| **Pure-Blood TrueType & iOS 27 UI** | `src/render/{truetype,ttf_tests,ios_icons,springboard,raster,layout,font}.blood` | Pure SFNT `glyf` quadratic Bézier vector rasterizer, silky Dark/Light wallpapers, 2-pass Gaussian Liquid Glass, 20 continuous-squircle Apple icons, exact `402×874 pt` SpringBoard, Natural Titanium iPhone 17 Pro frame. |
| **Mach-O / Plist / `.app` / `.ipa`** | `src/macho/{macho,plist,bundle,macho_tests}.blood` | 64-bit Mach-O & Fat 32/64 parser, FairPlay detection, `PLATFORM_IOS → PLATFORM_IOSSIMULATOR` retagger, XML + `bplist00` decoder. |
| **ARM64 CPU + Darwin + UIKit HLE** | `src/arm64/{asm,cpu,darwin,arm64_tests}.blood` | Pure-Blood `@overflow(wrap)` AArch64 interpreter (~69–81 MIPS), Darwin `SVC #0x80`, bounded FIFO Mach IPC, HLE `objc_msgSend`/UIKit. |
| **SwiftUI Runtime & Formal Proofs** | `src/swiftui/{state,parser,stock_apps,swiftui_tests}.blood`, `src/verify/{invariants,sim_models_tests}.blood` | Instant SwiftUI parser/runtime + stock apps; exhaustive `pkg/verify` formal proofs (`2,827` states / `34,971` transitions / `49,055` checks in `1 ms`). |

## Build & Verify

```bash
blood check
blood test                       # 109/109 passed (0 failed, 0 unsafe, 0 C FFI)
blood build --release -o bloodsim
./bloodsim doctor                # 9/9 toolchains OK
./bloodsim sdk audit             # 52/52 types, 40/40 key ABI symbols, 0 missing
./bloodsim sdk synth             # 116,639 unique symbols across 7 frameworks (~127 ms)
./scripts/run-bloodsim-local.sh  # Boot real Apple iOS 27.2 + open live BloodSim Studio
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
