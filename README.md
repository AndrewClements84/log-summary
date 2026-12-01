# log-summary

[![CI](https://github.com/AndrewClements84/log-summary/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AndrewClements84/log-summary/actions/workflows/ci.yml)

`log-summary` is a Rust command-line tool for summarising JSON Lines logs. It counts valid entries and errors, ranks services by error count, and reports how many lines it skipped.

## Run the example

Run this command from the project directory with a stable Rust toolchain and Cargo installed.

```sh
cargo run --release -- examples/app.jsonl --top 2
```

```text
Valid entries: 4
Error entries: 3
Invalid lines: 1
Top services by errors:
       2  "worker"
       1  "api"
```

Each line must be a JSON object with non-blank string fields `level` and `service`. The tool ignores extra fields. It matches `ERROR` case-insensitively and treats service names as case-sensitive. Invalid records, including blank lines, count toward the skipped-line total. File I/O errors exit with a failure status.

`--top` defaults to 5. Use `--top 0` for totals only. Services with the same error count appear in name order.

## How it uses memory

The tool reads the file once through a buffered reader and reuses the same line buffer. It retains one counter per service that generated an error. Memory use therefore depends on the longest line and the distinct error-producing services, even as the number of records grows.

## Test and benchmark

```sh
cargo test
cargo build --release
```

The Python 3 benchmark generates about 1 GiB of synthetic JSON Lines, runs the release executable three times, and reports wall-clock time and peak resident memory. It excludes input generation and compilation from the measurements. It needs about 1 GiB of free space in the current directory for a temporary file.

```powershell
python bench/benchmark.py target/release/log-summary.exe
```

The Linux command requires GNU `time`.

```sh
python3 bench/benchmark.py target/release/log-summary
```

Add `--mib 64 --runs 1` for a shorter run. Disk caching, record shape and the number of distinct services affect the results.

### Example results

This Windows x64 benchmark used Rust 1.100.1 and a 1,073,741,707-byte input containing 64 distinct service names.

| Run | Elapsed | Peak resident memory |
| --- | ---: | ---: |
| 1 | 2.951 s | 6.64 MiB |
| 2 | 1.153 s | 5.18 MiB |
| 3 | 1.155 s | 5.17 MiB |
