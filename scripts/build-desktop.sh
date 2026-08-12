#!/usr/bin/env bash
set -euo pipefail

TAURI_CACHE_ROOT="${XDG_CACHE_HOME:-${HOME}/.cache}/tauri"
APPIMAGE_RUNTIME="${TAURI_CACHE_ROOT}/runtime-x86_64"
APPIMAGE_RUNTIME_URL="https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64"

mkdir -p "${TAURI_CACHE_ROOT}"
if [[ ! -s "${APPIMAGE_RUNTIME}" ]]; then
  RUNTIME_DOWNLOAD="$(mktemp "${TAURI_CACHE_ROOT}/runtime-x86_64.XXXXXX")"
  trap 'rm -f "${RUNTIME_DOWNLOAD}"' EXIT
  curl --fail --location \
    --retry 8 --retry-all-errors --connect-timeout 15 --max-time 180 \
    --output "${RUNTIME_DOWNLOAD}" "${APPIMAGE_RUNTIME_URL}"
  chmod 0755 "${RUNTIME_DOWNLOAD}"
  mv "${RUNTIME_DOWNLOAD}" "${APPIMAGE_RUNTIME}"
  trap - EXIT
fi

export LDAI_RUNTIME_FILE="${APPIMAGE_RUNTIME}"
npx tauri build -vv
