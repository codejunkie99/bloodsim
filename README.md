# BloodSim

A fast, zero-`unsafe` **iOS Simulator rebuilt from scratch in [Blood](https://github.com/anomalyco/blood) (`v0.0.23`)** — compiling to a **`2.1 MB`** native Linux x86-64 ELF binary (`19,943` lines, `0` uses of `std.Unsafe`, `0` C FFI) with **`60/60`** passing tests and **`2,827` states / `49,055` property checks** formally verified via Blood's built-in `pkg/verify` model checker.

## Screenshots (Rendered on Linux x86-64 in `4 ms` per `804×1748` Frame)

| SwiftPulse (Dark Mode, after taps) | SwiftPulse (Light Mode) | iOS 27.2 SpringBoard | Pure-Blood ARM64 UIKit HLE (`fib(20) = 6765`) |
| :---: | :---: | :---: | :---: |
| ![SwiftPulse Dark](docs/screenshots/swiftpulse_dark.png) | ![SwiftPulse Light](docs/screenshots/swiftpulse_light.png) | ![SpringBoard](docs/screenshots/springboard.png) | ![ARM64 UIKit HLE](docs/screenshots/arm64_uikit.png) |

## Verified Live Benchmarks (Linux x86-64, 4 vCPU, Pure Zero-Unsafe Blood)

Measured with `./bloodsim bench`:

| Metric | Measured Result |
| :--- | :--- |
| **Native Binary Size** | **`2.1 MB`** self-contained Linux ELF (`19,943` LOC, zero `unsafe`) |
| **SwiftUI Cold-Start Parse + AST** | **`171 µs`** (`0.17 ms`) |
| **iPhone 17 Pro (`804×1748` RGBA8 Liquid Glass) Layout + Raster** | **`4 ms`** (~250 fps pure render) |
| **Total Cold-Start SwiftUI → Full PNG** | **`24 ms`** (`38.6 KB` PNG; `23.6 ms` over live HTTP Hub) |
| **Interactive Tap + `@State` Mutation + `@e1` Accessibility Tree** | **`10 µs / tap`** (100,000 taps/sec) |
| **Pure-Blood ARM64 CPU VM (`10×` recursive `fib(20)` + FP + Darwin `SVC` + UIKit HLE)** | **`2,190,900` instructions in `26.76 ms`** (**~81 MIPS** interpreted) |
| **Exhaustive Formal State-Space Verification (`device_lifecycle` + `mach_ipc` + `guest_vm_memory`)** | **`2,827` states · `34,971` transitions · `49,055` checks in `1 ms`** |

## Subsystems & Architecture

| Subsystem | Files | Capabilities |
| :--- | :--- | :--- |
| **Mach-O, Fat, Plist & `.ipa` Engine** | `src/macho/{macho,plist,bundle,macho_tests}.blood` | 64-bit Mach-O (`MH_MAGIC_64`/`MH_CIGAM_64`) & Fat 32/64 universal binary parser, `LC_SEGMENT_64`/`LC_LOAD_DYLIB`/`LC_BUILD_VERSION`/`LC_MAIN`/`LC_UUID`/`LC_CODE_SIGNATURE`/`LC_ENCRYPTION_INFO_64` (FairPlay check), **iOS Device → Simulator platform retagger**, XML + Apple Binary Plist (`bplist00`) decoder, `.app` bundle & in-memory `.ipa` inspector (`pkg/zip`). Verified against real Apple iOS 27.2 `RuntimeRoot` binaries (`launchctl`, `Health.app`, `AAUIViewService.app`) and freshly compiled Swift 6.4 / ObjC ARM64 Mach-O executables. (`14/14` tests) |
| **Pure-Blood ARM64 CPU & Darwin HLE VM** | `src/arm64/{asm,cpu,darwin,arm64_tests}.blood` | Full AArch64 instruction encoder & `@overflow(wrap)` decoder/executor (ALU, NZCV flags, bitfields, `CSEL`, branches `B`/`BL`/`B.cond`/`CBZ`/`TBZ`/`RET`, `ADR`/`ADRP`, `LDR`/`STR`/`LDP`/`STP`, scalar FP `FADD`/`FMUL`/`FCMP`/`SCVTF`/`FCVTZS`), bounded `GuestMem`, 64-bit Mach-O segment loader, Darwin `SVC #0x80` syscalls (`exit`, `write`, `getpid`, `mmap`, `sysctl`, `mach_absolute_time`), bounded FIFO Mach IPC ports, and HLE `objc_msgSend`/UIKit traps (`SVC #0x100..#0x1FF`). (`12/12` tests) |
| **SwiftUI Parser, `@State` Runtime & Stock Apps** | `src/swiftui/{state,parser,stock_apps,swiftui_tests}.blood` | Lexer & recursive-descent SwiftUI parser (`@main App`, `View`, `@State`, `NavigationStack`, `VStack`/`HStack`/`ZStack`/`List`/`ScrollView`/`ForEach`/`if`, `Text` with `\(expr)` interpolation, `Button`, `TextField`, `Toggle`, `Slider`, `ProgressView`, `Image(systemName:)`, `.glassEffect()` & modifiers), live state mutation engine, plus interactive iOS 27.2 SpringBoard, Settings, Calculator, Notes, and SwiftPulse showcase apps. (`11/11` tests) |
| **CoreAnimation Liquid Glass Renderer & AX Engine** | `src/render/{font,layout,raster,render_tests}.blood` | 2-pass layout engine across 7 Apple device specs (`iPhone 17 Pro`, `iPhone 17 Pro Max`, `iPhone 16`, `iPhone SE`, `iPad Pro 13-inch`, `Apple Watch Ultra 3`, `Apple TV 4K`), `@e1..@eN` Accessibility tree + hit-testing, SDF rounded display corners, Dynamic Island w/ lens ring, iOS 27 status bar, Liquid Glass translucent cards, 5×7 scalable font + 18 analytic SDF SF Symbols, `pkg/motion` spring curves, and `pkg/image` PNG encoding. (`8/8` tests) |
| **Formal Verification (`pkg/verify`)** | `src/verify/{invariants,sim_models_tests}.blood` | Exhaustive BFS + `pkg/verify` proofs (`verify.Model`, `verify.Temporal` liveness, `verify.Symmetric` folding, 7 mutation gates via `verify.breaks`, 650 PBT trials) proving Device Lifecycle safety/liveness, Mach IPC FIFO & dead-name safety, and Guest VM W^X & stack guard-page isolation. (`13/13` tests) |
| **Universal iOS Build Driver & Device Store** | `src/build/driver.blood`, `src/sim/store.blood` | Fast-path SwiftUI bundling (`<5 ms`), real **Swift 6.4** & **Objective-C/C** → `arm64-apple-ios` Mach-O cross-compilation on Linux (no Mac / no Apple ID via no-Xcode SDK overlays + `ld64.lld`), Rust `aarch64-apple-ios-sim` builds, Blood builds, and persistent `~/.bloodsim/devices/` containers (`simctl` lifecycle, push notifications, GPS, `os_log`). (`2/2` tests) |
| **Live Web Hub & AI-Agent Stdio MCP Server** | `src/hub/{html,server}.blood`, `src/mcp/server.blood`, `main.blood` | Pure-Blood HTTP/1.1 Interactive Web Simulator Studio (`bloodsim serve`) with clickable screen, live SwiftUI hot-reload editor, device switcher, Dark/Light toggle, and Accessibility inspector; plus official `pkg/mcp` stdio MCP server (`bloodsim mcp`) exposing 10 simulator tools. |

## Build & Quick Start

Requires [Blood](https://github.com/anomalyco/blood) (`v0.0.23+`) on Linux x86-64:

```sh
blood check
blood test
blood build bloodsim.main -o ./bloodsim
```

Run the CLI, ARM64 VM, Swift cross-compiler, benchmarks, Web Hub, or MCP server:

```sh
# Audit host toolchains (Blood, Swift 6.4.4, Clang, no-Xcode iOS SDK, Rust iOS, x86Sim)
./bloodsim doctor

# Run live benchmarks (SwiftUI cold-start, tap latency, ARM64 MIPS, formal proofs)
./bloodsim bench

# Run interactive SwiftUI app with simulated taps and capture iPhone 17 Pro PNG
./bloodsim run examples/SwiftPulse.swift --tap "Increment" --tap "Increment" --screenshot out.png

# Execute real ARM64 fib(20) + Darwin SVC + UIKit HLE binary in pure Blood
./bloodsim arm64-demo --screenshot arm64.png

# Cross-compile real Swift 6.4 or Objective-C into an ARM64 iOS Mach-O executable on Linux,
# inspect its segments/dylibs, and retag PLATFORM_IOS -> PLATFORM_IOSSIMULATOR
./bloodsim build examples/hello_ios.swift --mode arm64 --out build/
./bloodsim inspect build/hello_ios.app
./bloodsim retag build/hello_ios.app/hello_ios build/hello_ios_sim

# Run exhaustive formal state-space verification (2,827 states / 49,055 checks)
./bloodsim verify

# Launch the interactive Web Simulator Hub (clickable iPhone + live SwiftUI hot-reload)
./bloodsim serve --port 7480 --swift examples/SwiftPulse.swift

# Start the stdio MCP server for AI coding agents (10 tools)
./bloodsim mcp
```
