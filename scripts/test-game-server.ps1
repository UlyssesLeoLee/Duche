$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
Write-Host "The game-server smoke test includes signed-ticket verification and is run by test-cloud-stack.ps1." -ForegroundColor Cyan
& (Join-Path $PSScriptRoot "test-cloud-stack.ps1")
