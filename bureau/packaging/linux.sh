#!/usr/bin/env bash
# Construit l'AppImage (et son .zsync pour les mises à jour) : à lancer sur Linux x86_64.
#   packaging/linux.sh            → dist/Carnet-x86_64.AppImage (+ .zsync)
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
APPDIR=dist/AppDir
rm -rf dist && mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/icons/hicolor/256x256/apps"
cp target/release/carnet "$APPDIR/usr/bin/carnet"
cp assets/icon-256.png "$APPDIR/carnet.png"
cp assets/icon-256.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/carnet.png"
cat > "$APPDIR/carnet.desktop" <<DESK
[Desktop Entry]
Type=Application
Name=Carnet
Comment=Relevés et données de santé envoyés par Nutrifood, Moni-vie et Médifiche
Exec=carnet
Icon=carnet
Categories=Utility;
StartupWMClass=carnet
DESK
cat > "$APPDIR/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/carnet" "$@"
RUN
chmod +x "$APPDIR/AppRun"
TOOL=dist/appimagetool
curl -fsSL -o "$TOOL" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
chmod +x "$TOOL"
cd dist
ARCH=x86_64 ./appimagetool --appimage-extract-and-run -u "gh-releases-zsync|TmzVQS|Carnet|latest|Carnet-x86_64.AppImage.zsync" \
  AppDir Carnet-x86_64.AppImage
ls -la Carnet-x86_64.AppImage*
