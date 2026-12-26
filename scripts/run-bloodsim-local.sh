#!/usr/bin/env bash
# BloodSim Local Launcher — Boots REAL Apple iOS 27.2 (Darling + dynarmic AOT + mtlvk Vulkan)
# and launches the pure zero-unsafe Blood Studio Hub streaming live SFBR frames & IndigoHID touch.
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEVICE="${BLOODSIM_DEVICE:-bloodapple}"
PORT="${BLOODSIM_PORT:-7480}"
BIN="${REPO_DIR}/bloodsim"

if [[ ! -x "${BIN}" ]]; then
  echo "[bloodsim] Building release binary..."
  BLOOD_BIN="${BLOOD_BIN:-$(command -v blood || echo "${HOME}/.local/blood/blood")}"
  (cd "${REPO_DIR}" && "${BLOOD_BIN}" build --release -o bloodsim)
fi

if ! command -v x86sim >/dev/null 2>&1; then
  echo "[bloodsim] ERROR: x86sim runtime not found in PATH."
  echo "Install x86Sim (Darling + dynarmic + mtlvk + Apple iOS 27.2.simruntime) first."
  exit 1
fi

echo "[bloodsim] Checking real Apple iOS 27.2 device '${DEVICE}'..."
if ! "${BIN}" apple list 2>/dev/null | grep -q "${DEVICE}.*running=true"; then
  echo "[bloodsim] Booting real Apple iOS 27.2 device '${DEVICE}'..."
  x86sim start "${DEVICE}" || true
  for _ in $(seq 1 40); do
    if "${BIN}" apple list 2>/dev/null | grep -q "${DEVICE}.*hid_ready=true"; then
      break
    fi
    sleep 1
  done
fi

echo "[bloodsim] Live FD headroom & AOT status:"
"${BIN}" apple perf "${DEVICE}" | head -n 12 || true

URL="http://127.0.0.1:${PORT}"
echo "[bloodsim] Launching BloodSim Studio Hub at ${URL} (device=${DEVICE})..."
if command -v xdg-open >/dev/null 2>&1 && [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; then
  (sleep 1.2 && xdg-open "${URL}" >/dev/null 2>&1) &
fi

exec "${BIN}" serve --port "${PORT}" --device "${DEVICE}"
