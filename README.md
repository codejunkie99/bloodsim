# BloodSim

**Zero-unsafe iOS Simulator engine in Blood + Native GPU [`anomalyco/rune`](https://github.com/anomalyco/rune) Multi-Phone Studio for Linux & macOS.**

BloodSim pairs a native GPU desktop studio (`#![forbid(unsafe_code)]`, zero Electron, zero WebView — **Apple Metal** on macOS, **Vulkan** on Linux) with two real Apple simulator backends:
- **macOS (Apple Silicon & Intel):** Native **Xcode CoreSimulator (`xcrun simctl`)** with zero-PNG uncompressed BMP streaming, BSD `ps` live process telemetry, `SIGSTOP`/`SIGCONT` warm standby, native `xcrun --sdk iphonesimulator swiftc` builds, and optional `idb` in-window touch/AX.
- **Linux x86-64:** Unmodified Apple **iOS 27.2 ARM64** simulator runtimes (via Darling XNU + `dynarmic` JIT/AOT + `vkmtl`/`mtlvk` Metal-to-Vulkan + `SFBR`/`SIMHID`/`SIMAX`), pure zero-unsafe Blood CLI/Web Hub, zero-Xcode SwiftUI compiler with ~188 ms live ARM64 hot-reload, and an 18-tool MCP server.

![BloodSim Native GPU Rune Studio running live Apple iOS 27.2 on iPhone 17 Pro](docs/screenshots/bloodsim_rune_studio.png)

---

## Highlights

- **Native GPU Desktop Studio (`rune-app/`)** — Built in Rust 2024 on `anomalyco/rune` + `rune-kit` (`#![forbid(unsafe_code)]`). Runs natively on **macOS (Apple Metal + CoreSimulator)** and **Linux (Vulkan + `SFBR`/`SIMHID`/`SIMAX`)** with ~66 MB RSS and zero browser/Electron runtime.
- **Multi-Phone Fleet & 85-Model Apple Catalog** — Authentic per-model hardware chassis for **iPhone 18 Pro Max**, **iPhone 17 Pro**, **iPhone Air**, **iPhone Duo** (foldable book-spine Cover + Unfolded Inner display toggle), **iPhone 16 Plus**, **iPhone 13 mini**, **iPhone SE (3rd gen)** (clickable Touch ID Home button), and **iPad Pro 11-inch (M5)**, plus a searchable `+ Add Phone / Device` modal.
- **Zero-Xcode SwiftUI SDK & ~188 ms ARM64 Hot-Reload** — On Linux, synthesizes an ABI-verified 52-type SwiftUI SDK audited against 116,639 exported symbols across 7 Apple frameworks (0 missing symbols) and pushes live `.dylib` hot-reload patches via `dlopen` while preserving `@State`. On macOS, compiles & installs directly via `xcrun --sdk iphonesimulator swiftc` + `simctl`.
- **Zero-Unsafe Core in Blood (`src/`)** — Direct pure-Blood port of [`x86Sim`](https://github.com/x86sim/x86sim)'s `SIMFB`, `SIMHID`, `SIMAX`, and `keymap` protocols (`0` `std.Unsafe`, `0` `extern "C"`), plus a zero-VM offline SwiftUI/ARM64 HLE backend (`--backend blood`) for 81 ms headless CI renders and an 18-tool stdio MCP server.

---

## Studio Gallery

| Multi-Phone Fleet Grid | 85-Model Apple Device Catalog |
|---|---|
| ![Fleet Grid](docs/screenshots/bloodsim_rune_fleet.png) | ![Add Real Apple Device Modal](docs/screenshots/bloodsim_rune_add_phone.png) |

| iPhone Duo — Folded Cover (`1398×2034 @3x`) | iPhone Duo — Unfolded Inner (`2853×2007 @3x`) |
|---|---|
| ![iPhone Duo Folded](docs/screenshots/bloodsim_rune_duo_folded.png) | ![iPhone Duo Unfolded](docs/screenshots/bloodsim_rune_duo_unfolded.png) |

| Zero-Xcode SwiftUI Develop & Live Preview |
|---|
| ![Develop Hot-Reload Studio](docs/screenshots/bloodsim_rune_develop.png) |

---

## Supported Devices & Chassis Profiles

All standard iPhone and iPad models share the local runtime (`Xcode CoreSimulator` on macOS, or `iOS 27.2 (24B8117)` via `fuse-overlayfs` at ~18 MB per container on Linux). On Linux, **iPhone Duo** (`iPhone19,4` / `V68`) uses Apple's dedicated iOS 27.2 Duo build (`24B91016s`, fetchable in-app or via `x86sim runtime fetch 24B91016s`).

| Model | Identifier | Resolution | Logical Points | Hardware Chassis |
|---|---|---|---|---|
| **iPhone 18 Pro Max** | `iPhone19,3` | `1320 × 2868 @3x` | `440 × 956 pt` | Dynamic Island · Titanium |
| **iPhone 17 Pro** | `iPhone18,1` | `1206 × 2622 @3x` | `402 × 874 pt` | Dynamic Island · Titanium |
| **iPhone Air** | `iPhone18,4` | `1260 × 2736 @3x` | `420 × 912 pt` | Ultra-Thin Titanium |
| **iPhone Duo** *(Foldable)* | `iPhone19,4` | `1398 × 2034` / `2853 × 2007 @3x` | `466 × 678` / `951 × 669 pt` | Book-Fold Spine & Open Inner |
| **iPhone 16 Plus** | `iPhone17,4` | `1290 × 2796 @3x` | `430 × 932 pt` | Dynamic Island |
| **iPhone 13 mini** | `iPhone14,4` | `1080 × 2340 @3x` | `360 × 780 pt` | Classic Sensor Notch |
| **iPhone SE (3rd gen)** | `iPhone14,6` | `750 × 1334 @2x` | `375 × 667 pt` | Classic Forehead & Touch ID |
| **iPad Pro 11-inch (M5)** | `iPad17,1` | `1668 × 2420 @2x` | `834 × 1210 pt` | iPadOS Aluminum Slate |
| **+ 77 more profiles** | `simctl` / `devicetypes-a64.json` | iPhone 11–18, iPad, Watch, TV, Vision | Auto-scaled | Searchable `+ Add Phone` modal |

---

## Architecture

```mermaid
flowchart LR
    M["macOS Xcode CoreSimulator\n(xcrun simctl · Metal · optional idb)"]
    L["Linux x86Sim Runtime\n(Apple iOS 27.2 · Darling · dynarmic · mtlvk)"]
    B["Cross-Platform Bridge\n(sim_bridge.rs + macos_sim.rs)"]
    D["Native GPU Rune Studio\n(rune-app/ · Rust 2024 · Metal / Vulkan)"]
    E["BloodSim Core CLI, Web Hub & MCP\n(src/ · Zero-Unsafe Blood)"]

    M --> B
    L --> B
    B --> D
    L --> E
```

### Repository Layout

```text
bloodsim/
├── rune-app/                 # Native GPU anomalyco/rune desktop studio (#![forbid(unsafe_code)])
│   └── src/
│       ├── main.rs           # AppSpec, named headless scenes, and cross-platform Rune tests
│       ├── view.rs           # 3-pane studio shell, multi-phone sidebar, Develop live preview
│       ├── devices.rs        # Per-model hardware chassis (incl. Duo fold/unfold), Fleet Grid, modal
│       ├── inspector.rs      # Live Memory/CPU/GPU/Processes/AX/Features/Limits inspector
│       ├── sim_bridge.rs     # Cross-platform dispatcher + Linux SFBR/SIMHID/SIMAX/proc backend
│       ├── macos_sim.rs      # Native macOS CoreSimulator (xcrun simctl, BMP stream, BSD ps, idb, swiftc)
│       ├── state.rs          # Reactive state & background live framebuffer/telemetry poller
│       ├── desktop.rs        # OS menus, shortcuts (⌘1–8, ⌘N, ⌘G, ⌘K), keyboard forwarding
│       └── theme.rs          # Obsidian Carbon tokens & 16pt stroke SVG icon set
├── src/                      # Pure zero-unsafe Blood core engine (0 std.Unsafe, 0 extern "C")
│   ├── x86sim/               # Direct port of x86Sim SIMFB, SIMHID, SIMAX, keymap, perf/AOT/standby
│   ├── sdk/                  # Zero-Xcode .tbd v4/v5 parser & 52-type SwiftUI ABI SDK synthesizer
│   ├── reload/               # ~188 ms incremental ARM64 .dylib hot-reload pipeline
│   ├── build/                # Zero-Xcode Swift/ObjC/C/Rust/Blood → signed ARM64 .app driver
│   ├── hub/                  # Zero-PNG raw RGBA streaming Web Studio & multi-phone REST API
│   ├── mcp/                  # 18-tool stdio MCP server (10 sim_* + 8 apple_*)
│   ├── arm64/, macho/, render/, swiftui/, verify/  # Offline zero-VM engine & formal proofs
├── assets/                   # 52-type SwiftUI.swift SDK, HotReloadHost.swift, Inter fonts
├── examples/                 # HyperPulse.swift, HotReloadDemo.swift, BloodPulseApple.swift
└── scripts/                  # run-bloodsim-rune.sh (macOS + Linux) & run-bloodsim-local.sh
```

---

## Quick Start

### macOS (Apple Silicon & Intel — Native Metal + CoreSimulator)

Prerequisites: **Xcode** (with an iOS Simulator runtime installed) and **Rust 2024 (`cargo`)**.

```bash
git clone https://github.com/codejunkie99/bloodsim
cd bloodsim
./scripts/run-bloodsim-rune.sh
```

- Automatically discovers all your Xcode CoreSimulator devices (`xcrun simctl list`), renders the studio natively on **Apple Metal**, streams live uncompressed BMP frames, and supports boot/stop/restart/freeze, Dark/Light appearance, GPS spoofing, app launching, Retina screenshots, live guest process/RAM profiling, and native `swiftc` Develop hot-reload out of the box.
- *(Optional)* For direct click/swipe/button/keyboard & accessibility inspection directly inside the BloodSim window (without opening `Simulator.app`), install Facebook's `idb`:
  ```bash
  brew tap facebook/fb && brew install idb-companion && pip3 install fb-idb
  ```
- You can also open the active device directly in Apple's `Simulator.app` anytime from the `...` top-bar menu or Advanced inspector drawer.

### Linux (x86-64 — Native Vulkan + Apple iOS 27.2 via `x86Sim`)

Prerequisites: **Linux x86-64** with Vulkan (or `llvmpipe`), **Rust 2024 (`cargo`)**, **Blood compiler (`v0.0.23+`)**, and local **`x86Sim`** runtime (`Darling` + `dynarmic` + `mtlvk` + Apple `iOS 27.2.simruntime`) for `--backend apple`.

#### 1. Launch Native GPU `Rune` Studio

```bash
# Run headless Rune UI & CoreSimulator parser tests
cd rune-app && cargo test

# Build release binary and launch native GPU BloodSim Studio
./scripts/run-bloodsim-rune.sh
```

#### 2. Build & Verify Pure-Blood Core Engine

```bash
blood check
blood test                        # 109 / 109 passed (0 unsafe, 0 C FFI)
blood build --release -o bloodsim

./bloodsim doctor                 # Verify local Swift/LLVM/rcodesign/x86Sim toolchain
./bloodsim sdk audit              # Audit 52-type SwiftUI SDK against iOS 27.2 runtime
./scripts/run-bloodsim-local.sh   # Launch pure-Blood Web Hub + live SFBR RGBA stream
```

#### 3. CLI & AI Agent Workflows

```bash
# Build, sign, install, launch, tap by accessibility label, and capture on real iOS 27.2
./bloodsim apple run bloodapple examples/HyperPulse.swift \
  --bundle-id com.bloodsim.hyperpulse \
  --tap "Boost Pulse" \
  --screenshot hyperpulse.png --frame

# Sub-second live ARM64 SwiftUI hot-reload (same PID, preserves @State)
./bloodsim apple reload bloodapple /tmp/patch.swift
./bloodsim apple watch bloodapple /tmp/patch.swift

# Live device management, telemetry, AOT cache, and ~2 ms warm standby
./bloodsim apple list
./bloodsim apple perf bloodapple --json
./bloodsim apple aot-update bloodapple
./bloodsim apple pause bloodapple
./bloodsim apple resume bloodapple

# Offline zero-VM SwiftUI render (81 ms, no runtime needed)
./bloodsim run examples/BloodPulseApple.swift --screenshot pulse.png --frame

# 18-tool stdio MCP server for AI coding agents
./bloodsim mcp --device bloodapple
```

---

## Verified Benchmarks & Safety

| Metric | Result |
|---|---|
| Unsafe code | **`0` `std.Unsafe` / `0` `extern "C"`** in Blood · **`#![forbid(unsafe_code)]`** in `rune-app/` |
| Automated tests | **`109 / 109`** Blood tests + **`3 / 3`** Rune headless & CoreSimulator tests |
| Desktop studio footprint | **`65.8 MB`** peak RSS (`1440×900 @1x`) · **`29.3 MB`** RSS Blood Web Hub (`0.0%` idle CPU) |
| SwiftUI ABI audit | **52 types** · **116,639** symbols across 7 Apple frameworks (**`0` missing**, `127 ms`) |
| Live ARM64 hot-reload | **`~188 ms`** host compile/sign + **`~2.5 ms`** in-app `dlopen` swap |
| AOT cold-boot speedup | **`55.42 s` → `23.22 s`** (**`2.39×` faster**) |
| Live `SFBR` RGBA blit | **`17–27 ms`** (`603×1311`, zero PNG encode) · **`0.4 ms`** `304 Not Modified` |
| Warm standby freeze / wake | **`~2 ms`** (`0%` idle CPU via `SIGSTOP`/`SIGCONT`) |

---

## License & Assets

- Bundled typography uses SIL OFL-licensed `Inter` ([`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt)).
- No Apple copyrighted binaries, frameworks, or system fonts are redistributed in this repository. Apple simulator runtimes are read dynamically from the local machine's Xcode CoreSimulator (macOS) or `x86Sim` installation (Linux).
- Host protocol layer ports and interops with the open-source [`x86Sim`](https://github.com/x86sim/x86sim) runtime; desktop UI is built with [`anomalyco/rune`](https://github.com/anomalyco/rune).
