# Integrated RustGameServer backend

The full RustGameServer source is imported into this directory as a Git subtree snapshot from UlyssesLeoLee/RustGameServer, branch agent/nim3/ulys-268. It is part of this repository; it is not a Git submodule and Duche has no runtime dependency on the upstream repository.

The imported code retains its original Cargo workspace at backend/rust-game-server/Cargo.toml. Keeping it as a nested workspace is intentional: it preserves RustGameServer's original workspace dependency graph, service build scripts, protobuf generation, migrations and edition settings while the Duche root workspace remains focused on the Bevy client and real-time match authority.

After the subtree import workflow completes, inspect backend/rust-game-server/README.md and its .env.example files for service-specific dependencies. Use scripts/sync-rgs-backend.ps1 to bring in upstream fixes. Do not delete or flatten the original service crates during the first integration pass.

The current Duche cloud control plane provides the 5v5 queue, Agones allocation, join-ticket and result-webhook boundary. The RGS player/match/battle/replay services are preserved in-tree for adapter migration; do not claim that every legacy gRPC service has already been wired to Vercel until its persistence, authentication and E2E contracts have been migrated and tested.
