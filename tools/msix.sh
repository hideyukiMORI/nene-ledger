#!/usr/bin/env bash
# Microsoft Store に出す MSIX を作る（ADR 0035・GitHub Issue #342）。WSL の相互運用で Windows SDK の makepri.exe と
# makeappx.exe を呼ぶ（Linux に同じ道具が無いため）。ストアの側で署名するので、ここでは署名しない。
# 出力: out/msix/NeNeLedger_<4 桁の版>_x64.msix
#
#   tools/msix.sh            … 包みを作る
#   tools/msix.sh version V  … Cargo.toml の版 V（SemVer）を MSIX の 4 桁の版に写して出すだけ（試験と確かめ用）
set -euo pipefail
cd "$(dirname "$0")/.."
CARGO="${CARGO:-cargo}"

# SemVer の版を MSIX の 4 桁の版に写す。ストアの決まりで 4 桁目は 0。3 桁目に「修正の版 × 100 ＋ 先行版の番号」を置き、
# 正式の版は 99 にする（0.1.0-preview.1 → 0.1.1.0・0.1.0-preview.2 → 0.1.2.0・0.1.0 → 0.1.99.0・0.1.1 → 0.1.199.0）。
# SemVer の順と同じ順になる（先行版の番号は 1〜98）。
msix_version() {
  local semver="$1" major minor patch number build part
  # 算術評価の前に正規形と桁数を限定する。先頭ゼロ/巨大数をBashへ渡さない。
  if [[ ! "${semver}" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-preview\.([1-9][0-9]?))?$ ]]; then
    echo "msix: 版 ${semver} を写せない（X.Y.Z または X.Y.Z-preview.1〜98）" >&2
    return 1
  fi
  major="${BASH_REMATCH[1]}"
  minor="${BASH_REMATCH[2]}"
  patch="${BASH_REMATCH[3]}"
  number="${BASH_REMATCH[5]:-99}"
  if [ -n "${BASH_REMATCH[4]}" ] && [ "${number}" -gt 98 ]; then
    echo "msix: 先行版は preview.1〜preview.98 だけ写せる（${semver}）" >&2
    return 1
  fi
  for part in "${major}" "${minor}" "${patch}"; do
    if [ "${#part}" -gt 5 ] || [ "${part}" -gt 65535 ]; then
      echo "msix: 版 ${semver} はMSIXの範囲を超える" >&2
      return 1
    fi
  done
  build=$((patch * 100 + number))
  if [ "${build}" -gt 65535 ]; then
    echo "msix: 版 ${semver} のbuild ${build} は65535を超える" >&2
    return 1
  fi
  echo "${major}.${minor}.${build}.0"
}

if [ "${1:-}" = "version" ]; then
  if [ "$#" -ne 2 ]; then
    echo "msix: versionには版を1つ指定する" >&2
    exit 1
  fi
  msix_version "$2" || exit 1
  exit 0
fi

if ! command -v cmd.exe >/dev/null || ! command -v wslpath >/dev/null; then
  echo "msix: WSL の相互運用（cmd.exe・wslpath）が無い。Windows SDK の makeappx.exe を呼べない" >&2
  exit 2
fi
kits="/mnt/c/Program Files (x86)/Windows Kits/10/bin"
sdk="$(ls -d "${kits}"/10.* 2>/dev/null | sort -V | tail -1)"
if [ -z "${sdk}" ] || [ ! -x "${sdk}/x64/makeappx.exe" ]; then
  echo "msix: Windows SDK（makeappx.exe）が見つからない: ${kits}" >&2
  exit 2
fi

semver="$("$CARGO" pkgid -p nene-ledger | sed 's/.*@//')"
version="$(msix_version "${semver}")"
# shellcheck source=/dev/null
. packaging/msix/identity.env

make --no-print-directory notices-check
make --no-print-directory build-windows

win() { { cmd.exe /c "$1" 2>/dev/null || true; } | iconv -f CP932 -t UTF-8 -c | tr -d '\r'; }
temp_win="$(win 'echo %TEMP%' | tail -1)"
# 実行ごとに分け、以前の検証物や別の構築の領域を消さない。
work="$(mktemp -d "$(wslpath "${temp_win}")/nene-ledger-msix.XXXXXX")"
layout="${work}/layout"
mkdir -p "${layout}/Assets"
target_dir="$("$CARGO" metadata --format-version 1 --no-deps | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
cp "${target_dir}/x86_64-pc-windows-gnu/release/nene-ledger.exe" "${layout}/"
cp LICENSE THIRD-PARTY-NOTICES.txt "${layout}/"
mkdir -p "${layout}/checks"
cp packaging/checks/README.md packaging/checks/*.checks.txt "${layout}/checks/"
cp packaging/msix/Assets/*.png "${layout}/Assets/"
sed -e "s|@VERSION@|${version}|" \
    -e "s|@IDENTITY_NAME@|${IDENTITY_NAME}|" \
    -e "s|@PUBLISHER@|${PUBLISHER}|" \
    -e "s|@PUBLISHER_DISPLAY_NAME@|${PUBLISHER_DISPLAY_NAME}|" \
    packaging/msix/AppxManifest.xml.in > "${layout}/AppxManifest.xml"
if grep -q '@[A-Z_]*@' "${layout}/AppxManifest.xml"; then
  echo "msix: 埋めていない値がある" >&2
  exit 1
fi

name="NeNeLedger_${version}_x64.msix"
win_work="$(wslpath -w "${work}")"
# 大きさ違いのロゴ（targetsize）を選べるよう、資源の索引 resources.pri を作る。
"${sdk}/x64/makepri.exe" createconfig /cf "${win_work}\\priconfig.xml" /dq ja-JP /o > /dev/null
"${sdk}/x64/makepri.exe" new /pr "${win_work}\\layout" /cf "${win_work}\\priconfig.xml" \
  /of "${win_work}\\layout\\resources.pri" /o > /dev/null
"${sdk}/x64/makeappx.exe" pack /d "${win_work}\\layout" /p "${win_work}\\${name}" /o > /dev/null

mkdir -p out/msix
cp "${work}/${name}" "out/msix/${name}"
sha256sum "out/msix/${name}"
echo "out/msix/${name}（${semver} → ${version}・Identity: ${IDENTITY_NAME}）"
echo "msix: 作業領域 ${work}"
