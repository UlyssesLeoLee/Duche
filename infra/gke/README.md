# GKE + Agones deployment

Duche uses one Agones GameServer allocation per 5v5 match. The game-server binary is the existing Rust authority; the Vercel control plane only matches players, allocates a ready GameServer, signs join tickets and persists results. The game loop never runs in Vercel Functions.

## Topology

- GKE Standard in Tokyo (asia-northeast1) initially; expand to additional regions after RTT/jitter measurements.
- Agones 1.62.0 manages Fleet, readiness, health, allocation and autoscaling.
- The Fleet exposes a dynamically allocated TCP control/snapshot port mapped to container port 7411 and a separate UDP input port mapped to container port 7412. Inputs carry a session token and monotonic sequence; snapshots and join/control remain TCP. This hybrid is an integration stage, not a full UDP snapshot/delta protocol.
- Each pod is restricted to one match (DUCHE_SINGLE_MATCH=1). The Agones SDK marks it Ready only after the Rust listener is bound, sends health heartbeats, and shuts it down after a finished match or long idle timeout.
- Vercel runs the web/control-plane API in Tokyo (hnd1). PostgreSQL stores player identity hashes, matchmaking queue, match assignments and leaderboard state.

## Bootstrap

1. Install gcloud, Docker Buildx, kubectl and Helm. Authenticate with a GCP project that can create GKE, Artifact Registry, firewall rules and LoadBalancer services.
2. Set PROJECT_ID, REGION=asia-northeast1, CLUSTER_NAME=duche-agones, DUCHE_JOIN_TICKET_SECRET, DUCHE_RESULT_WEBHOOK_SECRET, DUCHE_RESULT_WEBHOOK_URL and DUCHE_MATCH_STARTED_WEBHOOK_URL in PowerShell.
3. Run scripts/deploy-gke.ps1. It creates a GKE Standard cluster if absent, opens the Agones dynamic TCP port range, installs Agones 1.62.0, builds/pushes the Rust game-server image, creates the Kubernetes secrets and applies the Fleet and FleetAutoscaler.
4. Wait for allocator service external IP and ready GameServers: kubectl get gameservers -n duche-prod; kubectl get svc agones-allocator -n agones-system.
5. Run scripts/export-agones-secrets.ps1. Copy the generated client certificate, private key and allocator CA into the Vercel environment variables. The client certificate is mTLS-authorized; do not commit the generated files.
6. In Vercel, set the project Root Directory to web, Node.js 22, region hnd1, and configure DATABASE_URL plus the auth, join-ticket, webhook and Agones allocator variables described in web/README.md. Apply web/sql/001_init.sql using npm run db:migrate.

## Networking and security

- The Agones Allocator REST service is exposed through its LoadBalancer and requires mutual TLS. The game-server UDP input path is authenticated with the per-join session token and rejects replayed/out-of-order sequence numbers; the current public transport is not end-to-end encrypted, so do not enable ranked production until TLS/secure transport is added. Vercel must use AGONES_ALLOCATOR_CLIENT_CERT, AGONES_ALLOCATOR_CLIENT_KEY and AGONES_ALLOCATOR_CA. Never disable mTLS.
- Allow TCP and UDP 7000-8000 to the GKE nodes for dynamically allocated game-server ports. Restrict source ranges to supported player regions/CDN egress ranges when the client distribution model permits it; otherwise apply rate limits and DDoS protection at the network edge.
- The allocator request uses namespace duche-prod. Keep only Duche match Fleets in this namespace; separate game modes/regions into dedicated namespaces or allocator policies.
- Join tickets are HS256, short-lived and bind player, match, seat and ranked mode. The same DUCHE_JOIN_TICKET_SECRET must be installed in Vercel and the Fleet.
- Game-server results are HMAC-SHA256 signed with DUCHE_RESULT_WEBHOOK_SECRET. Use a different secret from the join-ticket key.
- GKE Workload Identity should be used for image pulls and other GCP access; do not place service-account JSON keys in the game-server container.

## Local parity

Run scripts/dev.ps1. Docker Compose starts PostgreSQL, the Next.js control plane, the Rust authority and the Agones local SDK sidecar. This validates the same Ready/health lifecycle without provisioning a cloud cluster. The native Bevy client runs on Windows and connects to localhost:7411.

## Capacity and rollout

The initial FleetAutoscaler buffer is 2 ready servers, min 2 and max 30. These are conservative bootstrap values, not a capacity guarantee. Tune CPU/memory, Fleet buffer, node autoscaling and max replicas using 10-player soak tests and concurrent-match load tests. Measure p50/p95/p99 RTT, jitter, packet loss, tick duration, CPU throttling, memory, allocation latency and reconnect success before enabling ranked matchmaking.
