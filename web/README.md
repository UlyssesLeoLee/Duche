# Duche Control Plane (Vercel)

This Next.js application is the stateless control plane. It does not run the real-time match simulation.

Responsibilities: session verification, PostgreSQL-backed 5v5 queue, Elo-aware team assignment, Agones Allocator REST over mTLS, signed join tickets, match-start/result webhooks, leaderboard and health endpoints. Production authentication must be connected to the RustGameServer player identity/OIDC flow; the development session issuer is disabled in production.

## Local

Prerequisites: Docker Desktop with Compose, Node.js 22+ (Node 26 also works for the helper scripts), Rust stable and PowerShell 7.

From the repository root run:

```powershell
.\scripts\dev.ps1
.\scripts\test-cloud-stack.ps1
```

The local stack starts PostgreSQL, this Next.js app, the Rust authority and an Agones local SDK sidecar. The test script creates ten development identities, exercises the actual PostgreSQL 5v5 queue and local Agones adapter, obtains short-lived signed join tickets, and verifies one ticket against the Rust TCP server. It writes an unused player's ticket and exact Bevy launch command to .local-secrets/local-match.json. Run that command in another PowerShell window to enter the match.

Local mode uses a development-only fake Agones allocator, but it does not bypass matchmaking or ticket validation. It does not require GKE, Vercel credentials or allocator certificates.

## Vercel deployment

Set the Vercel project Root Directory to web, Framework Preset to Next.js, Node.js version to 22 and region to Tokyo hnd1. Provision PostgreSQL (for example a Neon pooled connection string) and apply sql/001_init.sql with npm run db:migrate.

Vercel environment variables:
- DATABASE_URL
- DUCHE_AUTH_SECRET
- DUCHE_JOIN_TICKET_SECRET
- DUCHE_RESULT_WEBHOOK_SECRET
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
