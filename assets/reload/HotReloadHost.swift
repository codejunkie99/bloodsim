import SwiftUI

// ============================================================================
// BloodSim Sub-Second Live SwiftUI Hot-Reload Host Harness (ARM64 iOS 27.2)
// ============================================================================
// Zero-Xcode guest runtime loaded into any ARM64 SwiftUI app:
// - Uses direct libSystem / libobjc ABI bindings so it links cleanly with the
//   stock no-Xcode `swiftui-build.sh` (0 extra frameworks, 0 missing symbols).
// - Polls `<device>/data/tmp/bloodreload/latest.txt` every 100ms via
//   libdispatch (`dispatch_after_f` on `_dispatch_main_q`).
// - Dynamically loads newly compiled ARM64 simulator `.dylib` patches via
//   `dlopen(path, RTLD_NOW | RTLD_LOCAL)` and resolves `@_cdecl` symbols:
//     * `bloodsim_hot_state(outBuf, cap) -> Int32`          (required)
//     * `bloodsim_hot_revision() -> Int32`                  (optional)
//     * `bloodsim_hot_action(actionId, value, taps) -> Int32` (optional)
//     * `bloodsim_hot_format_metric(value, taps, buf, cap) -> Int32` (optional)
// - Posts ObjC `NSNotificationCenter` `"BloodSimHotReloadDidApply"` (when
//   Foundation is loaded in the process) and invokes SwiftUI `@State` revision
//   callbacks so the live view tree re-renders immediately while preserving
//   existing `@State` values across hot reloads.

@_silgen_name("dlopen")
private func bs_dlopen(_ path: UnsafePointer<CChar>?, _ mode: Int32) -> UnsafeMutableRawPointer?

@_silgen_name("dlsym")
private func bs_dlsym(_ handle: UnsafeMutableRawPointer?, _ symbol: UnsafePointer<CChar>) -> UnsafeMutableRawPointer?

@_silgen_name("dlerror")
private func bs_dlerror() -> UnsafePointer<CChar>?

@_silgen_name("getenv")
private func bs_getenv(_ name: UnsafePointer<CChar>) -> UnsafePointer<CChar>?

@_silgen_name("fopen")
private func bs_fopen(_ path: UnsafePointer<CChar>, _ mode: UnsafePointer<CChar>) -> UnsafeMutableRawPointer?

@_silgen_name("fread")
private func bs_fread(_ ptr: UnsafeMutableRawPointer, _ size: Int, _ count: Int, _ stream: UnsafeMutableRawPointer) -> Int

@_silgen_name("fclose")
private func bs_fclose(_ stream: UnsafeMutableRawPointer) -> Int32

@_silgen_name("clock_gettime_nsec_np")
private func bs_clock_gettime_nsec_np(_ clockId: Int32) -> UInt64

@_silgen_name("dispatch_time")
private func bs_dispatch_time(_ when: UInt64, _ delta: Int64) -> UInt64

@_silgen_name("dispatch_after_f")
private func bs_dispatch_after_f(
    _ when: UInt64,
    _ queue: UnsafeMutableRawPointer,
    _ context: UnsafeMutableRawPointer?,
    _ work: @convention(c) (UnsafeMutableRawPointer?) -> Void
)

@_silgen_name("_dispatch_main_q")
private var bs_dispatch_main_q: UInt64

@_silgen_name("objc_getClass")
private func bs_objc_getClass(_ name: UnsafePointer<CChar>) -> UnsafeMutableRawPointer?

@_silgen_name("sel_registerName")
private func bs_sel_registerName(_ name: UnsafePointer<CChar>) -> UnsafeMutableRawPointer?

private let BS_RTLD_NOW: Int32 = 0x2
private let BS_RTLD_LOCAL: Int32 = 0x4
private let BS_CLOCK_UPTIME_RAW: Int32 = 8
private let BS_POLL_INTERVAL_NS: Int64 = 100_000_000 // 100 ms

private func bsMainQueuePtr() -> UnsafeMutableRawPointer {
    return withUnsafeMutablePointer(to: &bs_dispatch_main_q) { UnsafeMutableRawPointer($0) }
}

