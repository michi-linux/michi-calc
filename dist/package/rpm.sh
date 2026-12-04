#!/usr/bin/env bash
# michi-calc-<version>-1.x86_64.rpm
#   rpm.sh <michi-calc binary> <output dir>
set -euo pipefail
bin=$1 out=$2
root=$(cd "$(dirname "$0")/../.." && pwd)
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

"$root/dist/stage.sh" "$bin" "$work/stage" /usr
rpmbuild -bb "$root/dist/michi-calc.spec" \
  --define "_topdir $work/rpm" \
  --define "pkgversion $ver" \
  --define "source_date_epoch_from_changelog 0" \
  --define "stagedir $work/stage" >/dev/null
mkdir -p "$out"
cp "$work"/rpm/RPMS/x86_64/michi-calc-"$ver"-1.*.rpm "$out/"
ls "$out"/michi-calc-"$ver"-1.*.rpm
