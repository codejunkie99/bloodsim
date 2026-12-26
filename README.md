# BloodSim — Zero-Unsafe iOS Simulator in Blood + Direct `x86Sim` Open-Source Port

**BloodSim (`v0.2.1`)** is a **`28,709` LOC**, **zero-`unsafe`**, **zero-C-FFI** iOS Simulator built in **Blood (`v0.0.23`)** as a single **`2.4 MB`** native Linux ELF binary (`bloodsim`).

It unifies two complementary backends under one CLI, interactive Web Hub, and MCP server:
1. **Direct Open-Source Port of [`x86Sim`](https://github.com/x86sim/x86sim)'s Host Protocol Layer (`--backend apple`, `bloodsim apple ...`)** — pure-Blood 1-to-1 port of `x86Sim`'s `ring.rs` (`SIMFB`), `hid.rs` (`SIMHID`), `keymap.rs`, `framecheck.rs`, `rundir.rs`, and `SIMAX` JSON protocol driving Apple's real unmodified **iOS 27.2 (`24B8117`) Simulator Runtime** on Linux x86-64, with one-command zero-Xcode ARM64 SwiftUI compilation (`1.54 s`), simulator `.app` conversion/signing, installation, launching, and live `SIMAX` label tapping.
2. **Pure-Blood Instant Native iPhone 17 Pro Engine (`--backend blood`)** — zero-VM SwiftUI + ARM64/Darwin HLE runtime running the exact same `.swift` apps in **`81 ms`**, featuring a pure-Blood SFNT TrueType `glyf` vector font engine (`Inter`), silky iOS 27 silk-fold mesh wallpapers, real 2-pass Gaussian backdrop-blurred Liquid Glass, **20 bespoke analytic-SDF continuous-squircle Apple icons**, authentic Apple HIG stock apps, and a brushed Natural Titanium **iPhone 17 Pro** hardware chassis (`--frame`).

## Architecture

| Subsystem | Files | Highlights |
|---|---|---|
| **Direct `x86Sim` Port** | `src/x86sim/{simfb,simhid,keymap,framecheck,bridge,x86sim_tests}.blood` | `SFBR` shared-memory frame ring reader + seqlock retry + rotation/downscale + motion sampling, `SIMHID` line protocol + 4% edge rule + cubic ease-out swipe + USB HID Page `0x07` keymap, `SIMAX` JSON → `AxNode` + label tapper, `DARLING_VIEW` `sim.env` discovery, app install/launch/run. |
| **Zero-Xcode ARM64 Build Driver** | `src/build/{driver,build_tests}.blood` | Compiles `.swift` / `.m` / `.c` / Rust / Blood into full-screen (`UILaunchScreen`) signed ARM64 `PLATFORM_IOSSIMULATOR` `.app` bundles on Linux (`1.54 s`, verified by BloodSim's Mach-O parser) + 9/9 `bloodsim doctor` audit. |
| **Pure-Blood TrueType** | `src/render/{truetype,ttf_tests}.blood` | Pure SFNT `glyf` quadratic Bézier vector rasterizer (cmap fmt 4/12, recursive compound glyphs, trapezoidal scanline AA, O(1) glyph cache; `1.20 ms` / 100 strings). |
| **iOS 27 Graphics & SpringBoard** | `src/render/{ios_icons,springboard,raster,layout,font}.blood` | Silky Dark/Light wallpapers, 2-pass Gaussian Liquid Glass, 20 unique continuous-squircle (`|x|^4.6+|y|^4.6=1`) Apple icons, exact `402×874 pt` SpringBoard + Weather widget + Dock, Natural Titanium iPhone 17 Pro hardware frame. |
| **Mach-O / Plist / `.app` / `.ipa`** | `src/macho/{macho,plist,bundle}.blood` | 64-bit Mach-O & Fat 32/64 parser, FairPlay detection, `PLATFORM_IOS → PLATFORM_IOSSIMULATOR` retagger, XML + `bplist00` decoder. |
| **ARM64 CPU + Darwin + UIKit HLE** | `src/arm64/{asm,cpu,darwin}.blood` | Pure-Blood `@overflow(wrap)` AArch64 interpreter (~69–81 MIPS), Darwin `SVC #0x80`, bounded FIFO Mach IPC, HLE `objc_msgSend`/UIKit (`touchHLE`-inspired 64-bit HLE). |
| **SwiftUI Runtime & Stock Apps** | `src/swiftui/{state,parser,stock_apps}.blood` | Live SwiftUI parser, `@State`, `\(interp)`, interactive SpringBoard, Apple Calculator, Settings, Notes, `examples/SwiftPulse.swift`, and `examples/BloodPulseApple.swift`. |
| **Formal Verification** | `src/verify/{invariants,sim_models_tests}.blood` | Exhaustive `pkg/verify` state-space proofs (`2,827` states / `34,971` transitions / `49,055` checks in `1 ms`). |
| **Web Hub & MCP Server** | `src/hub/{server,html}.blood`, `src/mcp/server.blood` | Pure-Blood HTTP/1.1 interactive browser simulator (Pure-Blood + Apple iOS 27.2 backend switcher + Titanium Frame toggle) & 10-tool stdio MCP server. |

## Build & Verify

```bash
blood check
blood test                       # 84/84 passed (0 failed, 0 unsafe, 0 C FFI)
blood build --release -o bloodsim
./bloodsim doctor                # 9/9 toolchains OK
./bloodsim bench
./bloodsim verify
```

## CLI Quick Reference

```bash
# One-command build -> convert -> install -> launch -> AX tap -> framed capture on REAL Apple iOS 27.2
./bloodsim apple run bloodapple examples/BloodPulseApple.swift \
  --bundle-id com.bloodsim.bloodpulse \
  --tap "Boost Pulse +1" --tap "Boost Pulse +1" --tap "Boost Pulse +1" \
  --screenshot docs/screenshots/apple_bloodpulse_live.png --frame

# Direct Blood port of x86Sim talking to real Apple iOS 27.2 runtime
./bloodsim apple list
./bloodsim apple launch bloodapple com.apple.Preferences
./bloodsim apple tap bloodapple "General"
./bloodsim apple ax bloodapple
./bloodsim apple screenshot bloodapple apple_live.png --frame --div 2

# Pure-Blood instant iPhone 17 Pro screenshots (81 ms, zero VM, Natural Titanium chassis)
./bloodsim run examples/BloodPulseApple.swift --tap "Boost Pulse +1" --screenshot pulse.png --frame
./bloodsim screenshot default docs/screenshots/springboard_dark_framed.png --app com.apple.springboard --appearance dark --frame
./bloodsim screenshot default docs/screenshots/calculator_framed.png --app com.apple.calculator --frame

# Interactive Web Simulator Hub & AI Agent MCP Server
./bloodsim serve --port 7480 --device default --swift examples/SwiftPulse.swift
./bloodsim mcp --device default
```

## License & Assets
- Bundled UI typography uses SIL OFL-licensed `Inter` (`assets/fonts/OFL-Inter.txt`). No Apple copyrighted binaries or system fonts are redistributed in this repository; Apple runtime frames are read dynamically from the local machine's `x86Sim` runtime when `--backend apple` is used.