private func bsHotReloadTimerTick(_ ctx: UnsafeMutableRawPointer?) {
    HotReloadHost.shared.pollTick()
}

/// Snapshot of live UI content and diagnostics provided by the active ARM64 hot patch.
public struct HotReloadSnapshot {
    public var revision: Int
    public var title: String
    public var subtitle: String
    public var badge: String
    public var accent: String
    public var iconName: String
    public var primaryActionTitle: String
    public var secondaryActionTitle: String
    public var metricUnit: String
    public var stepDelta: Int
    public var row1: String
    public var row2: String
    public var row3: String
    public var row4: String
    public var lastDylib: String
    public var lastLoadUs: Int
    public var reloadCount: Int
    public var statusMessage: String

    public static func defaultInitial() -> HotReloadSnapshot {
        return HotReloadSnapshot(
            revision: 0,
            title: "BloodSim Hot Reload",
            subtitle: "Native ARM64 SwiftUI on iOS 27.2 · Waiting for patch",
            badge: "LIVE WATCHER READY",
            accent: "orange",
            iconName: "bolt.heart.fill",
            primaryActionTitle: "Boost Pulse +1",
            secondaryActionTitle: "Reset Pulse",
            metricUnit: "BPM",
            stepDelta: 1,
            row1: "Runtime: Apple iOS 27.2 (24B8117) ARM64",
            row2: "Loader: dlopen(RTLD_NOW|RTLD_LOCAL) + dlsym @_cdecl",
            row3: "Poll: 100ms libdispatch main-queue watcher",
            row4: "Status: Ready for sub-second .dylib hot patch",
            lastDylib: "none",
            lastLoadUs: 0,
            reloadCount: 0,
            statusMessage: "Watching bloodreload/latest.txt"
        )
    }
}

/// Maps a patch accent string (`orange`, `blue`, `green`, `red`, `gray`, `primary`)
/// to a stock ABI-verified SwiftUI `Color`.
public func hotReloadColor(_ name: String) -> Color {
    if name == "blue" { return .blue }
    if name == "green" { return .green }
    if name == "red" { return .red }
    if name == "gray" { return .gray }
    if name == "primary" { return .primary }
    return .orange
}

private typealias HotStateFn = @convention(c) (UnsafeMutablePointer<UInt8>, Int32) -> Int32
private typealias HotRevisionFn = @convention(c) () -> Int32
private typealias HotActionFn = @convention(c) (Int32, Int32, Int32) -> Int32
private typealias HotFormatMetricFn = @convention(c) (Int32, Int32, UnsafeMutablePointer<UInt8>, Int32) -> Int32

private typealias ObjcMsgSend0 = @convention(c) (UnsafeMutableRawPointer, UnsafeMutableRawPointer) -> UnsafeMutableRawPointer?
private typealias ObjcMsgSend1Str = @convention(c) (UnsafeMutableRawPointer, UnsafeMutableRawPointer, UnsafePointer<CChar>) -> UnsafeMutableRawPointer?
private typealias ObjcMsgSend2Void = @convention(c) (UnsafeMutableRawPointer, UnsafeMutableRawPointer, UnsafeMutableRawPointer?, UnsafeMutableRawPointer?) -> Void

/// Singleton hot-reload runtime driving live ARM64 `.dylib` patch loading inside iOS 27.2.
public final class HotReloadHost {
    public static let shared = HotReloadHost()

    public private(set) var snapshot: HotReloadSnapshot = HotReloadSnapshot.defaultInitial()
    public private(set) var activeDir: String = ""
    public private(set) var lastError: String = ""

    private var started: Bool = false
    private var lastMarkerRaw: String = ""
    private var onReload: ((Int) -> Void)?
    private var loadedHandles: [UnsafeMutableRawPointer] = []
    private var activeActionFn: HotActionFn?
    private var activeFormatFn: HotFormatMetricFn?
    private var candidateDirs: [String] = []

