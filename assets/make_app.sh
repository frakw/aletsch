#!/bin/bash
# Wraps the macOS program in an app with its icon: opened from the Finder it shows its window.
#   make_app.sh <the aletsch binary> <folder to put Aletsch.app in>
set -e
here="$(cd "$(dirname "$0")" && pwd)"
app="$2/Aletsch.app"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/../Cargo.toml" | head -1)"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$1" "$app/Contents/MacOS/aletsch"
cp "$here/icon.icns" "$app/Contents/Resources/icon.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Aletsch</string>
  <key>CFBundleDisplayName</key><string>Aletsch</string>
  <key>CFBundleIdentifier</key><string>work.frakw.aletsch</string>
  <key>CFBundleExecutable</key><string>aletsch</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
# signed for this machine only (no developer certificate): enough for macOS to keep the
# permissions the app is given
codesign --force --deep -s - "$app" 2>/dev/null || true
echo "$app"
