# log-summary

[![CI](https://github.com/AndrewClements84/log-summary/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AndrewClements84/log-summary/actions/workflows/ci.yml)

`log-summary` is a Rust command-line tool for summarising JSON Lines logs. It counts valid entries and errors, ranks services by error count, and reports how many lines it skipped.

## Download and run

Release packages are built for Windows x64 (`.zip`) and Linux x64 (`.tar.gz`).
Once a release is published, download the matching archive from
[Releases](https://github.com/AndrewClements84/log-summary/releases) and extract it.
Each package contains the executable, this README, and `examples/app.jsonl`.
Rust is only needed to build from source.

From the extracted directory on Windows, run:

```powershell
.\log-summary.exe .\examples\app.jsonl --top 2
```

On Linux, run:

```sh
./log-summary examples/app.jsonl --top 2
```

The Linux build uses musl so it does not require a particular glibc version.
Each archive has a matching `.sha256` file. To check a Windows download, compare
`(Get-FileHash .\log-summary-0.1.0-x86_64-pc-windows-gnu.zip -Algorithm SHA256).Hash`
with the hash in its `.sha256` file (letter case does not matter).
On Linux, run `sha256sum -c log-summary-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256`.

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

## Package a release

With PowerShell 7 installed, use the self-contained GNU Rust toolchain to build a local Windows package:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup run stable-x86_64-pc-windows-gnu pwsh -NoProfile -File scripts/package.ps1
```

The archive and checksum are written to `target/packages/`. On Linux, install
`musl-tools` and the Rust target first:

```sh
rustup target add x86_64-unknown-linux-musl
pwsh -NoProfile -File scripts/package.ps1 -Target x86_64-unknown-linux-musl
```

The **Package** GitHub Actions workflow also builds both packages. Run it manually
to try packaging without creating a release. Pull requests that change packaging
inputs also build the packages; download them from the workflow's artifacts.

To prepare a release, set the version in `Cargo.toml`, refresh `Cargo.lock` with
`cargo check`, and commit the changes. Create and push a matching version tag
(for example, `v0.1.0`). The workflow checks the tag matches the package version,
tests both release builds, and attaches the archives and checksums to a **draft**
GitHub release. Review the draft and publish it when ready.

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
