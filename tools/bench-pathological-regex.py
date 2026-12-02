#!/usr/bin/env python3
"""Measure the existing pathological-regex regression test, excluding compilation."""

import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parent.parent
TEST = "find_query::tests::pathological_patterns_finish_on_long_cells"
REPETITIONS = 5
TIMEOUT_SECONDS = 30


def run_test(executable):
    started = time.perf_counter()
    result = subprocess.run(
        [executable, TEST, "--exact", "--test-threads=1"],
        cwd=ROOT,
        text=True,
        capture_output=True,
        timeout=TIMEOUT_SECONDS,
        check=True,
    )
    elapsed = time.perf_counter() - started
    if "1 passed; 0 failed" not in result.stdout:
        raise RuntimeError(f"Expected exactly one successful test:\n{result.stdout}")
    return elapsed


def main():
    build = subprocess.run(
        [os.environ.get("CARGO", "cargo"), "test", "--release", "--locked",
         "-p", "nene-ledger-core", "--no-run", "--message-format=json"],
        cwd=ROOT,
        text=True,
        stdout=subprocess.PIPE,
        check=True,
    )
    artifacts = [json.loads(line) for line in build.stdout.splitlines()]
    executables = [item["executable"] for item in artifacts
                   if item.get("reason") == "compiler-artifact"
                   and item.get("executable")
                   and item.get("profile", {}).get("test")]
    if len(executables) != 1:
        raise RuntimeError(f"Expected one core test executable, found {len(executables)}")
    load = list(os.getloadavg()) if hasattr(os, "getloadavg") else None
    run_test(executables[0])  # Warm up once; exclude this result.
    elapsed = [run_test(executables[0]) for _ in range(REPETITIONS)]
    revision = subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    print(json.dumps({
        "revision": revision,
        "platform": platform.platform(),
        "logical_cpus": os.cpu_count(),
        "load_before_runs": load,
        "profile": "release",
        "test": TEST,
        "timeout_seconds_per_run": TIMEOUT_SECONDS,
        "warmup_runs": 1,
        "measured_runs": REPETITIONS,
        "elapsed_seconds": elapsed,
        "median_seconds": statistics.median(elapsed),
        "scope": "whole test process, including startup, allocations, compilation of patterns, matching and replacement",
    }, indent=2))


if __name__ == "__main__":
    main()
