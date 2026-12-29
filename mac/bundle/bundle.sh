#!/usr/bin/env bash
# Paketerar target/release/laget som Läget.app (ad hoc-signerad) och zippar den.
# Körs på macOS (GitHub Actions eller lokalt): bash bundle/bundle.sh
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
BUILD=${GITHUB_RUN_NUMBER:-1}
APP="build/Läget.app"
rm -rf build && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" build/AppIcon.iconset
cp target/release/laget "$APP/Contents/MacOS/laget"
sed -e "s/VERSION/$VERSION/" -e "s/BUILD/$BUILD/" bundle/Info.plist > "$APP/Contents/Info.plist"
for s in 16 32 128 256 512; do
  sips -z $s $s bundle/icon-1024.png --out "build/AppIcon.iconset/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) bundle/icon-1024.png --out "build/AppIcon.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns build/AppIcon.iconset -o "$APP/Contents/Resources/AppIcon.icns"
# Ad hoc-signering: krävs för att appen ska gå att starta alls på Apple Silicon.
codesign --force --deep --sign - "$APP"
ditto -c -k --keepParent "$APP" build/Laget-mac.zip
echo "Klar: build/Laget-mac.zip"
