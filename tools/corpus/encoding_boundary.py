"""Measure decoded CSV values around the encoding sample limit using compare.py."""

import argparse
from pathlib import Path
import runpy
import tempfile

SAMPLE = 65_536
JUDGE = runpy.run_path(str(Path(__file__).with_name("compare.py")))["judge"]
CODECS = ("utf-8", "utf-8-sig", "cp932", "euc_jp", "cp1252",
          "utf-16-le", "utf-16-be")


def sample(codec, early, offset):
    phrase = "école €" if codec == "cp1252" else "あいう東京"
    first = phrase if early else "test"
    start = f"id,note\r\n001,{first}\r\n002,"
    prefix = start.encode(codec)
    filler, remainder = divmod(SAMPLE + offset - len(prefix), len("x".encode(codec)) - len("".encode(codec)))
    if remainder:
        return None  # UTF-16 code units start at even offsets.
    body = start + "x" * filler
    if len(body.encode(codec)) != SAMPLE + offset:
        raise ValueError("Incorrect boundary")
    return (body + phrase + '\r\n003,"a,b"\r\n').encode(codec)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "boundary.csv"
        for codec in CODECS:
            for early in (True, False):
                for offset in (-4, -2, -1, 0, 1, 2):
                    data = sample(codec, early, offset)
                    if data is None:
                        continue
                    path.write_bytes(data)
                    row = dict(set="", file=path.name, delimiter=",", encoding=codec)
                    result = JUDGE(row, directory, args.binary)
                    if path.read_bytes() != data:
                        raise RuntimeError("Input changed")
                    print(codec, "early" if early else "late", offset, result, sep="\t")
                    if result not in ("exact", "MISMATCH"):
                        raise RuntimeError(result)


if __name__ == "__main__":
    main()
