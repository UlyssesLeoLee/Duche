# Integrated RustGameServer backend

RustGameServer is a private repository. The Duche branch includes a one-click snapshot import workflow, but GitHub Actions cannot read the private source with Duche's default GITHUB_TOKEN.

To import the complete source tree:
1. Create a fine-grained GitHub PAT with read-only Contents access to UlyssesLeoLee/RustGameServer.
2. Add it in Duche repository Settings -> Secrets and variables -> Actions as RUSTGAMESERVER_TOKEN.
3. Run Actions -> Import RustGameServer backend snapshot -> Run workflow. Default source branch: agent/nim3/ulys-268.
4. Verify backend/rust-game-server/DUCHE_UPSTREAM_SOURCE.txt records the exact source commit.

The import is a source snapshot inside this repository, not a Git submodule or runtime dependency. It preserves the original nested Cargo workspace at backend/rust-game-server/Cargo.toml. Keeping it nested avoids silently changing the original dependency graph, edition settings, protobuf generation, migrations and service build scripts.

The current Duche cloud control plane provides the 5v5 queue, Agones allocation, join-ticket and result-webhook boundary. The RGS player/match/battle/replay services are preserved in-tree for adapter migration; do not claim that every legacy gRPC service has already been wired to Vercel until its persistence, authentication and E2E contracts have been migrated and tested.
