#!/usr/bin/env python3
"""文言の表（core の wording*）の外にある、日本語・中国語の字を含む文字列リテラルを一覧する（LANG-01・#1474）。

製品のコードから試験（`#[cfg(test)]` 以降・`*tests*.rs`・`tests/`）と行の注を除いて数える。
画面の文言なら文言の表へ移す。読みがなの検索語・`#[expect]` の理由・字形の探り・言語の自称は対象外として残る。
使い方: python3 -I tools/cjk-literals.py [リポジトリの根]
"""

import pathlib
import re
import sys

LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"')
CJK = re.compile(r"[\u3040-\u30ff\u4e00-\u9fff]")


def scan(root: pathlib.Path) -> dict[str, list[tuple[int, str]]]:
    hits: dict[str, list[tuple[int, str]]] = {}
    for path in sorted(root.glob("crates/*/src/**/*.rs")):
        name = path.name
        if name.startswith("wording") or "tests" in name or "tests" in path.parts:
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            stripped = line.strip()
            if stripped.startswith("#[cfg(test)]"):
                break
            if stripped.startswith("//"):
                continue
            for match in LITERAL.finditer(line):
                if CJK.search(match.group(1)):
                    hits.setdefault(str(path.relative_to(root)), []).append((number, match.group(1)))
    return hits


def main() -> None:
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    hits = scan(root)
    for path, lines in hits.items():
        print(f"{path}: {len(lines)}")
        for number, text in lines:
            print(f"  {number}: {text[:80]}")
    print(f"files {len(hits)}, literals {sum(len(v) for v in hits.values())}")


if __name__ == "__main__":
    main()