    private init() {
        candidateDirs = buildCandidateDirs()
        if let first = candidateDirs.first {
            activeDir = first
        }
    }

    /// Binds a SwiftUI `@State` revision updater and starts the 100ms poll loop once.
    /// Call this inside `var body: some View` so SwiftUI's `State._location` is already wired.
    public func bind(_ onReload: @escaping (Int) -> Void) -> HotReloadSnapshot {
        self.onReload = onReload
        if !started {
            started = true
            scheduleNextPoll()
        }
        return snapshot
    }

    /// Forces an immediate poll check for `latest.txt`. Returns `true` if a new patch loaded.
    public func checkNow() -> Bool {
        return checkLatestMarker()
    }

    /// Executes the live hot-reloaded ARM64 Swift `bloodsim_hot_action` callback (if exported),
    /// falling back to `currentValue + snapshot.stepDelta` for action 1 and `72` for reset (action 2).
    public func invokeAction(actionId: Int, currentValue: Int, taps: Int) -> Int {
        if let fn = activeActionFn {
            return Int(fn(Int32(actionId), Int32(currentValue), Int32(taps)))
        }
        if actionId == 2 {
            return 72
        }
        return currentValue + snapshot.stepDelta
    }

    /// Formats the main metric readout using live hot-reloaded `bloodsim_hot_format_metric` (if exported),
    /// falling back to `"\(value) \(snapshot.metricUnit)"`.
    public func formatMetric(value: Int, taps: Int) -> String {
        if let fn = activeFormatFn {
            var buf = [UInt8](repeating: 0, count: 256)
            let written = fn(Int32(value), Int32(taps), &buf, 255)
            if written > 0 {
                let clamped = Int(written) < 255 ? Int(written) : 255
                buf[clamped] = 0
                return String(cString: buf)
            }
        }
        return "\(value) \(snapshot.metricUnit)"
    }

    internal func pollTick() {
        _ = checkLatestMarker()
        scheduleNextPoll()
    }

    private func scheduleNextPoll() {
        let when = bs_dispatch_time(0, BS_POLL_INTERVAL_NS)
        bs_dispatch_after_f(when, bsMainQueuePtr(), nil, bsHotReloadTimerTick)
    }

    private func envString(_ name: String) -> String? {
        guard let ptr = bs_getenv(name) else { return nil }
        let s = String(cString: ptr)
        return s.isEmpty ? nil : s
    }

    private func trimTrailingSlash(_ s: String) -> String {
        var out = s
        while out.count > 1 && out.hasSuffix("/") {
            out.removeLast()
        }
        return out
    }

    private func appendUnique(_ arr: inout [String], _ path: String) {
        let clean = trimTrailingSlash(path)
        if clean.isEmpty { return }
        for existing in arr {
            if existing == clean { return }
        }
        arr.append(clean)
    }

    private func deriveDataRoot(from path: String) -> String? {
        // Handle sandboxed container paths: ".../device-a64-<name>/data/Containers/Data/Application/..."
        let marker = "/data/Containers/"
        let pathBytes = Array(path.utf8)
        let markerBytes = Array(marker.utf8)
        if pathBytes.count >= markerBytes.count {
            let limit = pathBytes.count - markerBytes.count
            var i = 0
            while i <= limit {
                var matched = true
                var j = 0
                while j < markerBytes.count {
                    if pathBytes[i + j] != markerBytes[j] {
                        matched = false
                        break
                    }
                    j += 1
                }
                if matched {
                    let prefixEnd = i + 5 // include "/data"
                    var slice = [UInt8]()
                    slice.reserveCapacity(prefixEnd + 1)
                    var k = 0
                    while k < prefixEnd {
                        slice.append(pathBytes[k])
                        k += 1
                    }
                    slice.append(0)
                    return String(cString: slice)
                }
                i += 1
            }
        }
        let clean = trimTrailingSlash(path)
        if clean.hasSuffix("/data") {
            return clean
        }
        return nil
    }

