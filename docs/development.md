# Development

## Build and test

Run commands from the repository root with a stable Rust toolchain installed.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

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

## Benchmarks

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
