$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$prefix = "backend/rust-game-server"
if (-not (Test-Path (Join-Path $root $prefix))) { throw "RGS subtree has not been imported yet. Run the import-rgs-backend workflow first." }
git subtree pull --prefix=$prefix https://github.com/UlyssesLeoLee/RustGameServer.git agent/nim3/ulys-268 --squash
