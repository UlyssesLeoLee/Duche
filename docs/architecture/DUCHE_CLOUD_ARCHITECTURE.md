# Duche cloud architecture

## Runtime boundaries

| Component | Runtime | Responsibility |
|---|---|---|
| Bevy client | Windows/Linux native | Input, prediction, interpolation, rendering and audio |
| Rust match authority | GKE + Agones GameServer | 60 Hz deterministic simulation, collision, damage, weapons, projectile patterns, AI and match result |
| Control plane | Vercel Next.js Functions | Session verification, 5v5 queue, Agones allocation, signed join tickets, result webhook, leaderboard |
| Persistent data | PostgreSQL (Neon or another managed provider) | Players, rating, queue, match assignments and results |
| Source of truth | Duche monorepo | Client, Rust core, game server, Vercel control plane, infra and tests |

Vercel is not the real-time simulation host. The match server receives the join ticket and owns the authoritative match. Vercel allocates a ready Agones GameServer and returns its direct endpoint to the client. The client connects directly to that endpoint; it does not relay every frame through Vercel.

## Match lifecycle

1. Player obtains a short-lived API session from the configured identity provider.
2. Player joins the PostgreSQL queue. The matcher anchors on the oldest ticket and selects nine players with the same mode, region and ranked flag. The Elo window starts at ±250 and expands by 50 every 10 seconds to a maximum of ±600. It then sorts by rating and distributes players using alternating slots.
3. Players are sorted by rating and distributed using alternating slots (0,5,1,6,2,7,3,8,4,9) to reduce team rating imbalance.
4. The control plane creates a match record and asks the Agones Allocator for a GameServer in the dedicated namespace.
5. Once allocated, each player receives a signed join ticket binding player ID, account token, match ID, seat, ranked flag, issuer, audience and expiry.
6. The Rust server verifies the ticket, assigns the fixed seat, marks itself ready through the Agones SDK, and runs the match. When the first simulation tick starts the match, it posts a signed started webhook so the control plane transitions the record from ready to running. Unticketed joins are rejected in cloud mode.
7. The Rust authority settles its local deterministic rating state and posts the signed result payload to Vercel. Vercel verifies the HMAC, checks all ten account hashes and commits match/leaderboard changes transactionally.
8. Agones shuts down the GameServer after the result has been delivered and the drain window has elapsed.

## Source integration

RustGameServer is imported as a public source snapshot under `backend/rust-game-server` from `https://github.com/UlyssesLeoLee/RustGameServer`, ref `agent/nim3/ulys-268`. The exact upstream commit and any agent-guidance overlay are recorded in `backend/rust-game-server/DUCHE_UPSTREAM_SOURCE.txt`. The nested workspace preserves the upstream Rust 2021 toolchain, dependency graph, migrations and service boundaries; the root Duche Cargo workspace explicitly excludes it. Generated worktree/audit state and compiled deployment binaries are omitted, while both upstream license files are retained. The snapshot is not a Git submodule or runtime dependency. The current Agones image still runs Duche's `nemesis-server`; RGS player/match/battle/replay services remain available for deliberate adapter migration and are not represented as live production APIs until identity, persistence, match lifecycle, ticket and result contracts pass end-to-end tests.

## Local/cloud parity

- Local: Docker Compose runs PostgreSQL, Next.js dev server, Rust ice-server and Agones local SDK sidecar. The native Bevy client connects to localhost:7411.
- Cloud: Vercel serves the control plane and GKE/Agones hosts match processes. Only environment variables and allocator endpoints change.
- CI: root Rust tests, web typecheck/build and game-server Docker build run together. Kubernetes manifests and deployment scripts are versioned in this repository.

## Current transport decision

The current client/server transport is hybrid: authenticated, monotonically sequenced player inputs travel over a dynamically allocated Agones UDP port; snapshots and join/control remain on a separately allocated TCP port. UDP input packets are capped at 1200 bytes, bound to the per-seat session token and rejected when replayed or received from a different bound endpoint. The server exposes internal Prometheus metrics for authoritative tick timing and accepted/rejected UDP inputs. UDP snapshots, delta compression, client prediction/reconciliation and authenticated encryption remain required before public ranked scale.
