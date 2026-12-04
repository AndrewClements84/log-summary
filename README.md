# log-summary

Find the services producing the most errors in JSON Lines logs.

[![CI](https://github.com/AndrewClements84/log-summary/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AndrewClements84/log-summary/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/AndrewClements84/log-summary)](https://github.com/AndrewClements84/log-summary/releases/latest)

`log-summary` counts valid entries, errors, and invalid lines, then ranks services by error count. It reads the file once without loading the whole log into memory.

## Download

Standalone binaries are available for Windows x64 and Linux x64. Rust is not required to run them.

| Platform | v0.1.0 download | SHA-256 |
| --- | --- | --- |
| Windows x64 | [ZIP archive](https://github.com/AndrewClements84/log-summary/releases/download/v0.1.0/log-summary-0.1.0-x86_64-pc-windows-gnu.zip) | [Checksum](https://github.com/AndrewClements84/log-summary/releases/download/v0.1.0/log-summary-0.1.0-x86_64-pc-windows-gnu.zip.sha256) |
| Linux x64 | [tar.gz archive](https://github.com/AndrewClements84/log-summary/releases/download/v0.1.0/log-summary-0.1.0-x86_64-unknown-linux-musl.tar.gz) | [Checksum](https://github.com/AndrewClements84/log-summary/releases/download/v0.1.0/log-summary-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256) |

Extract the archive and open a terminal in the extracted directory. Each package includes the executable and an example log. The Linux binary uses musl and does not require a particular glibc version.

[All releases and release notes](https://github.com/AndrewClements84/log-summary/releases)

## Quick start

Run the included example on **Windows (PowerShell)**:

```powershell
.\log-summary.exe .\examples\app.jsonl --top 2
```

Or on **Linux**:

```sh
./log-summary examples/app.jsonl --top 2
```

Output:

```text
Valid entries: 4
Error entries: 3
Invalid lines: 1
Top services by errors:
       2  "worker"
       1  "api"
```

Replace the example path with your own log file to summarise it.

## Usage

```text
log-summary [OPTIONS] <PATH>
```

| Argument or option | Description |
| --- | --- |
| `<PATH>` | Log file containing one JSON object per line. |
| `--top <N>` | Maximum number of services to show. Defaults to `5`. |
| `--top 0` | Show totals only. |
| `-h, --help` | Show command help. |
| `-V, --version` | Show the installed version. |

Services are ranked by error count, highest first. Ties are sorted by service name.

## Input format

Each line must be a UTF-8 JSON object with non-blank string fields `level` and `service`:

```jsonl
{"level":"INFO","service":"api","message":"Request accepted"}
{"level":"ERROR","service":"worker","message":"Job timed out"}
```

- `ERROR` is matched case-insensitively: `error` and `Error` also count as errors.
- Service names are case-sensitive.
- Extra fields, such as `message` or timestamps, are ignored.
- Invalid records, including blank lines and missing fields, are counted as invalid lines; processing continues.
- File I/O errors produce an error message and a non-zero exit status.

## Memory use

The tool reuses a single line buffer and keeps one counter per service that generated an error. Memory use depends on the longest line and the number of distinct error-producing services.

## Verify a download

On Windows, compare the hash from this command with the matching `.sha256` file. Letter case does not matter.

```powershell
Get-FileHash .\log-summary-0.1.0-x86_64-pc-windows-gnu.zip -Algorithm SHA256
```

On Linux, keep the archive and its checksum file in the same directory and run:

```sh
sha256sum -c log-summary-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256
```

## Build from source

With a stable Rust toolchain installed, run these commands from the repository root:

```sh
cargo build --locked --release
cargo run --locked --release -- examples/app.jsonl --top 2
```

See the [development guide](https://github.com/AndrewClements84/log-summary/blob/main/docs/development.md) for tests, benchmarks, and release packaging.

## Issues

[Report a bug or suggest an improvement](https://github.com/AndrewClements84/log-summary/issues). Include the command you ran and a small, anonymised input example where possible.
