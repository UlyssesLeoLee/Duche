$ErrorActionPreference = "Stop"
if (-not $env:DUCHE_GRAFANA_ADMIN_PASSWORD -or $env:DUCHE_GRAFANA_ADMIN_PASSWORD.Length -lt 20) {
  throw "Set DUCHE_GRAFANA_ADMIN_PASSWORD to a unique value of at least 20 characters."
}
helm repo add prometheus-community https://prometheus-community.github.io/helm-charts
helm repo update
helm upgrade --install duche-observability prometheus-community/kube-prometheus-stack --namespace monitoring --create-namespace --wait --timeout 15m --set grafana.adminPassword="$env:DUCHE_GRAFANA_ADMIN_PASSWORD" --set grafana.service.type=ClusterIP --set prometheus.prometheusSpec.retention=15d --set prometheus.prometheusSpec.resources.requests.cpu=250m --set prometheus.prometheusSpec.resources.requests.memory=512Mi
if ($LASTEXITCODE -ne 0) { throw "Prometheus/Grafana installation failed" }
kubectl apply -f infra/gke/monitoring/duche-podmonitor.yaml
if ($LASTEXITCODE -ne 0) { throw "Duche PodMonitor installation failed" }
Write-Host "Monitoring installed. Use: kubectl port-forward -n monitoring svc/duche-observability-grafana 3000:80" -ForegroundColor Green
