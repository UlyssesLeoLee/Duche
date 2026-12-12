# RustGameServer backend snapshot

Duche imports the public [RustGameServer](https://github.com/UlyssesLeoLee/RustGameServer) repository as a source snapshot under this directory.

## Upstream provenance

- Repository: https://github.com/UlyssesLeoLee/RustGameServer
- Imported ref: `agent/nim3/ulys-268`
- Exact upstream commit: recorded in [DUCHE_UPSTREAM_SOURCE.txt](DUCHE_UPSTREAM_SOURCE.txt)
- Import mechanism: GitHub Actions workflow **Import RustGameServer backend snapshot**
- Authentication: public read access; no PAT or `RUSTGAMESERVER_TOKEN` is required.

The import keeps the upstream Cargo workspace nested and excludes generated build output, local worktrees, temporary audit/autopilot state, local logs, compiled Windows executables and Git submodule worktree placeholders. Source code, service manifests, migrations, tests, deployment templates and canonical project documentation remain in the snapshot. The nested `AGENTS.md` uses the compact current agent-entry guidance from the upstream cleanup branch rather than the oversized historical file.

## Workspace boundary

The root Duche `Cargo.toml` intentionally excludes `backend/rust-game-server`. The imported project has its own Rust 2021 workspace, Rust toolchain pin, resolver, dependency graph, protobuf generation, SQL migrations and service boundaries. Do not add it to the root workspace or rewrite its manifests as part of the import.

Useful commands from the Duche repository root:

```powershell
cargo metadata --manifest-path backend/rust-game-server/Cargo.toml --no-deps --format-version 1
cargo check --manifest-path backend/rust-game-server/Cargo.toml --workspace --all-targets
cargo test --manifest-path backend/rust-game-server/Cargo.toml -p battle-service
cargo test --manifest-path backend/rust-game-server/Cargo.toml -p match-service
```

The full workspace check/test may require the upstream pinned Rust toolchain, protobuf compiler, database/test infrastructure and additional native dependencies. Run the focused metadata check first; report any skipped environment-dependent tests accurately.

## Runtime integration status

The current Duche production match authority remains the Duche Rust `nemesis-server` binary deployed as an Agones GameServer. The Vercel control plane remains responsible for player sessions, PostgreSQL 5v5 matchmaking, Agones allocation, signed join tickets and result webhooks.

Importing RustGameServer does **not** automatically switch the production game loop to its legacy gRPC services. The player, match, battle, replay and shared-platform crates are available in-tree for deliberate adapter migration. Before routing production traffic to any imported service, implement and test the identity mapping, persistence ownership, match lifecycle, ticket validation, result idempotency, observability and failure/reconnect contracts end to end.

## License and attribution

The snapshot retains the upstream `LICENSE` and `COMMERCIAL-LICENSE.md`. Keep both files with the imported source and review their terms before distributing or operating the imported components. Do not replace them with Duche's root license or describe the imported code as Apache-2.0-only.

## Updating the snapshot

The import workflow is intentionally one-shot and refuses to overwrite an existing snapshot. For an upstream refresh, compare the new upstream commit with the recorded commit, stage the refreshed tree separately, review the diff (especially migrations, deployment manifests and licenses), then land it as a dedicated Duche commit. Never silently replace a previously reviewed snapshot.
