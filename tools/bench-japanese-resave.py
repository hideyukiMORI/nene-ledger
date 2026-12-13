#!/usr/bin/env python3
"""Measure --resave on disposable Japanese CSVs, checking bytes after every run."""

import hashlib
from pathlib import Path
import statistics
import subprocess
import tempfile
import time

APP = Path(__file__).resolve().parents[1] / "target/release/nene-ledger"
CHUNK = 1 << 20  # crates/store/src/file_sink.rs


def generate(path, encoding, size):
    header = "id,city,note\r\n".encode(encoding)
    rows = '001,東京,"改行\r\nあり"\n002,大阪,"a""b"\r\n'.encode(encoding)
    block = rows * (CHUNK // len(rows))
    tail = "003,京都,".encode(encoding)
    blocks, rest = divmod(size - len(header) - len(tail), len(block))
    pairs, padding = divmod(rest, len(rows))
    with path.open("xb") as output:
        output.write(header)
        for _ in range(blocks):
            output.write(block)
        output.write(rows * pairs + tail + b"x" * padding)
    if path.stat().st_size != size:
        raise RuntimeError("Wrong input size")


def digest(path):
    result = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(CHUNK), b""):
            result.update(block)
    return result.hexdigest()


def measure(folder, encoding, size, repeats):
    path = folder / "table.csv"
    generate(path, encoding, size)
    expected = digest(path)
    times = []
    for _ in range(repeats):
        before = path.stat()
        start = time.perf_counter_ns()
        subprocess.run([APP, "--resave", path], check=True, stdout=subprocess.PIPE, timeout=120)
        times.append((time.perf_counter_ns() - start) / 1_000_000)
        if path.stat().st_ino == before.st_ino:
            raise RuntimeError("File was not replaced")
        if list(folder.iterdir()) != [path] or digest(path) != expected:
            raise RuntimeError(f"Changed bytes or leftover files: {encoding} {size}")
    print(encoding, size, expected, times, statistics.median(times), flush=True)


if __name__ == "__main__":
    for codec in ("utf-8-sig", "cp932", "euc_jp"):
        for length in (CHUNK - 1, CHUNK, CHUNK + 1, 256 * CHUNK + 1):
            with tempfile.TemporaryDirectory() as directory:
                measure(Path(directory), codec, length, 3 if length > 2 * CHUNK else 1)
