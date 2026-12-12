# Duche Control Plane (Vercel)

This Next.js application is the stateless control plane. It does not run the real-time match simulation.

Responsibilities: session verification, PostgreSQL-backed 5v5 queue, Elo-aware team assignment, Agones Allocator REST over mTLS, signed join tickets, match-start/result webhooks, leaderboard, protected operations overview and health endpoints. Production authentication must be connected to the RustGameServer player identity/OIDC flow; the development session issuer is disabled in production.

## Local front-end and back-end

Prerequisites: Docker Desktop with Compose, Node.js 22+ (Node 26 also works for helper scripts), Rust stable and PowerShell 7.

From the repository root:

    .\scripts\dev.ps1
    .\scripts\test-cloud-stack.ps1
    .\scripts\test-ten-player-soak.ps1

The local stack starts PostgreSQL, this Next.js app, the Rust authoritative server, and the Agones local SDK sidecar. The smoke test creates ten development identities, exercises the real PostgreSQL 5v5 queue and local Agones adapter, obtains short-lived signed join tickets, and verifies a ticket against Rust. It writes the unused player's ticket and exact Bevy launch command to .local-secrets/local-match.json.

The ten-player soak test opens ten authenticated game sessions, sends sequenced session-token-authenticated UDP inputs, polls authoritative TCP snapshots, and records server tick rate and RTT percentiles in e2e-report/ten-player-soak.json. It is the local UDP-input integration test; snapshots/control are still TCP.

Open:
- Player/control plane: http://localhost:3000
- Operations console: http://localhost:3000/admin
- Local Prometheus metrics: http://localhost:9464/metrics
- Game-server health: http://localhost:9464/healthz

The local-only operations token is DUCHE_ADMIN_TOKEN from docker-compose.local.yml. Never reuse it in Vercel.

For a single local verification command, run:

    .\scripts\verify-local.ps1

Local mode uses a development-only fake Agones allocator, but does not bypass matchmaking or ticket validation. It does not require GKE, Vercel credentials or allocator certificates.

## Database migrations

Run npm run db:migrate from this directory. The migration runner applies every numbered, idempotent SQL file in sql/ in lexical order; do not apply only 001_init.sql after schema changes.

## Vercel deployment

Set the Vercel project Root Directory to web, Framework Preset to Next.js, Node.js version to 22 and region to Tokyo hnd1. Provision PostgreSQL (for example a Neon pooled connection string), then configure all server-side environment variables and deploy with scripts/deploy-vercel.ps1 from the repository root.

Required Vercel environment variables:
- DATABASE_URL
- DUCHE_AUTH_SECRET (32+ random characters)
- DUCHE_JOIN_TICKET_SECRET (32+ random characters)
- DUCHE_RESULT_WEBHOOK_SECRET (32+ random characters; different from the join-ticket secret)
- DUCHE_ADMIN_TOKEN (32+ random characters)
- DUCHE_DEFAULT_REGION=asia-northeast1
- AGONES_ALLOCATOR_URL
- AGONES_NAMESPACE=duche-prod
- AGONES_ALLOCATOR_CLIENT_CERT
- AGONES_ALLOCATOR_CLIENT_KEY
- AGONES_ALLOCATOR_CA

GKE game-server environment variables:
- DUCHE_JOIN_TICKET_SECRET
- DUCHE_RESULT_WEBHOOK_SECRET
- DUCHE_RESULT_WEBHOOK_URL (https://your-vercel-domain/api/matches/result)
- DUCHE_MATCH_STARTED_WEBHOOK_URL (https://your-vercel-domain/api/matches/started)

The development session endpoint is disabled in production. Connect session verification to a trusted identity provider before public launch; never enable DUCHE_DEV_AUTH_ENABLED in production. Never expose allocator mTLS keys, database credentials or signing secrets through NEXT_PUBLIC variables.

## GKE and Agones

The Agones Fleet allocates a dynamic TCP port named default for snapshots/control and a dynamic UDP port named udp for sequenced player inputs. The client command returned by matchmaking includes both endpoints. The server remains authoritative at 60 Hz. The current hybrid transport is an integration milestone, not an encrypted full-UDP production protocol; public ranked launch remains gated on transport encryption, reconnect soak, packet-loss testing and human playtesting.
