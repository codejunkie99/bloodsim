#!/usr/bin/env bash
# BloodSim Rune Native GPU Launcher — Builds & launches the native GPU-rendered
# anomalyco/rune BloodSim Studio desktop app (zero Electron, zero WebView, zero browser).
# - macOS (Apple Silicon & Intel): Apple Metal UI + native Xcode CoreSimulator (`xcrun simctl`)
# - Linux (x86_64): Vulkan/OpenGL UI + real Apple iOS 27.2 devices via SFBR, SIMHID, SIMAX, and /proc
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUNE_DIR="${REPO_DIR}/rune-app"
BIN="${RUNE_DIR}/target/release/BloodSim"
OS="$(uname -s)"

if [[ "${OS}" == "Darwin" ]]; then
  if ! command -v xcrun >/dev/null 2>&1 || ! xcrun simctl help >/dev/null 2>&1; then
    echo "[bloodsim-rune] Error: Xcode Command Line Tools / CoreSimulator (xcrun simctl) not found." >&2
    echo "[bloodsim-rune] Install Xcode from the App Store and run: sudo xcode-select -s /Applications/Xcode.app" >&2
    exit 1
  fi
  if [[ ! -x "${BIN}" ]]; then
    echo "[bloodsim-rune] Building native Apple Metal Rune binary..."
    (cd "${RUNE_DIR}" && cargo build --release)
  fi
  echo "[bloodsim-rune] Launching native Metal BloodSim Studio (CoreSimulator backend)..."
  exec "${BIN}" "$@"
fi

DEVICE="${BLOODSIM_DEVICE:-bloodapple}"

if [[ ! -x "${BIN}" ]]; then
  echo "[bloodsim-rune] Building release native GPU Rune binary..."
  (cd "${RUNE_DIR}" && cargo build --release)
fi

if command -v x86sim >/dev/null 2>&1; then
  if ! "${REPO_DIR}/bloodsim" apple list 2>/dev/null | grep -q "${DEVICE}.*running=true"; then
    echo "[bloodsim-rune] Booting real Apple iOS 27.2 device '${DEVICE}'..."
    x86sim start "${DEVICE}" || true
  fi
fi

echo "[bloodsim-rune] Launching native GPU BloodSim Rune Studio..."
exec "${BIN}" "$@"
