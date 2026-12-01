import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from time import perf_counter


MIB = 1024 * 1024


def generate_log(path, target_bytes):
    rows = (
        json.dumps(
            {
                "level": "ERROR" if index % 5 == 0 else "INFO",
                "service": f"service-{index % 64:02d}",
                "message": "Synthetic event for the log summariser benchmark. " * 2,
            }
        ).encode("ascii") + b"\n"
        for index in range(8192)
    )
    block = b"".join(rows)
    blocks, remaining = divmod(target_bytes, len(block))
    with path.open("wb") as log:
        for _ in range(blocks):
            log.write(block)
        log.write(block[:block.rfind(b"\n", 0, remaining) + 1])
    return path.stat().st_size


def measure_windows(command):
    import ctypes
    from ctypes import wintypes

    class ProcessMemoryCounters(ctypes.Structure):
        _fields_ = [
            ("size", wintypes.DWORD),
            ("page_faults", wintypes.DWORD),
            ("peak_working_set", ctypes.c_size_t),
            ("remaining_memory_counters", ctypes.c_size_t * 7),
        ]

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    open_process = kernel32.OpenProcess
    open_process.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    open_process.restype = wintypes.HANDLE
    close_handle = kernel32.CloseHandle
    close_handle.argtypes = [wintypes.HANDLE]
    query_memory = ctypes.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
    query_memory.argtypes = [
        wintypes.HANDLE, ctypes.POINTER(ProcessMemoryCounters), wintypes.DWORD
    ]
    query_memory.restype = wintypes.BOOL

    with subprocess.Popen(command, stdout=subprocess.DEVNULL) as process:
        # PROCESS_QUERY_INFORMATION | PROCESS_VM_READ
        handle = open_process(0x0410, False, process.pid)
        if not handle:
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            if process.wait() != 0:
                raise subprocess.CalledProcessError(process.returncode, command)
            size = ctypes.sizeof(ProcessMemoryCounters)
            counters = ProcessMemoryCounters(size=size)
            if not query_memory(handle, ctypes.byref(counters), size):
                raise ctypes.WinError(ctypes.get_last_error())
            return counters.peak_working_set
        finally:
            close_handle(handle)


def measure_linux(command):
    result = subprocess.run(
        ["/usr/bin/time", "-f", "%M", *command],
        stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, check=True,
    )
    return int(result.stderr.strip()) * 1024


def main():
    parser = argparse.ArgumentParser(description="Benchmark a release build of log-summary.")
    parser.add_argument("binary", type=Path)
    parser.add_argument("--mib", type=int, default=1024)
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    if args.mib < 1 or args.runs < 1:
        parser.error("--mib and --runs must be at least 1")
    if not args.binary.is_file():
        parser.error(f"binary not found: {args.binary}")
    if sys.platform not in ("win32", "linux"):
        parser.error("the benchmark supports Windows and Linux")
    measure = measure_windows if sys.platform == "win32" else measure_linux

    with tempfile.NamedTemporaryFile(
        prefix="log-summary-", suffix=".jsonl", dir=".", delete=False
    ) as temp:
        log = Path(temp.name)
    try:
        size = generate_log(log, args.mib * MIB)
        print(f"Input: {size:,} bytes across 64 possible services")
        for run in range(1, args.runs + 1):
            start = perf_counter()
            peak_memory = measure([str(args.binary.resolve()), str(log)])
            elapsed = perf_counter() - start
            print(f"Run {run}: {elapsed:.3f} s, {peak_memory / MIB:.2f} MiB peak resident memory")
    finally:
        log.unlink()


if __name__ == "__main__":
    main()
