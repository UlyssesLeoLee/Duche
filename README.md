# DUCHE / NEMESIS
Bevy 0.20.1 • Rust workspace • 3D vehicular roguelite.
Run cargo run -p nemesis-client. A/D lane, Space fire, H horn, 1–3 upgrade, R restart.
Server: cargo run -p nemesis-server; then cargo run -p nemesis-client -- --server=127.0.0.1:7410.
Only the player has a gun. NPC vulnerability is limited to live violations or a live horn; player horn is committed for 24 ticks, cooldown 90 ticks; nearby vehicles create one abstract counter-pressure damage pulse during exposure. No NPC weapons. Horn improves desired speed only while active and only if a safe gap exists. All combat and salvage validation happens in the shared simulation.
CI runs unit tests, compiles workspace, launches actual Bevy executable under Xvfb/Vulkan and captures four screenshots. Screenshots are not concept art.
Current visuals: procedural 3D geometry, inverted hull outline, emissive effects, bloom, skyline. A full custom WESL toon shader, richer asset production, audio and physical collisions remain outstanding. Prototype numbers are not final.

## Distance-driven vehicle MOBA

The Ice Breakout mode is built around weapon-range control rather than button-mashing basic attacks. The six-slot ordered arsenal auto-fires when a target is inside the selected weapon's minimum/maximum range and firing arc. Players steer, aim, manage three active skills, and arrange equipment synergies.

Implemented weapon families include Scattergun (0.8–9 m), Auto Cannon (5–24 m), Repeater (4–26 m), Flak (8–25 m), Rocket (12–34 m), Rail Lance (14–38 m), Mortar (18–44 m), Magnet / Harpoon pulls, proximity mines, EMP disruption with temporary repair suppression, guided drones, Repair and Rescue beams. Non-beam attacks are authoritative server-side projectiles with travel time; guided weapons have bounded turning, smoke breaks locks, Mortar warns a fixed impact point, and Mine has an arming and expiry window. The minimap displays the selected weapon's range band and the target HUD reports distance / in-range state.

The complete competitor study, combat loop, weapon catalogue, counterplay matrix, build archetypes, balance constraints and acceptance tests are documented in [docs/DISTANCE_MOBA_DESIGN.md](docs/DISTANCE_MOBA_DESIGN.md).

Ordered equipment supports emergent chains: Primer amplification, Relay range/cadence, Magnet/Harpoon/EMP setup into a marked follow-up weapon, Repair→Rescue extraction and Rescue→Repair sustain. Local and external AI observations expose active synergy and combo-mark state; the rack HUD reports active links, highlights both ends of each live chain, and explains setup cards; expired combo marks are cleared deterministically.

**Balance note:** these are first-pass tuning values, not a final ranked balance claim. Full map occlusion, destructible cover, dedicated weapon meshes/VFX, ranked telemetry and human playtests remain open acceptance work.


## Cloud deployment (GKE + Agones + Vercel)

The integrated development baseline is maintained on the `dev` branch; the cloud infrastructure work is preserved in its commit history. The Rust authority runs one match per Agones GameServer on GKE; Vercel hosts the stateless control plane, matchmaking, signed join tickets and leaderboard APIs. Start the complete local stack with `scripts/dev.ps1`; details are in [docs/architecture/DUCHE_CLOUD_ARCHITECTURE.md](docs/architecture/DUCHE_CLOUD_ARCHITECTURE.md), [docs/architecture/LOCAL_DEVELOPMENT.md](docs/architecture/LOCAL_DEVELOPMENT.md), [infra/gke/README.md](infra/gke/README.md) and [web/README.md](web/README.md).

RustGameServer is public. Run Actions → Import RustGameServer backend snapshot on this branch; the default source is `agent/nim3/ulys-268`, and no PAT or `RUSTGAMESERVER_TOKEN` is required. The snapshot is kept as a separate Cargo workspace at `backend/rust-game-server`; its services are imported for adapter migration, while the current production match authority remains Duche's `nemesis-server`. See [backend/README.md](backend/README.md) and [infra/gke/README.md](infra/gke/README.md).
