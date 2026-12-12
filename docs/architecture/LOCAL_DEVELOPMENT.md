# Local development

## Prerequisites

- Windows 11 + PowerShell 7 (or Windows PowerShell 5.1)
- Docker Desktop with Docker Compose
- Rust stable toolchain and the Windows MSVC target
- Node.js 22+ and npm for non-container web development

## One-command local stack

From the repository root run:

    .\\scripts\\dev.ps1

This starts PostgreSQL, the Vercel-compatible Next.js dev server, the Rust game server and an Agones local SDK sidecar. Open http://localhost:3000, create a local test session, then request a local match. The dashboard returns the client launch command.

In another PowerShell window:

    cargo run -p nemesis-client -- --ice --online=127.0.0.1:7411

Run backend smoke tests:

    .\\scripts\\test-cloud-stack.ps1
    .\\scripts\\test-game-server.ps1

Stop services without deleting the database volume:

    .\\scripts\\dev-down.ps1

## Run web without Docker

Start PostgreSQL separately, copy web/.env.example to web/.env.local, apply web/sql/001_init.sql, then run npm install and npm run dev from web/.

## Local versus cloud settings

Local mode enables a development-only fake Agones allocator, but retains the real PostgreSQL 10-player queue, short-lived signed join tickets and Rust ticket verification. The Agones SDK local sidecar is enabled so Ready and health lifecycle are exercised. Production replaces the fake allocator with the mTLS Agones Allocator; both local and cloud game servers require signed join tickets. Never reuse local development secrets in cloud environments.
