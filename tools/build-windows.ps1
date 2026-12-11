param(
    [string]$Target = "x86_64-pc-windows-msvc",
    [switch]$SkipRun
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

$env:RUST_BACKTRACE = "1"

Write-Host "Repository: $RepoRoot"
Write-Host "Target: $Target"
cargo --version

$buildArgs = @("build", "--locked", "-p", "codux", "-p", "codux-wrapper-helper", "--release", "--target", $Target)
if ($Target -eq "x86_64-pc-windows-msvc") {
    $buildArgs += @("--features", "codux/ghostty-vt")
}
cargo @buildArgs
if ($LASTEXITCODE -ne 0) {
    throw "Windows cargo build failed with exit code $LASTEXITCODE"
}

$releaseDir = Join-Path $RepoRoot "target\$Target\release"

if ($Target -eq "x86_64-pc-windows-msvc") {
    # The ghostty-vt build links against the pinned DLL at run time, and the
    # packaging step verifies the copy next to the executable against the
    # pinned SHA-256. Stage it here so every caller of this script packages
    # the same verified DLL.
    $pinnedDll = Join-Path $RepoRoot "apps\desktop\resources\ghostty\x64\ghostty-vt.dll"
    if (Test-Path $pinnedDll) {
        Copy-Item -Path $pinnedDll -Destination (Join-Path $releaseDir "ghostty-vt.dll") -Force
    }
}

if (-not $SkipRun) {
    $exe = Join-Path $releaseDir "codux.exe"
    if (-not (Test-Path $exe)) {
        throw "Built executable was not found: $exe"
    }
    & $exe --version

    $helper = Join-Path $releaseDir "codux-wrapper-helper.exe"
    if (-not (Test-Path $helper)) {
        throw "Built wrapper helper was not found: $helper"
    }
    $profiles = Join-Path $env:TEMP "codux-empty-ssh-profiles.json"
    [System.IO.File]::WriteAllText($profiles, "null", [System.Text.UTF8Encoding]::new($false))
    $env:CODUX_SSH_PROFILES_FILE = $profiles
    & $helper --codux-wrapper-helper ssh-list-profiles
    if ($LASTEXITCODE -ne 0) {
        throw "wrapper helper smoke failed with exit code $LASTEXITCODE"
    }
}
