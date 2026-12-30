#!/usr/bin/env bash
set -eu
version=$1
app=packages/gpui/target/package-mac/SViewer.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" dist
cp packages/gpui/target/release/sviewer-gpui "$app/Contents/MacOS/"
cp packages/gpui/icons/icon.icns "$app/Contents/Resources/"
cp -R packaging/locales/*.lproj "$app/Contents/Resources/"
cp packaging/Info.plist "$app/Contents/"
plutil -insert CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -insert CFBundleVersion -string "$version" "$app/Contents/Info.plist"
codesign --force --sign - "$app"
hdiutil create -ov -volname SViewer -srcfolder "$app" "dist/SViewer-$version-$(uname -m).dmg"
