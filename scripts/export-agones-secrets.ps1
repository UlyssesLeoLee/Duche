$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$dir = Join-Path $root ".local-secrets/agones"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
function Decode-SecretValue($secretName, $namespace, $key) {
  $json = kubectl get secret $secretName -n $namespace -o json | ConvertFrom-Json
  if (-not $json.data.$key) { throw "Missing $key in secret $secretName/$namespace" }
  return [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($json.data.$key))
}
$cert = Decode-SecretValue "allocator-client.default" "default" "tls.crt"
$key = Decode-SecretValue "allocator-client.default" "default" "tls.key"
$ca = Decode-SecretValue "allocator-tls-ca" "agones-system" "tls-ca.crt"
[IO.File]::WriteAllText((Join-Path $dir "allocator-client.crt"), $cert)
[IO.File]::WriteAllText((Join-Path $dir "allocator-client.key"), $key)
[IO.File]::WriteAllText((Join-Path $dir "allocator-ca.crt"), $ca)
$ip = kubectl get service agones-allocator -n agones-system -o jsonpath='{.status.loadBalancer.ingress[0].ip}'
Write-Host "AGONES_ALLOCATOR_URL=https://$ip" -ForegroundColor Green
Write-Host "Vercel mTLS files created under .local-secrets/agones. Copy their contents into AGONES_ALLOCATOR_CLIENT_CERT, AGONES_ALLOCATOR_CLIENT_KEY and AGONES_ALLOCATOR_CA." -ForegroundColor Yellow