#!/usr/bin/env bash
# BloodSim Rune Native GPU Launcher — Builds & launches the native GPU-rendered
# anomalyco/rune BloodSim Studio desktop app (zero Electron, zero WebView, zero browser)
# connected directly to real Apple iOS 27.2 devices via SFBR, SIMHID, SIMAX, and /proc.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUNE_DIR="${REPO_DIR}/rune-app"
BIN="${RUNE_DIR}/target/release/BloodSim"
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
