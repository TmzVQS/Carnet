#!/bin/bash
# Fabrique l'AppImage x86_64 à partir du binaire déjà compilé (outils ARM natifs, runtime x86_64).
# Depuis le Mac : cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31, puis
#   podman run --rm --arch arm64 -v "$PWD/..:/src" ubuntu:22.04 bash /src/bureau/packaging/appimage-depuis-mac.sh
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq curl zsync file >/dev/null
cd /tmp && rm -rf ai && mkdir ai && cd ai
APPDIR=AppDir
mkdir -p $APPDIR/usr/bin $APPDIR/usr/share/icons/hicolor/256x256/apps
cp /src/bureau/target/x86_64-unknown-linux-gnu/release/carnet $APPDIR/usr/bin/carnet
cp /src/bureau/assets/icon-256.png $APPDIR/carnet.png
cp /src/bureau/assets/icon-256.png $APPDIR/usr/share/icons/hicolor/256x256/apps/carnet.png
cat > $APPDIR/carnet.desktop <<DESK
[Desktop Entry]
Type=Application
Name=Carnet
Comment=Relevés de santé envoyés par Nutrifood, Moni-vie et Médifiche
Exec=carnet
Icon=carnet
Categories=Utility;
StartupWMClass=carnet
DESK
cat > $APPDIR/AppRun <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/carnet" "$@"
RUN
chmod +x $APPDIR/AppRun $APPDIR/usr/bin/carnet
curl -fsSL -o appimagetool https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-aarch64.AppImage
curl -fsSL -o runtime-x86_64 https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64
chmod +x appimagetool
ARCH=x86_64 ./appimagetool --appimage-extract-and-run --runtime-file runtime-x86_64 \
  -u "gh-releases-zsync|TmzVQS|Carnet|latest|Carnet-x86_64.AppImage.zsync" \
  $APPDIR Carnet-x86_64.AppImage
mkdir -p /src/bureau/dist-linux && cp Carnet-x86_64.AppImage* /src/bureau/dist-linux/
file /src/bureau/dist-linux/Carnet-x86_64.AppImage