    private func buildCandidateDirs() -> [String] {
        var dirs: [String] = []
        if let override = envString("BLOODSIM_RELOAD_DIR") {
            appendUnique(&dirs, override)
        }
        if let hostHome = envString("SIMULATOR_HOST_HOME") {
            appendUnique(&dirs, trimTrailingSlash(hostHome) + "/tmp/bloodreload")
        }
        if let sharedDir = envString("SIMULATOR_SHARED_RESOURCES_DIRECTORY") {
            appendUnique(&dirs, trimTrailingSlash(sharedDir) + "/tmp/bloodreload")
        }
        if let home = envString("HOME") {
            if let root = deriveDataRoot(from: home) {
                appendUnique(&dirs, root + "/tmp/bloodreload")
            }
            appendUnique(&dirs, trimTrailingSlash(home) + "/tmp/bloodreload")
        }
        if let tmpDir = envString("TMPDIR") {
            if let root = deriveDataRoot(from: tmpDir) {
                appendUnique(&dirs, root + "/tmp/bloodreload")
            }
            appendUnique(&dirs, trimTrailingSlash(tmpDir) + "/bloodreload")
        }
        appendUnique(&dirs, "/Volumes/SystemRoot/tmp/bloodreload")
        return dirs
    }

    private func readSmallTextFile(_ path: String, maxBytes: Int = 2048) -> String? {
        guard let fp = bs_fopen(path, "rb") else { return nil }
        var buf = [UInt8](repeating: 0, count: maxBytes + 1)
        let n = bs_fread(&buf, 1, maxBytes, fp)
        _ = bs_fclose(fp)
        if n <= 0 { return nil }
        buf[n] = 0
        return String(cString: buf)
    }

    private func trimWhitespace(_ s: String) -> String {
        let bytes = Array(s.utf8)
        var start = 0
        var end = bytes.count
        while start < end && (bytes[start] == 32 || bytes[start] == 9 || bytes[start] == 10 || bytes[start] == 13) {
            start += 1
        }
        while end > start && (bytes[end - 1] == 32 || bytes[end - 1] == 9 || bytes[end - 1] == 10 || bytes[end - 1] == 13) {
            end -= 1
        }
        if start >= end { return "" }
        var out = [UInt8]()
        out.reserveCapacity(end - start + 1)
        var i = start
        while i < end {
            out.append(bytes[i])
            i += 1
        }
        out.append(0)
        return String(cString: out)
    }

    private func splitByte(_ s: String, sep: UInt8) -> [String] {
        let bytes = Array(s.utf8)
        var parts: [String] = []
        var cur: [UInt8] = []
        for b in bytes {
            if b == sep {
                cur.append(0)
                parts.append(String(cString: cur))
                cur = []
            } else {
                cur.append(b)
            }
        }
        cur.append(0)
        parts.append(String(cString: cur))
        return parts
    }

    private func parseKeyValueLine(_ line: String) -> (String, String)? {
        let trimmed = trimWhitespace(line)
        if trimmed.isEmpty { return nil }
        let bytes = Array(trimmed.utf8)
        var eqIdx = -1
        var i = 0
        while i < bytes.count {
            if bytes[i] == 61 { // '='
                eqIdx = i
                break
            }
            i += 1
        }
        if eqIdx <= 0 { return nil }
        var kBytes: [UInt8] = []
        var j = 0
        while j < eqIdx {
            kBytes.append(bytes[j])
            j += 1
        }
        kBytes.append(0)
        var vBytes: [UInt8] = []
        j = eqIdx + 1
        while j < bytes.count {
            vBytes.append(bytes[j])
            j += 1
        }
        vBytes.append(0)
        return (trimWhitespace(String(cString: kBytes)), trimWhitespace(String(cString: vBytes)))
    }

    private func parseIntSimple(_ s: String) -> Int? {
        let t = trimWhitespace(s)
        if t.isEmpty { return nil }
        let bytes = Array(t.utf8)
        var idx = 0
        var neg = false
        if bytes[0] == 45 { // '-'
            neg = true
            idx = 1
        } else if bytes[0] == 43 { // '+'
            idx = 1
        }
        if idx >= bytes.count { return nil }
        var acc = 0
        while idx < bytes.count {
            let b = bytes[idx]
            if b < 48 || b > 57 { return nil }
            acc = acc * 10 + Int(b - 48)
            idx += 1
        }
        return neg ? -acc : acc
    }

