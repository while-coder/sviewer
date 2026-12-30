#!/usr/bin/env bash
set -eu
version=$1
root=packages/gpui/target/package-linux
mkdir -p "$root/DEBIAN" dist
install -Dm755 packages/gpui/target/release/sviewer-gpui "$root/usr/bin/sviewer-gpui"
install -Dm644 packaging/sviewer.desktop "$root/usr/share/applications/sviewer.desktop"
install -Dm644 packages/gpui/icons/icon.png "$root/usr/share/icons/hicolor/512x512/apps/sviewer.png"
cat > "$root/DEBIAN/control" <<EOF
Package: sviewer
Version: $version
Architecture: amd64
Maintainer: while-coder <while-coder@users.noreply.github.com>
Depends: libvulkan1, libfontconfig1, libxkbcommon0, libxcb1, libwayland-client0
Description: SViewer local image viewer and editor
EOF
dpkg-deb --root-owner-group --build "$root" "dist/SViewer-$version-amd64.deb"
if command -v linuxdeploy >/dev/null; then
  export OUTPUT="$PWD/dist/SViewer-$version-x86_64.AppImage" ARCH=x86_64
  linuxdeploy --appdir packages/gpui/target/AppDir -e "$root/usr/bin/sviewer-gpui" -d packaging/sviewer.desktop -i "$root/usr/share/icons/hicolor/512x512/apps/sviewer.png" --output appimage
fi
