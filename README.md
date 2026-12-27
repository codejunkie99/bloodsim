# BloodSim

**Zero-unsafe iOS 27.2 Simulator engine in Blood + Native GPU [`anomalyco/rune`](https://github.com/anomalyco/rune) Multi-Phone Studio for Linux.**

BloodSim runs unmodified Apple **iOS 27.2 ARM64** simulator runtimes on Linux x86-64 (via Darling XNU + `dynarmic` JIT/AOT + `vkmtl`/`mtlvk` Metal-to-Vulkan + `SFBR`/`SIMHID`/`SIMAX`) behind a native GPU desktop studio (`#![forbid(unsafe_code)]`, zero Electron, zero WebView), a pure zero-unsafe Blood CLI/Web Hub, a zero-Xcode SwiftUI compiler with ~188 ms live ARM64 hot-reload, and an 18-tool MCP server.

![BloodSim Native GPU Rune Studio running live Apple iOS 27.2 on iPhone 17 Pro](docs/screenshots/bloodsim_rune_studio.png)

---

## Highlights

- **Native GPU Desktop Studio (`rune-app/`)** — Built in Rust 2024 on `anomalyco/rune` + `rune-kit` (`#![forbid(unsafe_code)]`). Streams Apple's `SFBR` shared-memory ring directly into GPU `rune::Pixels`, forwards continuous touch drag, hardware buttons, and keyboard input over `SIMHID`, overlays live `SIMAX` accessibility trees, and profiles live `/proc` + `mtlvk` Vulkan telemetry.
- **Multi-Phone Fleet & 85-Model Apple Catalog** — Authentic per-model hardware chassis for **iPhone 18 Pro Max**, **iPhone 17 Pro**, **iPhone Air**, **iPhone Duo** (foldable book-spine Cover + Unfolded Inner display toggle), **iPhone 16 Plus**, **iPhone 13 mini**, **iPhone SE (3rd gen)** (clickable Touch ID Home button), and **iPad Pro 11-inch (M5)**, plus a searchable 85-model `+ Add Phone / Device` modal sharing a single `iOS 27.2.simruntime` (~18 MB per container).
- **Zero-Xcode SwiftUI SDK & ~188 ms ARM64 Hot-Reload** — Synthesizes an ABI-verified 52-type SwiftUI SDK audited against 116,639 exported symbols across 7 Apple frameworks (0 missing symbols), compiles signed ARM64 `.app` bundles, and pushes live `.dylib` hot-reload patches via `dlopen` on the same running PID while preserving `@State`.
- **Zero-Unsafe Core in Blood (`src/`)** — Direct pure-Blood port of [`x86Sim`](https://github.com/x86sim/x86sim)'s `SIMFB`, `SIMHID`, `SIMAX`, and `keymap` protocols (`0` `std.Unsafe`, `0` `extern "C"`), plus a zero-VM offline SwiftUI/ARM64 HLE backend (`--backend blood`) for 81 ms headless CI renders and an 18-tool stdio MCP server.

---

## Studio Gallery

| Multi-Phone Fleet Grid | 85-Model Apple Device Catalog |
|---|---|
| ![Fleet Grid](docs/screenshots/bloodsim_rune_fleet.png) | ![Add Real Apple Device Modal](docs/screenshots/bloodsim_rune_add_phone.png) |

| iPhone Duo — Folded Cover (`1398×2034 @3x`) | iPhone Duo — Unfolded Inner (`2853×2007 @3x`) |
|---|---|
| ![iPhone Duo Folded](docs/screenshots/bloodsim_rune_duo_folded.png) | ![iPhone Duo Unfolded](docs/screenshots/bloodsim_rune_duo_unfolded.png) |

| Zero-Xcode SwiftUI Develop & Live `SFBR` Preview |
|---|
| ![Develop Hot-Reload Studio](docs/screenshots/bloodsim_rune_develop.png) |

---

## Supported Devices & Chassis Profiles

All standard iPhone and iPad models share the local `iOS 27.2 (24B8117)` runtime via `fuse-overlayfs` (~18 MB per container). **iPhone Duo** (`iPhone19,4` / `V68`) uses Apple's dedicated iOS 27.2 Duo build (`24B91016s`, fetchable in-app or via `x86sim runtime fetch 24B91016s`).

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
| **+ 77 more profiles** | `devicetypes-a64.json` | iPhone 11–18, iPad, Watch, TV, Vision | Auto-scaled | Searchable `+ Add Phone` modal |

---

## Architecture

```mermaid
flowchart LR
    A["Apple iOS 27.2.simruntime\n(ARM64 Mach-O · SpringBoard / UIKit / SwiftUI)"]
    B["Darling XNU + dynarmic JIT/AOT\n+ vkmtl / mtlvk Metal→Vulkan"]
    C["SFBR Ring · SIMHID · SIMAX\n/proc & mtlvk Telemetry"]
    D["Native GPU Rune Studio\n(rune-app/ · Rust 2024)"]
    E["BloodSim Core CLI, Web Hub & MCP\n(src/ · Zero-Unsafe Blood)"]

    A --> B --> C
    C --> D
    C --> E
```

### Repository Layout

```text
bloodsim/
├── rune-app/                 # Native GPU anomalyco/rune desktop studio (#![forbid(unsafe_code)])
│   └── src/
│       ├── main.rs           # AppSpec, named headless scenes, and Rune Runtime UI tests
│       ├── view.rs           # 3-pane studio shell, multi-phone sidebar, Develop live preview
│       ├── devices.rs        # Per-model hardware chassis (incl. Duo fold/unfold), Fleet Grid, 85-model modal
│       ├── inspector.rs      # Live Memory/CPU/GPU/Processes/SIMAX/Features/Limits inspector
│       ├── sim_bridge.rs     # Direct SFBR reader, SIMHID/SIMAX Unix sockets, /proc & mtlvk sampler
│       ├── state.rs          # Reactive state & background SFBR/telemetry poller
│       ├── desktop.rs        # OS menus, shortcuts (⌘1–8, ⌘N, ⌘G, ⌘K), HID keyboard forwarding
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
└── scripts/                  # run-bloodsim-rune.sh & run-bloodsim-local.sh launchers
```

---

## Quick Start

### Prerequisites
- **Linux x86-64** with Vulkan (or `llvmpipe` software Vulkan)
- **Rust 2024 toolchain** (`cargo`) for the native GPU Rune desktop app
- **Blood compiler (`v0.0.23+`)** for building the pure-Blood `bloodsim` CLI & Web Hub
- **Local `x86Sim` runtime** (`Darling` + `dynarmic` + `mtlvk` + Apple `iOS 27.2.simruntime`) when running real Apple iOS devices (`--backend apple`)

### 1. Launch Native GPU `Rune` Studio

```bash
# Run headless Rune UI tests (multi-phone switching, iPhone Duo fold/unfold, Fleet Grid, 85-model modal)
cd rune-app && cargo test

# Build release binary and launch native GPU BloodSim Studio
./scripts/run-bloodsim-rune.sh
```

### 2. Build & Verify Pure-Blood Core Engine

```bash
blood check
blood test                        # 109 / 109 passed (0 unsafe, 0 C FFI)
blood build --release -o bloodsim

./bloodsim doctor                 # Verify local Swift/LLVM/rcodesign/x86Sim toolchain
./bloodsim sdk audit              # Audit 52-type SwiftUI SDK against iOS 27.2 runtime
./scripts/run-bloodsim-local.sh   # Launch pure-Blood Web Hub + live SFBR RGBA stream
```

### 3. CLI & AI Agent Workflows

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
| Automated tests | **`109 / 109`** Blood tests + **`2 / 2`** Rune headless `Runtime` UI tests |
| SwiftUI ABI audit | **52 types** · **116,639** symbols across 7 Apple frameworks (**`0` missing**, `127 ms`) |
| Live ARM64 hot-reload | **`~188 ms`** host compile/sign + **`~2.5 ms`** in-app `dlopen` swap |
| AOT cold-boot speedup | **`55.42 s` → `23.22 s`** (**`2.39×` faster**) |
| Live `SFBR` RGBA blit | **`17–27 ms`** (`603×1311`, zero PNG encode) · **`0.4 ms`** `304 Not Modified` |
| Warm standby freeze / wake | **`~2 ms`** (`0%` idle CPU via `SIGSTOP`/`SIGCONT`) |

---

## License & Assets

- Bundled typography uses SIL OFL-licensed `Inter` ([`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt)).
- No Apple copyrighted binaries, frameworks, or system fonts are redistributed in this repository. Apple simulator runtimes are read dynamically from the local machine's `x86Sim` installation.
- Host protocol layer ports and interops with the open-source [`x86Sim`](https://github.com/x86sim/x86sim) runtime; desktop UI is built with [`anomalyco/rune`](https://github.com/anomalyco/rune).
