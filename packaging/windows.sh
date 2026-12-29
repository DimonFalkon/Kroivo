#!/bin/bash
# Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
set -eu
target=x86_64-pc-windows-gnu
export WINDRES="${WINDRES:-x86_64-w64-mingw32-windres}"
cargo build --locked --release --target "$target"
dist="${DIST_DIR:-dist}"
out="$dist/Kroivo-Windows"
mkdir -p "$out"
cp LICENSE "$out/LICENSE.txt"
cp NOTICE "$out/NOTICE.txt"
cp "target/$target/release/kroivo.exe" "$out/Kroivo.exe"
loaders=(target/$target/release/build/webview2-com-sys-*/out/x64/WebView2Loader.dll)
cp "${loaders[0]}" "$out/"
(cd "$dist" && zip -q Kroivo-Windows-x64.zip Kroivo-Windows/{Kroivo.exe,WebView2Loader.dll,LICENSE.txt,NOTICE.txt})
