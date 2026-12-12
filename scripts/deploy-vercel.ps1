$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$web = Join-Path $root "web"
if (-not (Get-Command vercel -ErrorAction SilentlyContinue)) {
  throw "Vercel CLI is required. Install it with: npm install -g vercel"
}
Push-Location $web
try {
  if (-not (Test-Path ".vercel/project.json")) {
    Write-Host "Link this web directory to your Vercel project..." -ForegroundColor Cyan
    vercel link
    if ($LASTEXITCODE -ne 0) { throw "Vercel project linking failed" }
  }
  $envList = vercel env ls production 2>&1 | Out-String
  if ($LASTEXITCODE -ne 0) { throw "Unable to inspect Vercel production environment variables. Run vercel login and vercel link first." }
  $required = @(
    "DATABASE_URL", "DUCHE_AUTH_SECRET", "DUCHE_JOIN_TICKET_SECRET",
    "DUCHE_RESULT_WEBHOOK_SECRET", "DUCHE_ADMIN_TOKEN", "DUCHE_DEFAULT_REGION",
    "AGONES_ALLOCATOR_URL", "AGONES_NAMESPACE", "AGONES_ALLOCATOR_CLIENT_CERT",
    "AGONES_ALLOCATOR_CLIENT_KEY", "AGONES_ALLOCATOR_CA"
  )
  $missing = @($required | Where-Object { -not $envList.Contains($_) })
  if ($missing.Count -gt 0) {
    throw ("Missing Vercel production environment variables: " + ($missing -join ", ") + ". Add them in Vercel Project Settings -> Environment Variables.")
  }
  Write-Host "Environment variable names verified. Deploying the Next.js control plane..." -ForegroundColor Cyan
  vercel deploy --prod --yes
  if ($LASTEXITCODE -ne 0) { throw "Vercel production deployment failed" }
} finally {
  Pop-Location
}
