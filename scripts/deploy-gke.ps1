$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$Project = $env:PROJECT_ID
$Region = if ($env:REGION) { $env:REGION } else { "asia-northeast1" }
$Cluster = if ($env:CLUSTER_NAME) { $env:CLUSTER_NAME } else { "duche-agones" }
$Repository = if ($env:ARTIFACT_REPOSITORY) { $env:ARTIFACT_REPOSITORY } else { "duche" }
$PlayerCidrs = $env:DUCHE_PLAYER_CIDRS
if (-not $Project) { throw "Set PROJECT_ID first" }
if (-not $PlayerCidrs) {
  throw "Set DUCHE_PLAYER_CIDRS explicitly (comma-separated CIDRs). Use 0.0.0.0/0 only when the game server must accept players from the public internet."
}
foreach ($cidr in $PlayerCidrs.Split(",")) {
  if ($cidr.Trim() -notmatch '^(0\.0\.0\.0/0|[0-9]{1,3}(\.[0-9]{1,3}){3}/([0-9]|[12][0-9]|3[0-2]))$') {
    throw "Invalid IPv4 CIDR in DUCHE_PLAYER_CIDRS: $cidr"
  }
}
foreach ($name in @("DUCHE_JOIN_TICKET_SECRET", "DUCHE_RESULT_WEBHOOK_SECRET", "DUCHE_RESULT_WEBHOOK_URL", "DUCHE_MATCH_STARTED_WEBHOOK_URL")) {
  if (-not [Environment]::GetEnvironmentVariable($name)) { throw "Set $name first" }
}
if ($env:DUCHE_JOIN_TICKET_SECRET.Length -lt 32 -or $env:DUCHE_RESULT_WEBHOOK_SECRET.Length -lt 32) {
  throw "Join-ticket and result-webhook secrets must each be at least 32 characters."
}
if ($env:DUCHE_JOIN_TICKET_SECRET -eq $env:DUCHE_RESULT_WEBHOOK_SECRET) {
  throw "Join-ticket and result-webhook secrets must be different."
}

gcloud config set project $Project | Out-Null
gcloud services enable container.googleapis.com artifactregistry.googleapis.com compute.googleapis.com
gcloud artifacts repositories describe $Repository --location $Region *> $null
if ($LASTEXITCODE -ne 0) {
  gcloud artifacts repositories create $Repository --repository-format=docker --location $Region --description "Duche Agones game-server images"
  if ($LASTEXITCODE -ne 0) { throw "Artifact Registry repository creation failed" }
}
gcloud container clusters describe $Cluster --region $Region *> $null
if ($LASTEXITCODE -ne 0) {
  gcloud container clusters create $Cluster --region $Region --release-channel regular --machine-type e2-standard-4 --num-nodes 1 --enable-ip-alias --enable-autoscaling --total-min-nodes 1 --total-max-nodes 6 --tags duche-game-server --workload-pool="$Project.svc.id.goog" --enable-shielded-nodes --enable-autorepair --enable-autoupgrade
  if ($LASTEXITCODE -ne 0) { throw "GKE cluster creation failed" }
}

$firewall = "allow-duche-agones-game-ports"
gcloud compute firewall-rules describe $firewall *> $null
if ($LASTEXITCODE -ne 0) {
  gcloud compute firewall-rules create $firewall --network default --allow tcp:7000-8000,udp:7000-8000 --target-tags duche-game-server --source-ranges $PlayerCidrs
} else {
  gcloud compute firewall-rules update $firewall --allow tcp:7000-8000,udp:7000-8000 --target-tags duche-game-server --source-ranges $PlayerCidrs
}
if ($LASTEXITCODE -ne 0) { throw "Game-server firewall configuration failed" }

gcloud container clusters get-credentials $Cluster --region $Region
helm repo add agones https://agones.dev/chart/stable
helm repo update
helm upgrade --install agones agones/agones --namespace agones-system --create-namespace --version 1.62.0 --wait
kubectl wait --for=jsonpath='{.status.loadBalancer.ingress[0].ip}' service/agones-allocator -n agones-system --timeout=600s
$AllocatorIp = kubectl get service agones-allocator -n agones-system -o jsonpath='{.status.loadBalancer.ingress[0].ip}'
helm upgrade --install agones agones/agones --namespace agones-system --version 1.62.0 --set agones.allocator.service.loadBalancerIP=$AllocatorIp --wait
kubectl rollout status deployment/agones-allocator -n agones-system --timeout=300s
kubectl apply -f infra/gke/agones/namespace.yaml
kubectl create secret generic duche-game-secrets -n duche-prod --from-literal=join-ticket-secret=$env:DUCHE_JOIN_TICKET_SECRET --from-literal=result-webhook-secret=$env:DUCHE_RESULT_WEBHOOK_SECRET --from-literal=result-webhook-url=$env:DUCHE_RESULT_WEBHOOK_URL --from-literal=match-started-webhook-url=$env:DUCHE_MATCH_STARTED_WEBHOOK_URL --dry-run=client -o yaml | kubectl apply -f -
if ($LASTEXITCODE -ne 0) { throw "Game-server secret update failed" }

$GitSha = (git rev-parse --short HEAD).Trim()
if (-not $GitSha) { throw "Cannot determine source revision; deploy from a Git checkout." }
$Image = "$Region-docker.pkg.dev/$Project/$Repository/duche-game-server:$GitSha"
gcloud auth configure-docker "$Region-docker.pkg.dev" --quiet
docker buildx build --platform linux/amd64 -f deploy/game-server.Dockerfile -t $Image --push .
if ($LASTEXITCODE -ne 0) { throw "Game-server image build/push failed" }
$manifest = (Get-Content -Raw infra/gke/agones/fleet.yaml).Replace("__DUCHE_IMAGE__", $Image)
$manifest | kubectl apply -f -
kubectl apply -f infra/gke/agones/fleetautoscaler.yaml
kubectl rollout status deployment/agones-allocator -n agones-system --timeout=300s
Write-Host "Deployed Duche Agones Fleet using immutable image $Image" -ForegroundColor Green
Write-Host "Check GameServers: kubectl get gameservers -n duche-prod" -ForegroundColor Yellow
Write-Host "Allocator endpoint: kubectl get svc agones-allocator -n agones-system" -ForegroundColor Yellow
