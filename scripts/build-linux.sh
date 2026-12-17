#!/usr/bin/env bash
set -euo pipefail

pnpm tauri build "$@"

APP_IMAGE=$(find src-tauri/target -path "*/release/bundle/appimage/*.AppImage" -type f | head -n 1)
if [ -z "$APP_IMAGE" ]; then
  echo "No AppImage found under src-tauri/target/*/release/bundle/appimage/" >&2
  exit 1
fi

APP_IMAGE_ABS=$(realpath "$APP_IMAGE")
WORKDIR=$(mktemp -d)
trap 'rm -rf "$WORKDIR"' EXIT

(
  cd "$WORKDIR"
  "$APP_IMAGE_ABS" --appimage-extract >/dev/null
)

if [ -d "$WORKDIR/squashfs-root/usr/lib" ]; then
  find "$WORKDIR/squashfs-root/usr/lib" -name "libwayland-*.so*" -print -delete
fi

chmod -R a+rX "$WORKDIR/squashfs-root"

APPIMAGETOOL=$(find "${HOME}/.cache/tauri" -maxdepth 2 -name "appimagetool*" -type f 2>/dev/null | head -n 1 || true)
if [ -z "$APPIMAGETOOL" ]; then
  if command -v appimagetool >/dev/null 2>&1; then
    APPIMAGETOOL=$(command -v appimagetool)
  else
    APPIMAGETOOL="$WORKDIR/appimagetool-x86_64.AppImage"
    curl -fsSL -o "$APPIMAGETOOL" \
      "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
  fi
fi
chmod +x "$APPIMAGETOOL"

APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 \
  "$APPIMAGETOOL" --no-appstream "$WORKDIR/squashfs-root" "$APP_IMAGE_ABS"
chmod +x "$APP_IMAGE_ABS"

if [ -n "${TAURI_SIGNING_PRIVATE_KEY:-}" ] || [ -f "${APP_IMAGE_ABS}.sig" ]; then
  rm -f "${APP_IMAGE_ABS}.sig"
  pnpm tauri signer sign "$APP_IMAGE_ABS"
fi
