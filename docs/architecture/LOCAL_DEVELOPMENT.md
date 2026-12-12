# Local development

## Prerequisites

- Windows 11 + PowerShell 7 (or Windows PowerShell 5.1)
- Docker Desktop with Docker Compose
- Rust stable toolchain and the Windows MSVC target
- Node.js 22+ (Node 26 is also supported by the helper scripts)
- Git

## Start the complete local front-end and back-end

From the Duche repository root:

    .\scripts\dev.ps1

This builds and starts:
- PostgreSQL with the versioned SQL migrations
- Next.js control plane (the same application deployed to Vercel)
- Rust authoritative Ice Breakout server
- Agones local SDK sidecar, exercising Ready and health lifecycle

Open:
- Control plane: http://localhost:3000
- Operations console: http://localhost:3000/admin
- Rust TCP game endpoint: 127.0.0.1:7411
- PostgreSQL: 127.0.0.1:5432

The local-only admin token is defined in docker-compose.local.yml as DUCHE_ADMIN_TOKEN. Never reuse it outside local development.

## Create a ten-player match and launch the Bevy client

A real 5v5 match requires ten player identities. The smoke test creates ten local development sessions, exercises PostgreSQL matchmaking and the fake local Agones allocator, obtains signed join tickets and verifies one ticket against the Rust server:

    .\scripts\test-cloud-stack.ps1

The script saves all ten local session records, tickets, match endpoint and a client launch command in .local-secrets/local-match.json. This file contains credentials: do not commit it or share it.

Open a second PowerShell window and run the exact next_client_command recorded in that file. It includes the assigned ticket. The Rust server verifies the ticket and owns the match simulation.

## Run the ten-player load test

    .\scripts\test-ten-player-soak.ps1

This creates a separate 10-human match, keeps ten authenticated TCP sessions active, drives input/snapshot exchanges for eight seconds, and records:
- Unique seat assignment
- Authoritative simulation tick rate
- Client snapshot RTT p50/p95/p99/max
- Number of measured snapshots

The report is written to e2e-report/ten-player-soak.json. This is a hybrid UDP-input/TCP-snapshot integration test. It does not yet implement UDP snapshots, delta compression or encrypted transport.

## Run the Windows client directly

For a local offline game:

    cargo run -p nemesis-client -- --ice

For an online game, use the generated command from .local-secrets/local-match.json. Do not omit the signed join ticket when the server is running in cloud-account mode.

## Stop local services

    .\scripts\dev-down.ps1

This stops containers but preserves the PostgreSQL volume. To remove the local database volume too:

    docker compose -f docker-compose.local.yml down -v

## Run the web application without Docker

Start PostgreSQL separately, copy web/.env.example to web/.env.local, set DATABASE_URL and development-only secrets, then from web/ run:

    npm install
    npm run db:migrate
    npm run dev

Do not enable DUCHE_DEV_AUTH_ENABLED in production. Production identity must come from a trusted identity provider.

## Local/cloud parity

Local mode uses a development-only fake Agones allocator, but retains the same ten-player queue, signed join-ticket issuance and Rust ticket verification. Production replaces only the allocator endpoint and secrets with the mTLS Agones Allocator. The authoritative Rust simulation remains the same executable.


## Local server metrics

The local game-server container exposes Prometheus metrics at http://localhost:9464/metrics and a health endpoint at http://localhost:9464/healthz. The endpoint reports 60 Hz tick behavior, active rooms, connected players and accepted/rejected UDP inputs.
