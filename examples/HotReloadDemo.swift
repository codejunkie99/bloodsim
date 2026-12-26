import SwiftUI

// ============================================================================
// BloodSim Live Sub-Second SwiftUI Hot-Reload Demo (ARM64 iOS 27.2)
// ============================================================================
// Build with zero-Xcode Swift 6.4.4:
//   swiftui-build.sh -o HotReloadDemo assets/reload/HotReloadHost.swift examples/HotReloadDemo.swift
//
// How live hot-reload works (NO reinstall, NO relaunch, @State preserved):
// 1. Launch HotReloadDemo on `bloodapple` (real Apple iOS 27.2 ARM64).
// 2. Tap "Boost Pulse +1" to mutate live @State (`pulses`, `boosts`).
// 3. Compile & stage a tiny ARM64 `.dylib` patch (`bloodsim.reload.compile_and_push_patch`):
//      @_cdecl("bloodsim_hot_revision") public func bloodsim_hot_revision() -> Int32 { 1 }
//      @_cdecl("bloodsim_hot_state") public func bloodsim_hot_state(_ b: UnsafeMutablePointer<UInt8>, _ c: Int32) -> Int32 { ... }
//      @_cdecl("bloodsim_hot_action") public func bloodsim_hot_action(_ id: Int32, _ v: Int32, _ t: Int32) -> Int32 { id == 2 ? 72 : v + 10 }
// 4. Within 100ms, HotReloadHost loads `patch_<N>.dylib` via `dlopen` + `dlsym`,
//    swaps the UI snapshot & live ARM64 action callback, and bumps `@State var revision`,
//    immediately re-rendering SwiftUI in-place while keeping `pulses` and `boosts`!

struct ContentView: View {
    @State var revision: Int = 0
    @State var pulses: Int = 72
    @State var boosts: Int = 0

    var body: some View {
        let snap = HotReloadHost.shared.bind { newRev in
            self.revision = newRev
        }
        let accent = hotReloadColor(snap.accent)
        let metricText = HotReloadHost.shared.formatMetric(value: pulses, taps: boosts)

        return VStack(spacing: 16) {
            VStack(spacing: 6) {
                Image(systemName: snap.iconName)
                    .font(.largeTitle)
                    .foregroundColor(accent)
                Text(snap.title)
                    .font(.largeTitle)
                    .foregroundColor(.primary)
                Text(snap.subtitle)
                    .font(.body)
                    .foregroundColor(.gray)
                Text("\(snap.badge) · Rev \(revision)")
                    .font(.headline)
                    .foregroundColor(accent)
            }
            VStack(spacing: 6) {
                Text(metricText)
                    .font(.largeTitle)
                    .foregroundColor(accent)
                Text("Preserved @State · Taps: \(boosts) · Reloads: \(snap.reloadCount)")
                    .font(.body)
                    .foregroundColor(.gray)
            }
            VStack(spacing: 12) {
                Button(snap.primaryActionTitle) {
                    pulses = HotReloadHost.shared.invokeAction(
                        actionId: 1,
                        currentValue: pulses,
                        taps: boosts
                    )
                    boosts += 1
                }
                Button(snap.secondaryActionTitle) {
                    pulses = HotReloadHost.shared.invokeAction(
                        actionId: 2,
                        currentValue: pulses,
                        taps: boosts
                    )
                    boosts = 0
                }
            }
            List {
                Text(snap.row1)
                    .font(.headline)
                    .foregroundColor(.primary)
                Text(snap.row2)
                    .font(.body)
                    .foregroundColor(.blue)
                Text(snap.row3)
                    .font(.body)
                    .foregroundColor(.green)
                Text(snap.row4)
                    .font(.body)
                    .foregroundColor(accent)
            }
        }
        .padding(16)
    }
}

@main
struct HotReloadDemoApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
