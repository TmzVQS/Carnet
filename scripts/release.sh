#!/usr/bin/env bash
# Publie une version de Carnet : scripts/release.sh x.y.z "notes"
# Construit sur ce Mac les trois paquets (Mac, Windows par mingw, Linux par zig + podman) et les joint à la release.
set -euo pipefail
VERSION="${1:-}"
NOTES="${2:-}"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Usage : $0 <version x.y.z> [notes]" >&2; exit 1; }
cd "$(dirname "$0")/.."
[[ -z "$(git status --porcelain)" ]] || { echo "Des modifications ne sont pas commitées." >&2; exit 1; }
git rev-parse "v$VERSION" >/dev/null 2>&1 && { echo "Le tag v$VERSION existe déjà." >&2; exit 1; }
EMAIL="$(git config user.email)"
[[ "$EMAIL" == *@users.noreply.github.com ]] || { echo "user.email n'est pas une adresse noreply : $EMAIL" >&2; exit 1; }
for d in ~/.rustup/toolchains/stable-*/bin "$HOME/.cargo/bin"; do [[ -d "$d" ]] && export PATH="$d:$PATH"; done

sed -i '' -E "1,/^version = /s/^version = \".*\"/version = \"$VERSION\"/" bureau/Cargo.toml
(cd bureau && cargo test --quiet)
# Mac (Apple Silicon)
(cd bureau && packaging/macos.sh)
# Windows
(cd bureau && cargo build --quiet --release --target x86_64-pc-windows-gnu && cp target/x86_64-pc-windows-gnu/release/carnet.exe dist/Carnet.exe)
# Linux (AppImage + .zsync pour les mises à jour)
(cd bureau && cargo zigbuild --quiet --release --target x86_64-unknown-linux-gnu.2.31)
podman machine start >/dev/null 2>&1 || true
podman run --rm --arch arm64 -v "$PWD:/src" ubuntu:22.04 bash /src/bureau/packaging/appimage-depuis-mac.sh
cp bureau/dist-linux/Carnet-x86_64.AppImage* bureau/dist/
if ! git diff --quiet; then
  git add bureau/Cargo.toml bureau/Cargo.lock
  git commit --quiet -m "Version $VERSION"
fi
git tag -a "v$VERSION" -m "Carnet $VERSION"
if git log --format='%ae%n%ce' | grep -vq '@users.noreply.github.com'; then
  echo "Un commit contient une adresse non-noreply : publication annulée." >&2; exit 1
fi
git push --quiet origin HEAD "v$VERSION"
cd bureau/dist
gh release create "v$VERSION" Carnet-Mac.zip Carnet.exe Carnet-x86_64.AppImage Carnet-x86_64.AppImage.zsync --title "Carnet $VERSION" --notes "${NOTES:-Carnet $VERSION}"
echo "Release v$VERSION publiée avec les paquets Mac, Windows et Linux."
