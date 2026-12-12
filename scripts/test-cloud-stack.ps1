$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
node scripts/test-cloud-stack.mjs
if ($LASTEXITCODE -ne 0) { throw "Cloud stack E2E failed" }
