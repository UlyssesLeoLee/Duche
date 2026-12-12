$ErrorActionPreference = "Stop"
$base = if ($env:DUCHE_WEB_URL) { $env:DUCHE_WEB_URL.TrimEnd('/') } else { "http://localhost:3000" }
$health = Invoke-RestMethod -Uri "$base/api/health" -TimeoutSec 10
if ($health.status -ne "ok") { throw "Control plane health failed" }
$session = Invoke-RestMethod -Method Post -Uri "$base/api/dev/session" -TimeoutSec 10
if (-not $session.access_token) { throw "Dev session endpoint did not return an access token" }
$headers = @{ Authorization = "Bearer $($session.access_token)" }
$match = Invoke-RestMethod -Method Post -Uri "$base/api/matches/queue" -Headers $headers -ContentType "application/json" -Body '{"mode":"ice_breakout_5v5","ranked":false}' -TimeoutSec 20
if ($match.status -ne "ready" -and $match.status -ne "queued") { throw "Match queue failed: $($match | ConvertTo-Json -Depth 8)" }
Write-Host "Control plane: healthy" -ForegroundColor Green
Write-Host "Match request: $($match.status)" -ForegroundColor Green
if ($match.command) { Write-Host "Client command: $($match.command)" -ForegroundColor Yellow }
Write-Host "Game server must also log ICE_AUTHORITY_LISTEN and AGONES_READY. Inspect with docker compose -f docker-compose.local.yml logs game-server agones-sdk."