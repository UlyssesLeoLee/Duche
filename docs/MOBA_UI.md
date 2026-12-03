# DUCHE — MOBA presentation direction
The core game uses a vehicle MOBA HUD; no fabricated team scores or multiplayer units in solo mode.
- Upper left: live traffic radar from simulation snapshots. Future lane graph, allied/enemy units, objectives, fog of war.
- Top center: actual sector, match time, kills, route progress. Future team score and objective ownership.
- Upper right: event feed, active exit objective, gridlock pressure.
- Lower left: movement pad, acceleration/brake and lane changes; all movement is constrained by traffic.
- Lower right: primary attack, independent burst and rail abilities, horn and high beam; cooldown and valid target gating.
- Bottom center: player armor, level, real six-slot build statistics; three-choice modal and win/loss overlay.
- Future mode contract: TeamId, UnitId, role, ability loadout, objective ownership, respawn and scoreboard. These are not yet multiplayer gameplay.
High beam is an independent lower-pressure request; only horn exposes the player in the current rules. No fake item ownership. Native Bevy UI at 1280x720; responsive scale, real mobile multi-touch/drag joystick, original icon art, shop, lobby, team simulation and actual MOBA match rules remain open.
