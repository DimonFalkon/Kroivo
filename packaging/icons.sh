#!/bin/bash
# Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
set -eu
mkdir -p target/Kroivo.iconset
# Build-time tools only: @resvg/resvg-js, ImageMagick and macOS iconutil.
node -e 'const fs=require("fs"),{Resvg}=require("@resvg/resvg-js");fs.writeFileSync("target/master.png",new Resvg(fs.readFileSync("packaging/icon.svg")).render().asPng())'
for n in 16 32 128 256 512; do
  magick target/master.png -resize ${n}x${n} PNG32:target/Kroivo.iconset/icon_${n}x${n}.png
  magick target/master.png -resize $((n*2))x$((n*2)) PNG32:target/Kroivo.iconset/icon_${n}x${n}@2x.png
done
iconutil -c icns -o packaging/Kroivo.icns target/Kroivo.iconset
magick target/master.png -trim +repage -define icon:auto-resize=256,128,64,48,32,16 packaging/Kroivo.ico
