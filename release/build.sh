#!/bin/sh
set -e
version=0.1.0
export CARGO_HOME=/tmp/cargo CARGO_TARGET_DIR=/tmp/target SOURCE_DATE_EPOCH=1767225600
export RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=/tmp/cargo=cargo --remap-path-prefix=/src=yusr"
target=x86_64-unknown-linux-gnu
cd /src
cargo build --quiet --release --locked --target $target -p yusr
out=/tmp/yusr
mkdir -p "$out/nvim/lua" "$out/nvim/plugin" "$out/licenses"
cp /tmp/target/$target/release/yusr "$out/"
cp -r lua/. "$out/nvim/lua/"
cp plugin/yusr.lua "$out/nvim/plugin/"
cp LICENSE "$out/licenses/yusr.txt"
cargo tree --locked --target $target -p yusr -e normal --prefix none -f '{p}' | awk '{print $1 "-" substr($2, 2)}' | sort -u | grep -v '^yusr' | while read -r crate; do
  for file in "$CARGO_HOME"/registry/src/*/"$crate"/LICENSE* "$CARGO_HOME"/registry/src/*/"$crate"/COPYING* "$CARGO_HOME"/registry/src/*/"$crate"/UNLICENSE*; do
    [ -f "$file" ] && cp "$file" "$out/licenses/$crate-$(basename "$file")"
  done
  ls "$out/licenses/$crate-"* >/dev/null 2>&1 || { echo "no license: $crate"; exit 1; }
done
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$out/licenses/rust.html"
cat /usr/share/doc/libc6-dev/copyright /usr/share/common-licenses/LGPL-2.1 > "$out/licenses/glibc.txt"
chmod -R u=rwX,go=rX "$out"
cd /tmp
tar --sort=name --mtime=@$SOURCE_DATE_EPOCH --owner=0 --group=0 --numeric-owner -cf - yusr | gzip -9n > "/out/yusr-$version-x86_64.tar.gz"
