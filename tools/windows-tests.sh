#!/usr/bin/env bash
# Windows のターゲットの単体テストを、WSL の相互運用で Windows で直に走らせる（GitHub Issue #211）。
#
# `make test` は Linux のターゲットだけを走らせ、`make lint-windows` は Windows のターゲットを組み立てるだけ。ここでは
# テストの exe を `x86_64-pc-windows-gnu` で作り、Windows の一時フォルダに写して走らせる。
#
# テストは組み立てたときの Linux の道筋（`CARGO_MANIFEST_DIR`・`CARGO_TARGET_TMPDIR`）で見本のファイルを開く。Windows は
# `/home/...` のような道筋を「今のドライブの根」からの道筋として読むので、一時フォルダの中に同じ道筋で見本の写しを置き、
# 空いたドライブの文字を `subst` でそこに当て、そのドライブから走らせる。終わったら `subst` を外す。
#
# 🔴 これは単体テストを Windows の OS の上で走らせるだけ。窓・IME・画面の倍率・Excel とのクリップボードの確かめ
# （施主の実機・QLT-013）の代わりにはならない。
set -euo pipefail
cd "$(dirname "$0")/.."
CARGO="${CARGO:-cargo}"

# bash tools/windows-tests.sh <試験名の一部> ... は、どれかに当たる試験だけを直列に走らせる。
# cmd.exe に渡す前に Rust の試験名に使う字だけに限る。引数なしでは従来の全件。
filters=""
for pattern in "$@"; do
  if [[ ! "$pattern" =~ ^[a-zA-Z0-9_:]+$ ]]; then
    echo "test-windows: 試験名は英数字・下線・コロンだけで指定する" >&2
    exit 2
  fi
  filters+=" $pattern"
done
if [ -n "$filters" ]; then
  filters+=" --test-threads=1"
fi

if ! command -v cmd.exe >/dev/null || ! command -v wslpath >/dev/null; then
  echo "test-windows: WSL の相互運用（cmd.exe・wslpath）が無い。WSL の上でだけ走らせられる" >&2
  exit 2
fi

# cmd.exe は WSL の中のフォルダから呼ぶと UNC の警告を出し、失敗の終了コードを返すことがあるので、出力だけを見る。
win() { { cmd.exe /c "$1" 2>/dev/null || true; } | iconv -f CP932 -t UTF-8 -c | tr -d '\r'; }

repo="$(pwd)"
temp_win="$(win 'echo %TEMP%' | tail -1)"
work="$(mktemp -d "$(wslpath "${temp_win}")/nene-ledger-tests.XXXXXXXX")"
drive=""
cleanup() {
  if [ -n "$drive" ]; then
    win "subst ${drive}: /d" >/dev/null
  fi
  rm -rf -- "$work"
}
trap cleanup EXIT
root="${work}/root"
bin="${work}/bin"
# 🔴 ターゲットを指して組み立てたテストの `CARGO_TARGET_TMPDIR` は `<組み立て先>/<ターゲット>/tmp`（`target/tmp` ではない）。
# 無いと、そこへ書くテストが「道筋が無い」で落ちる（ほかのテストが先に作れば通るので、走らせる順で結果が変わった）。
# 組み立て先は `CARGO_TARGET_DIR` で替えられるので、cargo に聞く。
target_dir="$("$CARGO" metadata --format-version 1 --no-deps | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
mkdir -p "${bin}" "${root}/test-temp" "${root}${target_dir}/x86_64-pc-windows-gnu/tmp"

# テストの exe を作る（X11 のクレートは除く）。
"$CARGO" test --no-run --locked --workspace \
  --exclude nene-ledger-ui-x11 --exclude nene-ledger-adapters-x11 \
  --target x86_64-pc-windows-gnu --message-format=json |
  python3 -I -c '
import json, sys
for line in sys.stdin:
    try:
        message = json.loads(line)
    except ValueError:
        continue
    if message.get("reason") == "compiler-artifact" and message.get("executable") \
            and message.get("profile", {}).get("test"):
        print(message["executable"])
' > "$work/exes"
mapfile -t exes < "$work/exes"
if [ "${#exes[@]}" -eq 0 ]; then
  echo "test-windows: テストの exe を作れなかった（cargo test --no-run --target x86_64-pc-windows-gnu を見る）" >&2
  exit 1
fi

# 見本のファイルを、組み立てたときと同じ道筋で写す。
while IFS= read -r fixtures; do
  mkdir -p "${root}${repo}/${fixtures}"
  cp -r "${fixtures}/." "${root}${repo}/${fixtures}/"
done < <(find crates -maxdepth 3 -type d -name fixtures)

root_win="$(wslpath -w "${root}")"
# 🔴 相互運用は cmd.exe へ渡す引用符を崩す（`"C:\...` が `\C:\...` になる）ので、空白の無い道筋だけを受ける。
case "${root_win}" in *" "*) echo "test-windows: 一時フォルダの道筋に空白がある（${root_win}）" >&2; exit 1 ;; esac
# 実際に割り当てに成功した文字だけを使い、他の実行が先に取った文字は外さない。
for letter in N O P Q R S T U V W X Y; do
  if [ "$(win "subst ${letter}: ${root_win} && echo assigned" | tail -1)" = "assigned" ]; then
    drive="${letter}"
    break
  fi
done
if [ -z "${drive}" ]; then
  echo "test-windows: 空いているドライブの文字が無い" >&2
  exit 1
fi

# std::env::temp_dir() を使う見本もこの実行の中に置く。set の値に末尾の空白を入れない。
# 試験を起動する cmd.exe とその子だけに効き、Windows 側の設定は変えない。
test_temp="${drive}:\test-temp"
matched=0
failed=0
for exe in "${exes[@]}"; do
  name="$(basename "${exe}")"
  # xtask はリポジトリそのもの（git・文書）を読むので、Windows では走らせない。
  case "${name}" in xtask-*) continue ;; esac
  cp "${exe}" "${bin}/${name}"
  output="$(win "set TMP=${test_temp}&& set TEMP=${test_temp}&& ${drive}: && cd \\ && $(wslpath -w "${bin}/${name}")${filters}")"
  summary="$(printf '%s\n' "${output}" | grep -E '^test result' | tail -1 || true)"
  echo "${name%%-*}: ${summary:-（結果が無い）}"
  if ! printf '%s\n' "${summary}" | grep -q '^test result: ok'; then
    printf '%s\n' "${output}" | grep -E -A1 'panicked' | head -20 || true
    failed=1
  elif [[ "$summary" =~ ok[.][[:space:]][1-9] ]]; then
    matched=1
  fi
done
if [ -n "$filters" ] && [ "$matched" -eq 0 ]; then
  echo "test-windows: 一致して成功した試験が無い" >&2
  exit 1
fi
exit "${failed}"
