$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
node scripts/test-ten-player-soak.mjs
if ($LASTEXITCODE -ne 0) { throw "Ten-player authoritative soak test failed" }
