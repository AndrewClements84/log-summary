#Requires -Version 7.0
# Requires a Rust toolchain for the selected target.
[CmdletBinding()]
param(
    [ValidateSet('x86_64-pc-windows-gnu', 'x86_64-unknown-linux-musl')]
    [string]$Target = $(if ($IsWindows) { 'x86_64-pc-windows-gnu' } else { 'x86_64-unknown-linux-musl' }),
    [string]$OutputDirectory = 'target/packages'
)

$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $metadata = & cargo metadata --locked --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Could not read Cargo metadata.' }
    $version = (($metadata | ConvertFrom-Json).packages | Where-Object name -EQ 'log-summary').version
    if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -cne "v$version") {
        throw "Release tag must match Cargo.toml version: v$version"
    }

    & cargo build --locked --release --target $Target
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }

    $name = "log-summary-$version-$Target"
    $executable = if ($Target -like '*-windows-*') { 'log-summary.exe' } else { 'log-summary' }
    $output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
    # A fresh staging directory prevents old files from entering a new package.
    $staging = Join-Path 'target/package-staging' ([guid]::NewGuid().ToString('N'))
    $package = Join-Path $staging $name
    New-Item -ItemType Directory -Force -Path $output, "$package/examples" | Out-Null
    Copy-Item "target/$Target/release/$executable" $package
    Copy-Item 'README.md' $package
    Copy-Item 'examples/app.jsonl' "$package/examples"

    if ($Target -like '*-windows-*') {
        $archive = Join-Path $output "$name.zip"
        Compress-Archive -Path $package -DestinationPath $archive -Force
    } else {
        $archive = Join-Path $output "$name.tar.gz"
        & tar -czf $archive -C $staging $name
        if ($LASTEXITCODE -ne 0) { throw 'Could not create release archive.' }
    }

    $hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $([IO.Path]::GetFileName($archive))" |
        Set-Content -LiteralPath "$archive.sha256" -Encoding ascii
    Write-Output "Created $archive"
    Write-Output "Created $archive.sha256"
} finally {
    Pop-Location
}
