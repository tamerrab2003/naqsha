#!/usr/bin/env bash
# Builds the Mac App Store edition of Naqsha: a sandboxed, signed Naqsha.app wrapped in a signed
# installer package, ready to upload with Apple's Transporter app.
#
#   ./build-appstore.sh                 -> dist/appstore/Naqsha-<version>.pkg
#
# Needs, from your Apple Developer account (see docs/appstore.md):
#   APP_IDENTITY   "3rd Party Mac Developer Application: Nixpx LLC (TEAMID)"
#   PKG_IDENTITY   "3rd Party Mac Developer Installer: Nixpx LLC (TEAMID)"
#   PROFILE        path to the Mac App Store provisioning profile for com.nixpx.naqsha
#   BUILD          (optional) the build number; each upload needs a higher one. Default: a
#                  timestamp, which always goes up.
#
# The App Store edition is built with --features store: no Pro, and nothing in the app that
# points to buying outside the store.
set -euo pipefail
cd "$(dirname "$0")"

: "${APP_IDENTITY:?Set APP_IDENTITY (see docs/appstore.md)}"
: "${PKG_IDENTITY:?Set PKG_IDENTITY (see docs/appstore.md)}"
: "${PROFILE:?Set PROFILE to the provisioning profile file (see docs/appstore.md)}"
[[ -f "$PROFILE" ]] || { echo "No provisioning profile at $PROFILE"; exit 1; }

VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
BUILD=${BUILD:-$(date -u +%Y%m%d%H%M)}
OUT=dist/appstore
APP=$OUT/Naqsha.app

rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
cargo build --release --target aarch64-apple-darwin --features store
cargo build --release --target x86_64-apple-darwin --features store
mkdir -p target/universal-store
lipo -create -output target/universal-store/naqsha \
  target/aarch64-apple-darwin/release/naqsha target/x86_64-apple-darwin/release/naqsha

rm -rf "$OUT"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/universal-store/naqsha "$APP/Contents/MacOS/naqsha"
cp assets/Naqsha.icns "$APP/Contents/Resources/Naqsha.icns"
sed -e "s/__VERSION__/$VERSION/g" -e "s/__BUILD__/$BUILD/g" macos/Info.plist > "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"
cp "$PROFILE" "$APP/Contents/embedded.provisionprofile"

# the sandbox entitlements, plus the app's identity in the team (they must match the profile)
TEAM=$(perl -ne 'print $1 if /\(([A-Z0-9]{10})\)/' <<<"$APP_IDENTITY")
[[ -n "$TEAM" ]] || { echo "Couldn't read the team ID from APP_IDENTITY (it ends in \"(TEAMID)\")"; exit 1; }
ENT=$OUT/Naqsha.entitlements
TEAM="$TEAM" perl -pe 's|</dict>|  <key>com.apple.application-identifier</key><string>$ENV{TEAM}.com.nixpx.naqsha</string>\n  <key>com.apple.developer.team-identifier</key><string>$ENV{TEAM}</string>\n</dict>|' \
  macos/Naqsha.entitlements > "$ENT"

# sign the app with its sandbox, then the installer
codesign --force --timestamp --options runtime --entitlements "$ENT" --sign "$APP_IDENTITY" "$APP"
codesign --verify --strict --verbose=2 "$APP"
productbuild --component "$APP" /Applications --sign "$PKG_IDENTITY" "$OUT/Naqsha-$VERSION.pkg"

echo
echo "Built $OUT/Naqsha-$VERSION.pkg (version $VERSION, build $BUILD)."
echo "Upload it with Apple's Transporter app (free on the Mac App Store): drag the .pkg in, click Deliver."
