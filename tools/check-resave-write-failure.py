#!/usr/bin/env python3
"""Linux: force EFBIG in --resave without filling a shared filesystem."""

from pathlib import Path
import resource
import signal
import subprocess
import tempfile

APP = Path(__file__).resolve().parents[1] / "target/debug/nene-ledger"
CHUNK = 1 << 20  # crates/store/src/file_sink.rs


def resave(path, cap, success):
    def limit_child():
        signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
        resource.setrlimit(resource.RLIMIT_FSIZE, (cap, cap))

    before = path.stat()
    result = subprocess.run(
        [APP, "--resave", path], capture_output=True, preexec_fn=limit_child, timeout=30
    )
    after = path.stat()
    if success:
        if result.returncode != 0 or before.st_ino == after.st_ino:
            raise RuntimeError(f"Expected replacement at {cap}: {result}")
    else:
        if result.returncode != 1 or b"Write(FileTooLarge)" not in result.stderr:
            raise RuntimeError(f"Expected write failure at {cap}: {result}")
        if before.st_ino != after.st_ino or before.st_mtime_ns != after.st_mtime_ns:
            raise RuntimeError(f"Original touched at {cap}")
    if list(path.parent.iterdir()) != [path]:
        raise RuntimeError(f"Unexpected files after saving at {cap}")


def main():
    header = "id,city\r\n".encode()
    row = "001,東京\r\n".encode()
    count, rest = divmod(CHUNK - len(header), len(row))
    original = header + row * count + b"002," + b"x" * rest + "大阪".encode()
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "table.csv"
        path.write_bytes(original)
        size = len(original)
        for cap in (0, CHUNK - 1, CHUNK, CHUNK + 1, size - 1, size):
            resave(path, cap, cap == size)
            if path.read_bytes() != original:
                raise RuntimeError(f"Changed bytes at {cap}")
            print(cap, "replaced" if cap == size else "preserved")


if __name__ == "__main__":
    main()