    private func checkLatestMarker() -> Bool {
        for dir in candidateDirs {
            let markerPath = dir + "/latest.txt"
            guard let raw = readSmallTextFile(markerPath) else { continue }
            let trimmed = trimWhitespace(raw)
            if trimmed.isEmpty { continue }
            if trimmed == lastMarkerRaw {
                activeDir = dir
                return false
            }
            activeDir = dir
            lastMarkerRaw = trimmed
            return applyMarker(dir: dir, markerText: trimmed)
        }
        return false
    }

    private func applyMarker(dir: String, markerText: String) -> Bool {
        var markerRev: Int = snapshot.revision + 1
        var fileEntry: String = ""
        var pathEntry: String = ""

        let lines = splitByte(markerText, sep: 10)
        for line in lines {
            let t = trimWhitespace(line)
            if t.isEmpty { continue }
            if let (k, v) = parseKeyValueLine(t) {
                if k == "rev" || k == "revision" {
                    if let parsed = parseIntSimple(v) { markerRev = parsed }
                } else if k == "file" {
                    fileEntry = v
                } else if k == "path" {
                    pathEntry = v
                }
            } else if fileEntry.isEmpty && pathEntry.isEmpty {
                if t.hasPrefix("/") {
                    pathEntry = t
                } else {
                    fileEntry = t
                }
            }
        }

        var dylibCandidates: [String] = []
        if !fileEntry.isEmpty {
            appendUnique(&dylibCandidates, dir + "/" + fileEntry)
        }
        if !pathEntry.isEmpty {
            appendUnique(&dylibCandidates, pathEntry)
        }
        if dylibCandidates.isEmpty {
            lastError = "latest.txt missing dylib path"
            snapshot.statusMessage = lastError
            return false
        }

        let t0 = bs_clock_gettime_nsec_np(BS_CLOCK_UPTIME_RAW)
        var handle: UnsafeMutableRawPointer? = nil
        var loadedPath: String = dylibCandidates[0]
        var errMsg: String = ""

        for cand in dylibCandidates {
            if let h = bs_dlopen(cand, BS_RTLD_NOW | BS_RTLD_LOCAL) {
                handle = h
                loadedPath = cand
                break
            } else if let errPtr = bs_dlerror() {
                errMsg = String(cString: errPtr)
            }
        }

        guard let validHandle = handle else {
            lastError = errMsg.isEmpty ? "dlopen failed for \(loadedPath)" : errMsg
            snapshot.statusMessage = "dlopen error: \(lastError)"
            snapshot.row4 = "Error: \(lastError)"
            onReload?(snapshot.revision)
            return false
        }

        loadedHandles.append(validHandle)

        var resolvedRev = markerRev
        if let revSym = bs_dlsym(validHandle, "bloodsim_hot_revision") {
            let revFn = unsafeBitCast(revSym, to: HotRevisionFn.self)
            let r = Int(revFn())
            if r > 0 {
                resolvedRev = r
            }
        }

        if let actionSym = bs_dlsym(validHandle, "bloodsim_hot_action") {
            activeActionFn = unsafeBitCast(actionSym, to: HotActionFn.self)
        } else {
            activeActionFn = nil
        }

        if let fmtSym = bs_dlsym(validHandle, "bloodsim_hot_format_metric") {
            activeFormatFn = unsafeBitCast(fmtSym, to: HotFormatMetricFn.self)
        } else {
            activeFormatFn = nil
        }

        var nextSnap = snapshot
        nextSnap.revision = resolvedRev != snapshot.revision ? resolvedRev : (snapshot.revision + 1)
        nextSnap.reloadCount = snapshot.reloadCount + 1
        nextSnap.lastDylib = fileEntry.isEmpty ? loadedPath : fileEntry

        if let stateSym = bs_dlsym(validHandle, "bloodsim_hot_state") {
            let stateFn = unsafeBitCast(stateSym, to: HotStateFn.self)
            var buf = [UInt8](repeating: 0, count: 4096)
            let written = stateFn(&buf, 4095)
            if written > 0 {
                let clamped = Int(written) < 4095 ? Int(written) : 4095
                buf[clamped] = 0
                let payload = String(cString: buf)
                applyPayload(payload, into: &nextSnap)
            }
        }

        let t1 = bs_clock_gettime_nsec_np(BS_CLOCK_UPTIME_RAW)
        let loadUs = t1 >= t0 ? Int((t1 - t0) / 1000) : 0
        nextSnap.lastLoadUs = loadUs
        nextSnap.statusMessage = "Loaded \(nextSnap.lastDylib) in \(loadUs)us (rev \(nextSnap.revision))"
        if nextSnap.row4 == snapshot.row4 {
            nextSnap.row4 = "Hot-Loaded: \(nextSnap.lastDylib) (\(loadUs)us dlopen, zero relaunch)"
        }

        snapshot = nextSnap
        lastError = ""
        postObjcHotReloadNotification()
        onReload?(nextSnap.revision)
        return true
    }

