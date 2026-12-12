param([switch]$SkipSoak)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Host "[1/5] Starting local web, PostgreSQL, Rust authority and Agones SDK..." -ForegroundColor Cyan
.\scripts\dev.ps1

Write-Host "[2/5] Testing deterministic Rust gameplay core..." -ForegroundColor Cyan
cargo test -p nemesis-core
if ($LASTEXITCODE -ne 0) { throw "Rust core tests failed" }

Write-Host "[3/5] Testing PostgreSQL matchmaking, signed tickets and local allocator..." -ForegroundColor Cyan
.\scripts\test-cloud-stack.ps1

if (-not $SkipSoak) {
  Write-Host "[4/5] Running ten-player UDP input and authoritative snapshot soak..." -ForegroundColor Cyan
  .\scripts\test-ten-player-soak.ps1
} else {
  Write-Host "[4/5] Ten-player soak skipped by request." -ForegroundColor Yellow
}

Write-Host "[5/5] Building the native Bevy Windows client..." -ForegroundColor Cyan
cargo build --release -p nemesis-client --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw "Windows client build failed" }

Write-Host "Local Duche verification completed. Front end: http://localhost:3000 | Admin: http://localhost:3000/admin | Metrics: http://localhost:9464/metrics" -ForegroundColor Green
