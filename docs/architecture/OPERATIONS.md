# Duche operations and deployment runbook

## Local admin console

Start the local stack with .\scripts\dev.ps1, then open http://localhost:3000/admin.
The local-only access token is configured in docker-compose.local.yml as DUCHE_ADMIN_TOKEN.
Never reuse that token in Vercel. The admin API returns aggregate operational information and recent match metadata; it does not return account tokens or player PII.

## Vercel environment

Configure these server-side variables in the Vercel project (Root Directory: web):
- DATABASE_URL
- DUCHE_AUTH_SECRET (32+ random characters)
- DUCHE_JOIN_TICKET_SECRET (32+ random characters)
- DUCHE_RESULT_WEBHOOK_SECRET (32+ random characters; different from join-ticket secret)
- DUCHE_ADMIN_TOKEN (32+ random characters)
- DUCHE_DEFAULT_REGION=asia-northeast1
- AGONES_ALLOCATOR_URL
- AGONES_NAMESPACE=duche-prod
- AGONES_ALLOCATOR_CLIENT_CERT
- AGONES_ALLOCATOR_CLIENT_KEY
- AGONES_ALLOCATOR_CA

Do not use NEXT_PUBLIC_ prefixes for secrets. Disable the development identity endpoint in production; it is already guarded by NODE_ENV.

## GKE network and deployment

Set PROJECT_ID, REGION=asia-northeast1, DUCHE_PLAYER_CIDRS, DUCHE_JOIN_TICKET_SECRET, DUCHE_RESULT_WEBHOOK_SECRET, DUCHE_RESULT_WEBHOOK_URL, and DUCHE_MATCH_STARTED_WEBHOOK_URL in PowerShell before running scripts/deploy-gke.ps1.

DUCHE_PLAYER_CIDRS is mandatory. Use the narrowest IPv4 CIDR ranges that can reach the game service. If the game is intended to accept arbitrary public players, explicitly set 0.0.0.0/0 and provision network-level DDoS protection and abuse controls; do not let the deployment script silently open the firewall. The deploy script enables GKE Workload Identity on newly created clusters and tags images with the Git commit SHA instead of mutating latest.

## Current networking boundary

The production game transport is still newline-delimited JSON over TCP. This is an integration baseline and is not represented as a completed UDP competitive transport. The 10-player soak test records authoritative tick rate and client snapshot RTT percentiles. Before ranked scale, migrate to a versioned UDP input/snapshot channel with authenticated session binding, monotonic sequence numbers, replay protection, snapshot deltas, client prediction and server reconciliation. Keep TCP for matchmaking/control and provide a compatibility fallback until the UDP path passes the same tests.

## Operational acceptance

- Verify local scripts/dev.ps1, scripts/test-cloud-stack.ps1 and scripts/test-ten-player-soak.ps1.
- Require Rust tests, Next.js typecheck/build, Docker image build, local Agones lifecycle, 10-player soak and Windows client build in CI.
- For cloud rollout, verify Agones Allocator mTLS, join-ticket verification, signed result idempotency, Fleet buffer and node autoscaling.
- Measure p50/p95/p99 RTT, jitter, packet loss, server tick rate, allocation latency, reconnect rate, CPU throttling and memory before enabling ranked matchmaking.
- Do not enable ranked mode until human playtests and balance review pass.


## Game-server observability

Each Agones GameServer exposes an internal-only Prometheus endpoint on port 9464:
- /metrics: authoritative tick count/duration/overruns, active rooms, connected players, accepted UDP inputs and rejected UDP inputs.
- /healthz: process health.
The metrics port is a container port, not an Agones player allocation port or public load-balancer port.

After GKE is deployed, install the optional Prometheus/Grafana stack:

    $env:DUCHE_GRAFANA_ADMIN_PASSWORD = "<unique-password-at-least-20-characters>"
    .\scripts\deploy-monitoring.ps1

Then open Grafana locally with:

    kubectl port-forward -n monitoring svc/duche-observability-grafana 3000:80

The current UDP channel authenticates each input with the per-session token and monotonic sequence. This is not encryption: public ranked launch remains blocked until the join/control channel and UDP input transport have authenticated encryption and key rotation.
