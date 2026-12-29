#!/bin/bash
# Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE in README.txt for section 7(b).
set -euo pipefail
export PATH=/usr/bin:/bin
cd -- "$(dirname -- "$0")"
fail() { echo "Kroivo: $*" >&2; exit 1; }
field() { plutil -extract "$1" raw -o - kroivo.json; }
name=$(field name)
count=$(field count)
expected=$(field sha256)
[[ -n "$name" && "$name" != */* && "$name" != . && "$name" != .. ]] || fail "Invalid filename"
[[ "$count" =~ ^[1-9][0-9]{0,5}$ && "$expected" =~ ^[a-f0-9]{64}$ ]] || fail "Invalid kroivo.json"
dest="./$name"
[[ ! -e "$dest" && ! -L "$dest" ]] || fail "File already exists: $name"
balanced=$(field balanced 2>/dev/null || echo false)
size=$(field size)
chunk=$(field chunk)
[[ "$size" =~ ^[1-9][0-9]*$ && "$chunk" =~ ^[1-9][0-9]*$ ]] || fail "Invalid kroivo.json"
for ((i=1; i<=count; i++)); do
    printf -v part 'part-%06d.bin' "$i"
    [[ -f "$part" && ! -L "$part" ]] || fail "Missing part: $part"
    length=$chunk
    if [[ "$balanced" == true || "$balanced" == 1 ]]; then
        length=$((size / count + (i <= size % count)))
    elif (( i == count )); then
        length=$((size - (count - 1) * chunk))
    fi
    [[ $(stat -f %z "$part") == "$length" ]] || fail "Incomplete part: $part"
done
tmp=$(mktemp -d ./.kroivo-XXXXXXXX)
trap 'rm -f "$tmp/partial"; rmdir "$tmp"' EXIT
trap 'exit 1' INT TERM HUP

stream_parts() {
    local i part
    for ((i=1; i<=count; i++)); do
        printf -v part 'part-%06d.bin' "$i"
        [[ -f "$part" && ! -L "$part" ]] || fail "Missing part: $part"
        echo "Joining / Сборка   $i / $count" >&2
        cat "$part" || exit 1
    done
}
hash=$(stream_parts | tee "$tmp/partial" | openssl dgst -sha256) || fail "Cannot read or write file"
if [[ "${hash##* }" != "$expected" ]]; then
    for ((i=1; i<=count; i++)); do
        printf -v part 'part-%06d.bin' "$i"
        digest=$(field "hashes.$((i-1))") || break
        actual=$(openssl dgst -sha256 "$part")
        [[ "${actual##* }" == "$digest" ]] || fail "SHA-256 mismatch: $part"
    done
    fail "SHA-256 mismatch / Файл повреждён"
fi
[[ ! -e "$dest" && ! -L "$dest" ]] || fail "File already exists"
mv -n "$tmp/partial" "$dest"
[[ ! -e "$tmp/partial" ]] || fail "File already exists"
echo "SHA-256 OK · Done / Готово: $name"
