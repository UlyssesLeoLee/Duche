# Duche Control Plane (Vercel)

This Next.js application is the stateless control plane. It does not run the real-time match simulation.

Responsibilities: development-only session issuer; short-lived JWT session verification; PostgreSQL-backed 5v5 queue with rating window and team assignment; Agones Allocator REST over mTLS; signed game-server join tickets; HMAC result webhook; Elo leaderboard; health endpoint.

## Local

From the repository root run .\\scripts\\dev.ps1 and open localhost on port 3000. Create a local test session, then request a match. Local mode returns the host TCP endpoint of the Rust game server and does not require GKE, Vercel credentials or allocator certificates.

Run the native client in another PowerShell window: cargo run -p nemesis-client -- --ice --online=127.0.0.1:7411

The local Docker Compose game-server service also starts the Agones local SDK sidecar. The same server binary therefore exercises Agones Ready and health heartbeats locally.

## Vercel deployment

Set the Vercel project Root Directory to web, Framework Preset to Next.js, Node.js version to 22. Deployment is pinned to Tokyo hnd1. Provision PostgreSQL (for example a Neon pooled connection string) and apply sql/001_init.sql with npm run db:migrate. Set DATABASE_URL, DUCHE_AUTH_SECRET, DUCHE_JOIN_TICKET_SECRET, DUCHE_RESULT_WEBHOOK_SECRET, AGONES_ALLOCATOR_URL, AGONES_NAMESPACE, AGONES_ALLOCATOR_CLIENT_CERT, AGONES_ALLOCATOR_CLIENT_KEY, AGONES_ALLOCATOR_CA and DUCHE_RESULT_WEBHOOK_URL.

The development session endpoint is disabled in production. Connect session verification to a trusted identity provider before public launch; never enable DUCHE_DEV_AUTH_ENABLED in production.

Agones allocation is namespace-scoped. Keep the Duche Fleet in a dedicated namespace. Never expose allocator mTLS keys, database credentials or signing secrets through NEXT_PUBLIC variables.
