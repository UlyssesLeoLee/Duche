$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
Write-Host "Starting Duche local control plane, PostgreSQL, Agones SDK sidecar and Rust game server..." -ForegroundColor Cyan
docker compose -f docker-compose.local.yml up --build -d
if ($LASTEXITCODE -ne 0) { throw "Docker Compose failed" }
Write-Host "Waiting for the Vercel-compatible local web app..." -ForegroundColor DarkCyan
$ready = $false
for ($i = 0; $i -lt 40; $i++) {
  try { $health = Invoke-RestMethod -Uri "http://localhost:3000/api/health" -TimeoutSec 3; if ($health.status -eq "ok") { $ready = $true; break } } catch { Start-Sleep -Seconds 2 }
}
if (-not $ready) { docker compose -f docker-compose.local.yml logs --tail 80; throw "Local control plane did not become healthy" }
docker compose -f docker-compose.local.yml exec -T web npm run db:migrate
if ($LASTEXITCODE -ne 0) { throw "Database migrations failed" }
Write-Host "Duche local stack is ready: http://localhost:3000" -ForegroundColor Green
Write-Host "Run the Bevy client in another PowerShell window:" -ForegroundColor Yellow
Write-Host "  cargo run -p nemesis-client -- --ice --online=127.0.0.1:7411" -ForegroundColor White
Write-Host "Stop services with .\\scripts\\dev-down.ps1"