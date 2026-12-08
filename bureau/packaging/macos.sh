#!/usr/bin/env bash
# Construit « Carnet.app » (Mac Apple Silicon) et le .zip à distribuer
# (un .app est un dossier : il voyage dans un .zip, qui redonne l'appli d'un double-clic).
#   packaging/macos.sh            → dist/Carnet-Mac.zip
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
APP="dist/Carnet.app"

rustup target add aarch64-apple-darwin >/dev/null
cargo build --release --target aarch64-apple-darwin

rm -rf dist && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/aarch64-apple-darwin/release/carnet "$APP/Contents/MacOS/carnet"
cp assets/icon.icns "$APP/Contents/Resources/icon.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Carnet</string>
    <key>CFBundleDisplayName</key><string>Carnet</string>
    <key>CFBundleIdentifier</key><string>app.carnet.bureau</string>
    <key>CFBundleExecutable</key><string>carnet</string>
    <key>CFBundleIconFile</key><string>icon.icns</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${VERSION}</string>
    <key>CFBundleVersion</key><string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>LSArchitecturePriority</key><array><string>arm64</string></array>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSLocalNetworkUsageDescription</key><string>Carnet reçoit les relevés envoyés par les téléphones reliés, sur le même Wi-Fi.</string>
</dict>
</plist>
PLIST
# Signature « ad hoc » (sans compte développeur) : nécessaire sur les Mac Apple Silicon
codesign --force --deep --sign - "$APP"

# .zip qui garde la signature et les attributs (ditto, comme le Finder)
ditto -c -k --sequesterRsrc --keepParent "$APP" "dist/Carnet-Mac.zip"
echo "dist/Carnet-Mac.zip ($(du -h dist/Carnet-Mac.zip | cut -f1))"
