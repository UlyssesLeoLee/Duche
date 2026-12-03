# DUCHE / NEMESIS
Bevy 0.20.1 • Rust workspace • 3D vehicular roguelite.
Run cargo run -p nemesis-client. A/D lane, Space fire, H horn, 1–3 upgrade, R restart.
Server: cargo run -p nemesis-server; then cargo run -p nemesis-client -- --server=127.0.0.1:7410.
Only the player has a gun. NPC vulnerability is limited to live violations or a live horn; player horn is committed for 24 ticks, cooldown 90 ticks; nearby vehicles create one abstract counter-pressure damage pulse during exposure. No NPC weapons. Horn improves desired speed only while active and only if a safe gap exists. All combat and salvage validation happens in the shared simulation.
CI runs unit tests, compiles workspace, launches actual Bevy executable under Xvfb/Vulkan and captures four screenshots. Screenshots are not concept art.
Current visuals: procedural 3D geometry, inverted hull outline, emissive effects, bloom, skyline. A full custom WESL toon shader, richer asset production, audio and physical collisions remain outstanding. Prototype numbers are not final.
