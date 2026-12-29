#!/bin/bash
# Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
set -eu
export MACOSX_DEPLOYMENT_TARGET=12.0
dist="${DIST_DIR:-dist}"
app="$dist/Kroivo.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cargo build --locked --release
if [ "${1:-}" = universal ]; then
  cargo build --locked --release --target x86_64-apple-darwin
  lipo -create target/release/kroivo target/x86_64-apple-darwin/release/kroivo -output "$app/Contents/MacOS/Kroivo"
else
  cp target/release/kroivo "$app/Contents/MacOS/Kroivo"
fi
cp packaging/Info.plist "$app/Contents/"
cp LICENSE "$dist/LICENSE.txt"
cp NOTICE "$dist/NOTICE.txt"
cp packaging/Kroivo.icns "$app/Contents/Resources/"
xattr -cr "$app"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --norsrc --keepParent "$app" "$dist/Kroivo-macOS.zip"
(cd "$dist" && zip -q Kroivo-macOS.zip LICENSE.txt NOTICE.txt)
