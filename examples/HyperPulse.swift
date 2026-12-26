import SwiftUI

struct MetricPill: View {
  let icon: String
  let label: String
  let value: String
  let tintColor: Color

  var body: some View {
    VStack(alignment: .leading, spacing: 6) {
      HStack(spacing: 6) {
        Image(systemName: icon)
          .font(.callout)
          .foregroundColor(tintColor)
        Text(label)
          .font(.caption)
          .foregroundColor(.secondary)
      }
      Text(value)
        .font(.system(size: 20, weight: .bold, design: .rounded))
        .foregroundColor(.primary)
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding(.all, 12)
    .background(tintColor.opacity(0.12), in: RoundedRectangle(cornerRadius: 16, style: .continuous))
  }
}

struct HyperPulseView: View {
  @State var bpm: Int = 76
  @State var bursts: Int = 0
  @State var turboMode: Bool = false

  var body: some View {
    NavigationStack {
      ScrollView(.vertical, showsIndicators: true) {
        VStack(alignment: .leading, spacing: 16) {
          // 1. Hero Telemetry Card (ZStack + LinearGradient + RoundedRectangle + shadow)
          ZStack(alignment: .topLeading) {
            LinearGradient(
              colors: turboMode ? [.pink, .purple, .indigo] : [.indigo, .blue, .cyan],
              startPoint: .topLeading,
              endPoint: .bottomTrailing
            )
            .frame(height: 176)
            .clipShape(RoundedRectangle(cornerRadius: 24, style: .continuous))
            .shadow(radius: 10)

            VStack(alignment: .leading, spacing: 10) {
              HStack(alignment: .center, spacing: 8) {
                Circle()
                  .fill(turboMode ? Color.yellow : Color.mint)
                  .frame(width: 10, height: 10)
                Text(turboMode ? "TURBO TELEMETRY" : "LIVE BIOMETRICS")
                  .font(.caption)
                  .bold()
                  .foregroundColor(.white)
                Spacer()
                Text("iOS 27.2 ARM64")
                  .font(.caption2)
                  .bold()
                  .foregroundColor(.white)
                  .padding(.horizontal, 10)
                  .padding(.vertical, 4)
                  .background(Color.white.opacity(0.22), in: Capsule(style: .continuous))
              }

              HStack(alignment: .firstTextBaseline, spacing: 10) {
                Image(systemName: "bolt.heart.fill")
                  .font(.title)
                  .foregroundColor(turboMode ? .yellow : .mint)
                Text("\(bpm)")
                  .font(.system(size: 52, weight: .heavy, design: .rounded))
                  .foregroundColor(.white)
                Text("BPM")
                  .font(.title3)
                  .bold()
                  .foregroundColor(.white)
                  .opacity(0.88)
                Spacer()
              }

              if turboMode {
                Text("Overdrive active · High-frequency SFBR sampling")
                  .font(.footnote)
                  .italic()
                  .foregroundColor(.white)
                  .opacity(0.92)
              } else {
                Text("Zero-Xcode SwiftUI SDK · Pure zero-unsafe BloodSim")
                  .font(.footnote)
                  .foregroundColor(.white)
                  .opacity(0.9)
              }
            }
            .padding(.all, 18)
          }

          // 2. Three-column live KPI strip (HStack + MetricPill)
          HStack(spacing: 10) {
            MetricPill(
              icon: "flame.fill",
              label: "Boosts",
              value: "\(bursts)",
              tintColor: .orange
            )
            MetricPill(
              icon: "waveform.path.ecg",
              label: "Zone",
              value: bpm >= 110 ? "Peak" : (bpm >= 90 ? "Cardio" : "Calm"),
              tintColor: .teal
            )
            MetricPill(
              icon: "cpu.fill",
              label: "ABI",
              value: "0 Miss",
              tintColor: .purple
            )
          }

          // 3. Live Energy Progress Bar
          VStack(alignment: .leading, spacing: 8) {
            HStack {
              Text("Cardiac Reserve")
                .font(.headline)
                .foregroundColor(.primary)
              Spacer()
              Text("\(min(100, max(10, (bpm - 40) * 100 / 120)))%")
                .font(.subheadline)
                .bold()
                .foregroundColor(turboMode ? .pink : .cyan)
            }
            ProgressView(
              value: Double(min(160, max(40, bpm)) - 40),
              total: 120.0
            )
            .tint(turboMode ? .pink : .cyan)
          }
          .padding(.all, 14)
          .background(Color.gray.opacity(0.12), in: RoundedRectangle(cornerRadius: 16, style: .continuous))

          // 4. Interactive Controls Card (Buttons + Toggle)
          VStack(alignment: .leading, spacing: 12) {
            Text("Interactive Controls")
              .font(.headline)
              .foregroundColor(.primary)

            HStack(spacing: 10) {
              Button(action: {
                bpm = min(160, bpm + (turboMode ? 12 : 5))
                bursts += 1
              }) {
                HStack(spacing: 6) {
                  Image(systemName: "plus.circle.fill")
                  Text("Boost Pulse")
                    .font(.subheadline)
                    .bold()
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 12)
                .background(Color.orange, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                .foregroundColor(.white)
              }

              Button(action: {
                bpm = max(50, bpm - 5)
              }) {
                HStack(spacing: 6) {
                  Image(systemName: "minus.circle.fill")
                  Text("Cool Down")
                    .font(.subheadline)
                    .bold()
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 12)
                .background(Color.indigo, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
                .foregroundColor(.white)
              }
            }

            Divider()

            Toggle("Turbo Telemetry", isOn: $turboMode)
              .tint(.pink)

            Divider()

            Button(action: {
              bpm = 76
              bursts = 0
              turboMode = false
            }) {
              HStack {
                Spacer()
                Image(systemName: "arrow.counterclockwise")
                Text("Reset Telemetry")
                  .font(.subheadline)
                  .bold()
                Spacer()
              }
              .padding(.vertical, 10)
              .background(Color.gray.opacity(0.16), in: RoundedRectangle(cornerRadius: 12, style: .continuous))
              .foregroundColor(.primary)
            }
          }
          .padding(.all, 14)
          .background(Color.gray.opacity(0.1), in: RoundedRectangle(cornerRadius: 18, style: .continuous))

          // 5. Expanded SDK Feature Strip
          VStack(alignment: .leading, spacing: 10) {
            Text("Synthesized SDK Capabilities")
              .font(.title3)
              .bold()
              .foregroundColor(.primary)

            HStack(spacing: 8) {
              Capsule().fill(Color.mint).frame(width: 8, height: 24)
              VStack(alignment: .leading, spacing: 2) {
                Text("HStack · VStack · ZStack · ScrollView · Spacer")
                  .font(.subheadline)
                  .bold()
                Text("ViewBuilder up to 10 children + if/else conditionals")
                  .font(.caption)
                  .foregroundColor(.secondary)
              }
            }

            Divider()

            HStack(spacing: 8) {
              Capsule().fill(Color.cyan).frame(width: 8, height: 24)
              VStack(alignment: .leading, spacing: 2) {
                Text("Toggle · ProgressView · Circle · Capsule · RoundedRectangle")
                  .font(.subheadline)
                  .bold()
                Text("ABI-verified @frozen Binding, Alignment, Edge.Set & Gradient")
                  .font(.caption)
                  .foregroundColor(.secondary)
              }
            }

            Divider()

            HStack(spacing: 8) {
              Capsule().fill(Color.purple).frame(width: 8, height: 24)
              VStack(alignment: .leading, spacing: 2) {
                Text("19 Semantic Colors · 12 Dynamic Fonts · 25+ View Modifiers")
                  .font(.subheadline)
                  .bold()
                Text("Linked with 0 missing symbols against iOS 27.2 .tbd stubs")
                  .font(.caption)
                  .foregroundColor(.secondary)
              }
            }
          }
          .padding(.all, 14)
          .background(Color.indigo.opacity(0.08), in: RoundedRectangle(cornerRadius: 18, style: .continuous))
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
      }
      .navigationTitle("HyperPulse")
    }
  }
}

@main
struct HyperPulseApp: App {
  var body: some Scene {
    WindowGroup {
      HyperPulseView()
    }
  }
}
