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
Write-Host "Operations console: http://localhost:3000/admin" -ForegroundColor Cyan
Write-Host "Local-only admin token: local-only-admin-token-change-this-32-characters" -ForegroundColor DarkYellow
Write-Host "Game-server metrics: http://localhost:9464/metrics" -ForegroundColor Cyan
Write-Host "Run the complete 10-player matchmaking + signed-ticket smoke test:" -ForegroundColor Yellow
Write-Host "  .\scripts\test-cloud-stack.ps1" -ForegroundColor White
Write-Host "It saves a client command and unused join ticket in .local-secrets/local-match.json." -ForegroundColor Cyan
Write-Host "Stop services with .\scripts\dev-down.ps1"