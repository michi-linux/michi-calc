#!/usr/bin/env bash
# michi-calc_<version>-1_amd64.deb
#   deb.sh <michi-calc binary> <output dir>
set -euo pipefail
bin=$1 out=$2
root=$(cd "$(dirname "$0")/../.." && pwd)
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
maintainer='Mauricio Cerón Medina <ceron.maw@gmail.com>'
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

deb=$work/deb
"$root/dist/stage.sh" "$bin" "$deb" /usr
# Debian keeps the licence in the doc directory
install -Dm644 "$root/LICENSE" "$deb/usr/share/doc/michi-calc/copyright"
rm -r "$deb/usr/share/licenses"

# what the binary opens at run time: the window system libraries, and fc-match for the desktop's font
depends="libc6, libwayland-client0, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, fontconfig"
mkdir "$deb/DEBIAN"
cat >"$deb/DEBIAN/control" <<CONTROL
Package: michi-calc
Version: $ver-1
Architecture: amd64
Maintainer: $maintainer
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Depends: $depends
Section: math
Priority: optional
Homepage: https://github.com/michilinux/michi-calc
Description: Standard and Scientific calculator
 A calculator whose functions and key layout follow the Windows XP one, in a
 modern interface themed with Michi Carbonfox. It draws on the CPU and needs
 no GPU drivers.
CONTROL
mkdir -p "$out"
dpkg-deb --root-owner-group -Zxz --build "$deb" "$out/michi-calc_$ver-1_amd64.deb"
echo "$out/michi-calc_$ver-1_amd64.deb"
