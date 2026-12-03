# DUCHE — game systems / V0.4 vertical slice

## Modes
Solo Gridlock: only player weaponry; live traffic violations or NPC horns grant temporary targeting permission. Player horn commits exposure and may incur counterpressure. Flash is a lower-pressure request, not a permission override. Combat, cooldowns, progression and reward remain authoritative. Clear 5 sectors before armor or jam meter expires. Future cooperative runs share traffic rules. Team Arena is a separate deterministic simulation: 5v5, 3 lanes, minion waves, 2 towers per lane per team, protected cores, hero respawn, last-hit gold/XP, contested central objective. Team mode currently runs headless via cargo run -p nemesis-server --bin arena-sim, not as a playable networked MOBA. No friendly fire; opposing combat units may fight normally in that mode.

## Vehicle roles and weapons
Vanguard (balanced cannon), Interceptor (fast autocannon), Juggernaut (armored shotgun), Artillery (long-range railgun), Engineer (salvage arc). Garage selection before solo start; keyboard or pointer. Cannon, autocannon, shotgun, railgun, arc and missile use independent damage, cadence, range and target-count profiles; available through random salvage upgrades. The active Q/E/R retain scatter, rail and ultimate attack with distinct cooldowns. Current primary weapons are hitscan multi-target abstractions; projectile physics, unique vehicle art and role-specific active abilities are future work.

## Route
Downtown, construction, interchange, tunnel, industrial. Seed varies route ordering after first sector; traffic density, speed, violation chance and construction lane slowdown differ. Checkpoint repairs 15 armor. Current renderer is a shared street environment; distinct terrain meshes, branches, intersections, actual tunnel roofs and MOBA junction arena are not yet implemented.
Future arena map: three separated roads connected by crossings, two base garages, lane towers, neutral salvage depots, contested central roundabout, limited vision and tactical pings. Map editor and NavMesh road graph must replace lane-only simulation.

## Growth
Ten equipment modifiers: caliber, overclock, scope, magnet, splitter, turbo, armor, repair, horn amplifier, capacitor. Random three-choice selection; six-slot HUD shows most recent gear, all accumulated stats persist. Weapon replacement choices change primary attack. No fake items. Future true six-slot inventory, rarity, recipes, shop, sell/refund, item passives, resource and ultimate meter, team gold economy. No real-money economy planned.

## Lifecycle and usability
Garage, gameplay, upgrade modal, victory/defeat, restart. Native Bevy HUD, mouse/keyboard and joystick touch input. Future tutorial, settings, pause for local, localization, accessibility, audio and music, saved profiles, matchmaking, reconnect, spectator, replay, anti-cheat, network snapshot interpolation, bots with role tactics. Existing TCP server is solo session only, not a production public server. 
## Validation
Core tests cover immunity for every weapon, cooldowns, armor/traffic, deterministic route and separate arena rules. Build, headless arena demo and actual four-frame Vulkan capture run in GitHub Actions. Image contrast/resolution and shader-error checks are mechanical gates only. Human visual comparison to the approved reference remains mandatory. 
