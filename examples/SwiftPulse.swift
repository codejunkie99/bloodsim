import SwiftUI

@main
struct SwiftPulseApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}

struct ContentView: View {
    @State private var count = 3
    @State private var turboMode = true
    @State private var progress = 68
    @State private var deviceTag = "iPhone 17 Pro"

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 14) {
                HStack(spacing: 12) {
                    Image(systemName: "bolt.fill")
                        .font(.title)
                        .foregroundStyle(.orange)
                    VStack(alignment: .leading, spacing: 4) {
                        Text("BloodSim SwiftUI")
                            .font(.title2)
                            .bold()
                        Text("Zero-VM Linux iOS Simulator")
                            .font(.caption)
                            .foregroundStyle(.gray)
                    }
                }
                .padding(16)
                .glassEffect()
                .cornerRadius(20)

                VStack(alignment: .leading, spacing: 10) {
                    Text("Live Counter: \(count)")
                        .font(.headline)
                        .accessibilityIdentifier("counter_label")
                    ProgressView(value: progress, total: 100)
                    HStack(spacing: 12) {
                        Button("Decrement") {
                            count -= 1
                        }
                        .accessibilityIdentifier("btn_dec")
                        .background(.gray)
                        .cornerRadius(12)

                        Button("Increment") {
                            count += 1
                            progress += 5
                        }
                        .accessibilityIdentifier("btn_inc")
                        .background(.blue)
                        .cornerRadius(12)
                    }
                }
                .padding(16)
                .glassEffect()
                .cornerRadius(18)

                VStack(alignment: .leading, spacing: 10) {
                    Toggle("Turbo AOT Rendering", isOn: $turboMode)
                        .accessibilityIdentifier("toggle_turbo")
                    Divider()
                    TextField("Device Label", text: $deviceTag)
                        .accessibilityIdentifier("input_tag")
                    Text("Mode: \(turboMode ? "TURBO" : "STANDARD") • \(deviceTag)")
                        .font(.caption)
                        .foregroundStyle(.blue)
                }
                .padding(16)
                .glassEffect()
                .cornerRadius(18)

                Spacer()

                Button("Reset State") {
                    count = 0
                    progress = 20
                }
                .frame(maxWidth: .infinity)
                .accessibilityIdentifier("btn_reset")
                .background(.red)
                .cornerRadius(14)
            }
            .padding(18)
            .navigationTitle("SwiftPulse")
        }
    }
}
