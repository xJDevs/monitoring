#!/usr/bin/env bash
#
# Builds Monitoring.app in /Applications (an Info.plist and the binary), to open monitoring from
# Spotlight or the Dock. Run it again after each change to put the new build in place.
#   bash scripts/bundle.sh                 # into /Applications
#   bash scripts/bundle.sh <folder>        # somewhere else

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

destination="${1:-/Applications}"
app="$destination/Monitoring.app"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

cargo build --release --locked

staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
mkdir -p "$staging/Monitoring.app/Contents/MacOS"
cp target/release/monitoring "$staging/Monitoring.app/Contents/MacOS/monitoring"
cat >"$staging/Monitoring.app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Monitoring</string>
  <key>CFBundleDisplayName</key><string>Monitoring</string>
  <key>CFBundleIdentifier</key><string>io.github.xjdevs.monitoring</string>
  <key>CFBundleExecutable</key><string>monitoring</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$staging/Monitoring.app/Contents/Info.plist" >/dev/null

rm -rf "$app"
mv "$staging/Monitoring.app" "$app"
# Spotlight and the Dock pick it up at once.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$app" >/dev/null 2>&1 || true
printf '✓ %s\n' "$app"