    private func applyPayload(_ payload: String, into snap: inout HotReloadSnapshot) {
        // Support both newline-separated and pipe-separated key=value entries.
        let lines = splitByte(payload, sep: 10)
        for line in lines {
            let fields = splitByte(line, sep: 124) // '|'
            for field in fields {
                guard let (k, v) = parseKeyValueLine(field) else { continue }
                if k == "rev" || k == "revision" {
                    if let parsed = parseIntSimple(v), parsed > 0 { snap.revision = parsed }
                } else if k == "title" {
                    snap.title = v
                } else if k == "subtitle" {
                    snap.subtitle = v
                } else if k == "badge" {
                    snap.badge = v
                } else if k == "accent" {
                    snap.accent = v
                } else if k == "icon" {
                    snap.iconName = v
                } else if k == "primary_btn" || k == "button" {
                    snap.primaryActionTitle = v
                } else if k == "secondary_btn" || k == "reset_btn" {
                    snap.secondaryActionTitle = v
                } else if k == "unit" {
                    snap.metricUnit = v
                } else if k == "step" {
                    if let parsed = parseIntSimple(v) { snap.stepDelta = parsed }
                } else if k == "row1" {
                    snap.row1 = v
                } else if k == "row2" {
                    snap.row2 = v
                } else if k == "row3" {
                    snap.row3 = v
                } else if k == "row4" {
                    snap.row4 = v
                } else if k == "status" {
                    snap.statusMessage = v
                }
            }
        }
    }

    private func postObjcHotReloadNotification() {
        // Safely broadcast NSNotificationCenter `"BloodSimHotReloadDidApply"` via libobjc
        // when Foundation is loaded in the iOS app process (zero extra link dependencies).
        let rtldDefault = UnsafeMutableRawPointer(bitPattern: -2)
        guard let msgSendSym = bs_dlsym(rtldDefault, "objc_msgSend") else { return }
        guard let ncClass = bs_objc_getClass("NSNotificationCenter") else { return }
        guard let nsStringClass = bs_objc_getClass("NSString") else { return }

        let send0 = unsafeBitCast(msgSendSym, to: ObjcMsgSend0.self)
        let send1Str = unsafeBitCast(msgSendSym, to: ObjcMsgSend1Str.self)
        let send2Void = unsafeBitCast(msgSendSym, to: ObjcMsgSend2Void.self)

        guard let selDefault = bs_sel_registerName("defaultCenter"),
              let selStrUtf8 = bs_sel_registerName("stringWithUTF8String:"),
              let selPost = bs_sel_registerName("postNotificationName:object:") else { return }

        guard let center = send0(ncClass, selDefault) else { return }
        let noteName = send1Str(nsStringClass, selStrUtf8, "BloodSimHotReloadDidApply")
        send2Void(center, selPost, noteName, nil)
    }
}
