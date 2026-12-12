$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$prefix = Join-Path $root "backend/rust-game-server"
if (-not (Test-Path (Join-Path $prefix "Cargo.toml"))) { throw "RGS source snapshot has not been imported yet. Run the import-rgs-backend workflow first." }
git diff --quiet -- backend/rust-game-server
if ($LASTEXITCODE -ne 0) { throw "Local edits exist in backend/rust-game-server. Commit or back them up before syncing." }
$temp = Join-Path $env:TEMP "duche-rgs-sync"
if (Test-Path $temp) { Remove-Item -Recurse -Force $temp }
git clone --depth 1 --branch agent/nim3/ulys-268 https://github.com/UlyssesLeoLee/RustGameServer.git $temp
if ($LASTEXITCODE -ne 0) { throw "Private repository clone failed. Run gh auth login or configure Git Credential Manager first." }
Remove-Item -Recurse -Force $prefix
New-Item -ItemType Directory -Force -Path $prefix | Out-Null
Get-ChildItem -Force $temp | Where-Object { $_.Name -notin @(".git", ".autopilot", ".audit-reports", "target", "node_modules") -and $_.Name -notlike ".env*" } | Copy-Item -Destination $prefix -Recurse -Force
$sourceSha = git -C $temp rev-parse HEAD
$sourceInfo = "repository=https://github.com/UlyssesLeoLee/RustGameServer" + [Environment]::NewLine + "ref=agent/nim3/ulys-268" + [Environment]::NewLine + "commit=$sourceSha"
Set-Content -Path (Join-Path $prefix "DUCHE_UPSTREAM_SOURCE.txt") -Value $sourceInfo
Remove-Item -Recurse -Force $temp
git add backend/rust-game-server
git commit -m "chore(backend): sync RustGameServer source snapshot"
