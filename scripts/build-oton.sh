#!/bin/bash
# Builds oton, the menu-bar recorder that ships inside Wolfgang.app (Ully.app, Burgunde.app) as
# Contents/Library/LoginItems/oton.app. Called by scripts/build-app.sh; the result is target/oton/oton.app.
#
#   scripts/build-oton.sh            # version from tauri.conf.json
#
# Signing: oton records from the microphone, and macOS ties that permission to the code signature.
# Wolfgang itself is ad-hoc signed (a new identity with every build), which would mean asking for the
# microphone again after every update. So oton alone is signed with the stable self-signed identity
# "oton Local" (scripts/make-oton-cert.sh, lives in this Mac's keychain). Tauri signs only the outer app
# (no --deep), so this signature survives inside Wolfgang.app.
# Without the identity the build stops, unless OTON_ADHOC=1 (CI fallback: works, but asks for the
# microphone again after each update).
#
# Needs: Swift 6 (Command Line Tools are enough).

set -euo pipefail
cd "$(dirname "$0")/.."

VERSION=$(python3 -c "import json; print(json.load(open('crates/wolfgang-app/tauri.conf.json'))['version'])")
IDENTITY="${OTON_SIGN_IDENTITY:-oton Local}"
OUT=target/oton
APP="$OUT/oton.app"

(cd oton && swift build -c release --arch arm64 2>&1 | grep -vE "^\[[0-9]+/[0-9]+\]" || true)
BIN=$(cd oton && swift build -c release --arch arm64 --show-bin-path)
[[ -x "$BIN/oton" && -x "$BIN/ot" ]] || { echo "oton wurde nicht gebaut"; exit 1; }

# Alfred workflow (keyword: ot), opened from oton's menu (Einrichtung).
rm -rf "$OUT/alfred" && mkdir -p "$OUT/alfred"
cp oton/alfred/info.plist "$OUT/alfred/info.plist"
cp oton/Resources/icon/oton.png "$OUT/alfred/icon.png"
(cd "$OUT/alfred" && rm -f ../oton.alfredworkflow && zip -q ../oton.alfredworkflow info.plist icon.png)

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp oton/Resources/Info.plist "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" -c "Set :CFBundleVersion $VERSION" "$APP/Contents/Info.plist"
cp oton/Resources/oton.icns "$APP/Contents/Resources/oton.icns"
cp "$OUT/oton.alfredworkflow" "$APP/Contents/Resources/oton.alfredworkflow"
cp "$BIN/oton" "$BIN/ot" "$APP/Contents/MacOS/"

if security find-identity -v -p codesigning | grep -q "\"$IDENTITY\""; then
  SIGN="$IDENTITY"
elif [[ "${OTON_ADHOC:-}" == 1 ]]; then
  echo "⚠︎ Signiere oton ad-hoc (OTON_ADHOC=1): nach jedem Update fragt macOS wieder nach dem Mikrofon."
  SIGN="-"
else
  echo "✗ Signier-Identität „$IDENTITY“ fehlt im Schlüsselbund."
  echo "  Einmal: scripts/make-oton-cert.sh (neu) – oder die alte „oton Local“ aus dem Schlüsselbund importieren,"
  echo "  damit installierte otons ihre Mikrofon-Erlaubnis behalten. Notlösung: OTON_ADHOC=1."
  exit 1
fi
codesign --force --options runtime --timestamp=none --sign "$SIGN" --identifier local.oton.ot "$APP/Contents/MacOS/ot"
codesign --force --options runtime --timestamp=none --sign "$SIGN" --entitlements oton/Resources/oton.entitlements "$APP"
codesign --verify --strict "$APP"
echo "oton $VERSION ($APP, signiert: $SIGN)"
