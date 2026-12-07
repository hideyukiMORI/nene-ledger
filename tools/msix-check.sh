#!/usr/bin/env bash
# MSIX の 4 桁の版の写し方を確かめる（ADR 0035 の決定 3・GitHub Issue #342）。写せない版は写さずに止まること。
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
cases=0
expect() {
  cases=$((cases + 1))
  local got
  got="$(bash tools/msix.sh version "$1" 2>/dev/null || echo REFUSED)"
  if [ "${got}" != "$2" ]; then
    echo "msix-check: $1 → ${got}（期待 $2）" >&2
    fail=1
  fi
}
expect 0.1.0-preview.1 0.1.1.0
expect 0.1.0-preview.2 0.1.2.0
expect 0.1.0 0.1.99.0
expect 0.1.1 0.1.199.0
expect 1.0.0 1.0.99.0
expect 1.2.3-preview.98 1.2.398.0
expect 0.1.0-beta.1 REFUSED
expect 0.1.0-preview.99 REFUSED
expect 65535.65535.654 65535.65535.65499.0
expect 0.1.655-preview.35 0.1.65535.0
expect 0.1.655-preview.36 REFUSED
expect 0.1.655 REFUSED
expect 65536.1.0 REFUSED
expect 1.65536.0 REFUSED
expect 0.1.18446744073709551616 REFUSED
expect 18446744073709551616.1.0 REFUSED
expect 0.1.0- REFUSED
expect 0.1.08 REFUSED
expect 0.01.0 REFUSED
expect 00.1.0 REFUSED
expect 0.1.0-preview.08 REFUSED
expect 0.1.0-preview.0 REFUSED
expect 0.1.0-preview.100 REFUSED
expect 0.1.0-preview.18446744073709551616 REFUSED
expect 0.1.0+build REFUSED
expect 0.1 REFUSED
expect 0.1.0.0 REFUSED
expect '' REFUSED
# 引数不足/過多は拒否する。
for args in missing extra; do
  if [ "${args}" = missing ]; then
    command=(bash tools/msix.sh version)
  else
    command=(bash tools/msix.sh version 0.1.0 extra)
  fi
  if CARGO=false "${command[@]}" >/dev/null 2>&1; then
    echo "msix-check: ${args}を拒否しなかった" >&2
    fail=1
  fi
done
# 今の Cargo.toml の版が写せること。
current="$(cargo pkgid -p nene-ledger | sed 's/.*@//')"
bash tools/msix.sh version "${current}" > /dev/null || { echo "msix-check: 今の版 ${current} を写せない" >&2; fail=1; }
[ "${fail}" = 0 ] && echo "msix-check: 版の写し方 ${cases} 例・引数2例と今の版 ${current} → $(bash tools/msix.sh version "${current}")"
exit "${fail}"
