# DUCHE Distance-Driven MOBA — Combat & Weapon Systems (v1.0)

## 1. Product thesis

Duche is a 5v5 vehicle MOBA in which **range control is the primary strategic resource**. The player steers, aims, chooses a small number of active abilities, and arranges an ordered six-slot equipment deck. Weapons attack automatically once a valid target enters their range and firing arc. The player wins through movement, timing, team composition, target selection and build order—not by repeatedly pressing a basic-attack button.

The ice-bowl mode keeps its defining objective: all five members of a team must cross the escape boundary at the same time. Knockouts are temporary interruptions, not the victory condition. Combat is valuable because it changes position, momentum, energy, rescue access and the ability to escape—not because it increments a kill score.

## 2. Competitor study and design decisions

| Reference | Observed design lesson | Duche adaptation |
|---|---|---|
| Dota 2 | Attack point / backswing, attack range, projectile speed and travel time create timing windows. | Server-side projectiles; a launched attack can miss a moving target. |
| League of Legends | Range is a geometric hitbox rule; edge range differs from centre range. | Use one centre-to-centre planar distance contract for weapon acquisition and projectile collision radii for impact. Display effective metres consistently. |
| Heroes of the Storm | Siege attacks target a location, travel slowly, telegraph an impact area and can be dodged. | Mortar and Flak create visible impact zones; the victim can leave the zone before detonation. |
| Battlerite | Directional aiming, WASD movement, readable skill-shots and projectile dodging reward execution. | Independent aim direction, bounded projectile turning and clear wind-up. |
| Crossout | Effective range is not one number: optimal range, maximum range, speed, projectile life and damage falloff all matter. | Every weapon has minimum, optimal and maximum range plus speed, cooldown, falloff, turn rate and area radius. |
| Brawl Stars | Objectives and map control can define a match independently of eliminations. | Rim access, rescue lanes, resource crystals and temporary denial zones matter more than kill count. |
| Warcraft III Battleships | Auto-attacking equipment builds make slot order and weapon combinations strategically meaningful. | Six-slot autonomous arsenal; slot adjacency changes weapon range, cooldown, damage and follow-up control. |
| Omega Strikers | Knockback ring-outs, temporary knockouts, neutral power orbs and terrain-specific arena hazards make boundary control a team objective. | Preserve the all-five escape condition; add contested crystals, rim rescue lanes and terrain hazards as strategic resources. |
| World of Tanks | Shell flight, ballistic arcs, aim dispersion, range-dependent penetration and armor impact angle make shot placement matter. | Keep projectile travel and range falloff authoritative; future armor-angle/cover systems must be explicit rather than hidden damage modifiers. |
| MechWarrior Online | Weapons distinguish minimum, optimal and maximum range, projectile velocity, beam duration, recycle time and heat; weapon groups support loadout planning. | Make each weapon's distance envelope visible; balance sustained fire against burst, travel time and cooldown, with heat as a possible later resource layer. |

References:
- Dota attack and projectile mechanics: https://liquipedia.net/dota2/Mechanics and https://liquipedia.net/dota2/Attack_point
- League range geometry: https://wiki.leagueoflegends.com/en-us/Attack_range
- Heroes of the Storm siege attacks: https://heroesofthestorm.wiki.gg/wiki/Siege_Attack
- Battlerite gameplay: https://store.steampowered.com/app/504370/Battlerite/
- Crossout effective range and weapon balancing: https://store.steampowered.com/news/posts/?appgroupname=Crossout&appids=386180&feed=steam_community_announcements and https://mobile.crossout.net/en/news/view/Update-1-37-0
- Brawl Stars game modes: https://support.supercell.com/brawl-stars/en/articles/game-modes-14.html
- Warcraft III Battleship reference: https://warcraft.wiki.gg/wiki/Battleship_(Warcraft_III)
- Omega Strikers arena / ring-out / power orb reference: https://omegastrikers.wiki.gg/wiki/Arenas and https://omegastrikers.wiki.gg/wiki/Playbook
- World of Tanks shell trajectory and armor angle reference: https://wargaming.net/support/en/products/wot/article/10220/
- MechWarrior Online weapon range, velocity and duration reference: https://mwo.fandom.com/wiki/Weapons

These are inspiration sources, not claims that Duche reproduces those games' code or exact tuning.

## 3. Arena scale and distance contract

The playable bowl radius is approximately 34 m, the escape threshold is just outside the bowl, and the whole playable diameter is approximately 68 m. Weapon distances use the planar centre-to-centre distance between vehicle origins. The vehicle collision radius is handled separately at impact. Weapon range is not measured from a muzzle point or by silently adding target radius.

| Band | Distance | Tactical purpose |
|---|---:|---|
| Contact | 0–5 m | Ram, body-block, emergency displacement |
| Close | 5–10 m | Scatter burst, close control, short-range punish |
| Mid | 10–20 m | Cannon, repeater, EMP and team support |
| Mid-long | 18–30 m | Rockets, drones, harpoons and approach denial |
| Long | 25–40 m | Rail, mortar, long-range suppression |
| Extreme | 35–46 m | Predictive area denial; low reliability and long commitment |

A weapon must not dominate every band. Minimum range is a real weakness for artillery; maximum range is a hard limit; optimal range is where the weapon has its intended efficiency.

## 4. Weapon catalogue

Values are initial tuning targets, in metres and 60 Hz simulation ticks. They are not claimed to be final competitive balance.

| Weapon | Min–max | Optimal | Cooldown | Damage / effect | Flight and counterplay |
|---|---:|---:|---:|---|---|
| Auto Cannon | 5–24 | 15 | 2.50 s | 3.0 kinetic | 34 m/s ballistic shell; reliable mid-range baseline |
| Scattergun | 0.8–9 | 5 | 1.60 s | 4.4 total across 5 pellets | Wide fan; each pellet can miss; loses value at range |
| Repeater | 4–26 | 14 | 0.60 s | 1.05 per shot | 48 m/s fast projectile; sustained pressure, low per-shot burst |
| Flak Burst | 8–25 | 17 | 3.50 s | 4.5 in 3.2 m blast | Slow shell; splash punishes predictable lanes, not a guaranteed direct hit |
| Seeker Rocket | 12–34 | 22 | 4.00 s | 6.0 in 2.8 m blast | 12 m/s guided projectile; limited turning, smoke breaks lock, lateral drift evades |
| Rail Lance | 14–38 | 29 | 4.50 s | 7.5 precision damage | 0.40 s visible wind-up, 76 m/s shot, one pierce; fixed firing lane can be dodged |
| Mortar | 18–44 | 30 | 5.00 s | 8.0 in 4.4 m blast | Slow travel to a predicted ground point; impact ring telegraphs the landing zone |
| Magnet | 7–22 | 14 | 3.50 s | Pull impulse | Pulls enemy toward the shooter; the next slot's kinetic/explosive weapon prioritizes the marked target and gains a combo bonus |
| Harpoon | 6–22 | 15 | 4.00 s | 1.5 + pull impulse | Pulls target toward the firing vehicle; high-value near the rim, risky if the shooter is badly positioned |
| Mine Layer | 0–14 | 8 | 4.00 s | 6.0 in 3.8 m blast | Stationary mine arms after 0.75 s, expires after 10 s; visible and avoidable |
| EMP Pulse | 5–20 | 13 | 4.00 s | 1.0 + disruption | 3.5 m blast drains up to 18 energy, reduces drift charge, weakens drive and suppresses incoming Repair beams for 1.5 s; no hard stun |
| Hunter Drone | 10–30 | 21 | 5.00 s | 4.0 in 1.4 m blast | Slow guided hunter with bounded turning and finite life; can be outrun or broken by smoke |
| Rescue Beam | 0–18 | 10 | 5.00 s | Ally pull / rescue attribution | Instant readable support beam; only eligible distressed allies |
| Repair Beam | 0–18 | 10 | 3.00 s | 8 base HP, rank-scaled, plus 3 energy | Instant ally-only support; cannot damage enemies; blocked on EMP-jammed allies |

### Design constraints

- Every damaging weapon has a minimum range, maximum range and cooldown.
- Every non-instant damaging shot travels through the authoritative simulation. A shot is not damage merely because a target was valid at launch.
- Rocket and drone turning is capped per tick. Smoke removes their lock; they continue on their last heading.
- Mortar aims at a predicted location, not a permanently attached target. Its warning ring gives the defender a response window.
- Mine is stationary, visible, proximity-triggered and time-limited.
- EMP creates a short control/energy disadvantage and a 1.5 s repair-beam suppression window, not a stun-lock; Rescue extraction remains available.
- Support weapons only select teammates. Damage weapons never deal friendly fire.
- Projectile count is capped to bound server work and network state size.

## 5. Weapon counterplay matrix

| Threat | Strong against | Weak against | Defensive response |
|---|---|---|---|
| Scattergun | Slow, close, grouped vehicles | Fast vehicles and long range | Maintain spacing; drift across its firing arc |
| Repeater | Predictable sustained movement | Shield timing and hard cover / long range | Break line, vary lateral speed, close aggressively |
| Flak | Narrow corridors and predictable routes | Rapid direction changes | Leave the impact zone; force the shooter to lead incorrectly |
| Rocket | Straight-line escape and low mobility | Smoke, sharp drift, close-range pressure | Break lock and change heading |
| Rail | Long exposed approach lanes | Unpredictable lateral movement and cover | Watch wind-up; leave the firing line |
| Mortar | Static objectives and clustered teams | High mobility | Read ground ring and move before impact |
| Harpoon / Magnet | Edge-positioned targets | Shield, range break, counter-pull | Keep lateral movement; punish the shooter after commitment |
| Mine | Chokepoints and repeated routes | Recon and alternate paths | Identify the mine and route around it |
| EMP | Energy-dependent boost/drift builds | Low-energy-independent builds | Bait the pulse, then commit after its cooldown |
| Drone | Distracted targets and long chase lanes | Smoke, obstacles, focus fire and speed | Break lock and change route |

The current bowl is largely open. True line-of-sight blocking, destructible cover and occlusion are future map-system work; the current projectile model must not pretend those systems already exist.

## 6. Team roles and range identity

| Role | Intended range | Job | Draft bias |
|---|---|---|---|
| Ares | 5–25 m | Front-line interceptor and burst entry | Scatter, Repeater, Flak, Rocket, Rail, Mortar |
| Phantom | 4–38 m | Drift skirmisher, flank and precision punish | Repeater, Rail, Rocket, Drone, Scatter, Harpoon, Magnet |
| Titan | 0–25 m | Heavy zone control and peel | Scatter, Flak, Mortar, Mine, Rocket, Repeater |
| Nemesis | 6–34 m | Disruption, picks and edge denial | Rocket, Magnet, Harpoon, Mine, EMP, Drone, Rail |
| Hephaestus | 0–30 m | Repair, rescue and team sustain | Repair, Rescue, Drone, Flak, Harpoon, Mortar |

These are role biases for the initial draft pool, not exclusive weapon locks. Equipment can still be acquired and combined where the six-slot rack allows it.

## 7. Ordered equipment and emergent builds

Six slots are a sequence, not an unordered inventory. Current adjacency rules:
- Primer before a weapon: +45% weapon damage at rank 1.
- Relay before a weapon: extends that weapon maximum range; Relay after a weapon reduces that weapon cooldown.
- Magnet, Harpoon or EMP before a kinetic / explosive weapon: the setup hit marks the target for the next slot; the follow-up prioritizes that target and gains +10% damage and +25% impulse.
- Repair → Rescue: extends rescue range by 20% and increases outward rescue impulse by 25%.
- Rescue → Repair: increases the following repair beam healing by 25%; repair rank scales healing.
- AI observations expose active_synergies and combo_mark; local and server tactical prompts reason about ordered chains rather than sorting by isolated DPS.


- Equal-rank duplicate cards fuse into one higher-rank card; a fused card inherits the longer remaining cooldown.
- Rank increases improve the selected card's weapon output; equipment order remains editable with a cooldown.

Example builds:
1. **Needle Train:** Primer → Rail → Relay → Repeater. High precision opening, long-range cadence, but vulnerable during Rail wind-up.
2. **Breach:** Relay → Rocket → Scatter → Plating. Mid-range guided pressure into close-range punish.
3. **Rim Shepherd:** Magnet → Cannon → Harpoon → Flak → Mine. Mark-and-fire, then pull into a second marked follow-up before denying the escape lane.
4. **Storm Grid:** Relay → Mortar → Flak → EMP. Area control with high warning windows and poor close-range response.
5. **Field Hospital:** Primer → Repair → Rescue → Relay → Plating. Amplified healing, stronger extraction and faster rescue cadence; weak solo pressure.
6. **Hunter Pack:** Primer → Drone → Repeater → Smoke support. Tracking pressure, countered by smoke and fast route changes.
7. **Hook & Scatter:** Primer → Harpoon → Scatter → Relay → Plating. Pull a target into close-range burst range, then cycle the burst faster; countered by spacing and shield timing.
8. **Blackout:** Primer → EMP → Rocket → Relay → Plating. Drain energy and jam first, then send a marked guided follow-up; smoke breaks the Rocket lock.

Emergent-combo guardrails:
- A setup card can prime only the immediately following offensive slot; a successful follow-up consumes the mark, and the mark has a finite expiry.
- Follow-up bonuses are bounded (+10% damage / +25% impulse); they do not recursively re-trigger themselves.
- Setup actions retain counterplay: weapon range and firing arc, cooldown windows, smoke against guided locks, shields, movement and displacement.
- Repair and Rescue remain ally-only; support synergies improve extraction or sustain but cannot become offensive damage routes.
- AI build editing must preserve the ordered chain only when it supports the current team role and objective; the optimizer is tested against separated and reversed arrangements.

These are example build identities, not guaranteed optimal combinations. The balance harness must measure each build's win rate, objective contribution, weapon hit rate, time spent in range, energy efficiency and counterplay success.

## 8. Combat loop and match phases

1. **Scout:** claim crystals, identify enemy weapon ranges, avoid giving long-range weapons stationary targets.
2. **Establish range:** front line controls the approach, flankers create side angles, support keeps rescue lanes open.
3. **Commit:** use boost/drift to enter the chosen weapon band; automatic weapons fire when target, range and arc are valid.
4. **Displace:** harpoon, magnet, explosive impulse and ramming change the opponent's position and momentum.
5. **Convert:** exploit a disrupted or out-of-position vehicle; do not tunnel-vision on a kill.
6. **Escape / rescue:** switch from pressure to boundary control; support can push allies out and interceptors can push enemies inward.

The objective remains all five allies outside simultaneously. Combat assists are credited for actual position changes, not raw collision spam.

## 9. UI / readability requirements

- The aim control remains independent of steering.
- The equipment rack stays collapsible and ordered.
- Expanded cards show optimal range plus minimum / maximum range, cooldown and current rank; the target HUD reports current distance and too-close / in-range / out-of-range state.
- The minimap shows the player's selected weapon range band.
- Target HUD reports distance and whether the target is too close, in range or out of range.
- Rail wind-up, mortar landing zones, mine arming state and guided-lock state need distinct visual cues.
- Damage, pull, repair and EMP use separate team-safe color languages.
- Never use a range circle as proof of line-of-sight; it is only a distance indicator.

## 10. Technical contract

- core/src/ice_deck.rs owns weapon specifications, deterministic projectiles, hit resolution, support targeting and ordered synergies.
- core/src/ice.rs owns the 60 Hz authoritative world, vehicle state, status timers and role-based draft pools.
- server/ serializes the same World and validates player / AI commands; clients never decide hit results.
- client/src/ice_client.rs renders projectile, impact and warning state but never writes combat outcomes.
- New world fields use serde defaults to preserve old replay compatibility.
- Projectile count is capped at 128. All movement, turn rates and cooldowns are fixed-tick and deterministic.
- External AI receives weapon ranges, active projectiles, warning zones, team roles and objective state; AI output is a steering / aim / deck-choice suggestion, not authority over damage.

## 11.1 Telemetry snapshot and tuning policy

The original four-build baseline ran 288 matches: six pairings × 24 seeds × two side assignments. The expanded six-build audit now runs 720 matches: fifteen pairings × 24 seeds × two side assignments. It also reports shots, successful combo links, support actions, pushes, knock-ins, assists and perfect drifts per archetype so balance is not judged by win rate alone. No draws occurred. The first snapshot produced these win-equivalent rates: Kinetic 42.4%, Range 54.9%, Magnetic 46.5%, Rescue 56.2%. Pair results ranged from Kinetic vs Range 18–30 to Kinetic vs Rescue 19–29. This is a useful signal, not statistical proof: it is a small, fixed-policy sample with four handcrafted loadouts and no human players.

The 50-seed autonomous 5v5 run completed with 50 matches, actual objective resolution, rescues, pushes and upgrades. The initial sample showed a noticeable team-color skew, so future balance gates should add mirrored starting-side runs and report confidence intervals before making a balance claim. The 1v1 diagnostic is a tactical stress test, not a ranked outcome benchmark; its screenshot at 40 seconds showed both vehicles still inside the arena and the AI target slightly inside the selected Rail minimum range.

The follow-up AI change makes preferred engagement distance an offensive-output-weighted average (Kinetic / Explosive DPS weighted; Pull and EMP lower; Repair / Rescue excluded), rather than averaging every equipped module. Weapon target scoring now prefers targets near that weapon's own optimal range, while retaining enemy-outside and low-health priorities. This prevents support modules from dragging a damage build's desired engagement distance inward and avoids treating maximum range as the only desirable range.

## 11. Acceptance and adversarial tests

Required automated tests:
- Range lower / upper boundaries, hitbox collision radius and no friendly fire.
- Projectile travel time; a target can leave the original firing lane.
- Rocket / drone turn-rate cap and smoke lock break.
- Rail wind-up and pierce count.
- Mortar fixed impact point, visible warning duration and successful dodge.
- Mine arming delay, trigger radius and expiry.
- EMP energy / drift / drive disruption, repair suppression and recovery without hard stun.
- Repair / Rescue target only eligible allies.
- Primer / Relay / Magnet / Harpoon / EMP / Repair / Rescue slot-order interactions and AI-readable synergy state.
- Projectile cap and finite state under maximum fire.
- Deterministic match replay with fixed seed.
- 5v5 policy tournament, role swaps and mirrored team-side runs.
- Human playtest: perceived fairness, readability, counterplay, build variety and comeback opportunities.

A build passing is not proof of balance or fun. A weapon should not be promoted to ranked until telemetry shows it has a meaningful use case, at least one clear counter, and no dominant build-order exploit.

## 12. Known implementation boundaries

Implemented code includes weapon profiles, server-side projectile travel, impact / splash / shooter-directed pull / EMP with temporary repair suppression / repair effects, role-specific draft choices (including Magnet for Phantom/Nemesis), marked-target combo priority, Harpoon/EMP setup chains, Repair/Rescue support chains, AI-readable synergy telemetry, active-chain HUD highlighting, expired-mark cleanup, and projectile state in the authoritative world. The client now renders distinct silhouettes for rail shots, rockets, harpoons/magnets, mines/EMP rings, and ballistic shells, alongside Mortar/Mine telegraphs. Full terrain occlusion, bespoke vehicle-mounted weapon models, ranked telemetry and large-scale human balance tuning remain separate acceptance tasks. This document distinguishes implemented mechanics from target design so future iterations do not mistake a specification for a completed feature.

## 13. Requirements and verification traceability

### 13.1 Requirement baseline

| ID | Requirement | Acceptance statement |
|---|---|---|
| REQ-OBJ-001 | Five-player escape objective | A team wins only when all five team members are outside the escape boundary simultaneously; 1v1 uses first escape. |
| REQ-COMBAT-001 | Distance-first combat | Every weapon exposes minimum, optimal and maximum range; distance and firing arc gate autonomous acquisition. |
| REQ-AUTO-001 | Automatic weapon operation | Valid weapons fire from cooldown and target state without requiring repeated basic-attack input. |
| REQ-PROJ-001 | Authoritative projectiles | Travel, collision, range expiry, guidance and impact resolve in the shared deterministic simulation. |
| REQ-COUNTER-001 | Readable counterplay | Rocket lock, Rail wind-up, Mortar impact and Mine arming provide observable response windows. |
| REQ-DECK-001 | Ordered equipment deck | Six slots preserve order; Primer, Relay, Magnet, Relay-after and duplicate fusion alter actual combat outcomes. |
| REQ-ROLE-001 | Range-distinct roles | Each role has a distinct draft pool and a tactical preferred range. |
| REQ-AI-001 | Tactical AI integration | Local and external agents receive range, projectile and warning state and can make range-aware steering / aim / deck decisions. |
| REQ-UI-001 | Combat readability | Target HUD shows distance and range state; minimap shows selected weapon envelope; projectile and area-warning visuals are distinguishable. |
| REQ-NET-001 | Server authority | Clients submit intent only; the server owns simulation state and rejects invalid seat / sequence / provider actions. |

### 13.2 Test-layer mapping

| Layer | Scope | Verification entry | Evidence / exit gate |
|---|---|---|---|
| UT — Unit Test | Range boundaries, direct projectile travel, splash, pull, EMP, Mine, Rail, Mortar, Repair, Magnet combo, ordered deck and deterministic state | cargo test -p nemesis-core | All deterministic core tests pass; no NaN / invalid range state. |
| IT — Integration Test | TCP sessions, room isolation, reconnect, server authority, independent Mock, MCP seat ownership, external Agent fault recovery | cargo test -p nemesis-server --bin ice-server --test ice_network; Mock authority and gameplay E2E | Ten real clients share authority correctly; provider faults recover; client cannot author damage or seat identity. |
| ST — System Test | 5v5 full match objective, role interactions, rescue / push / knock-in, equipment build variety and balance | ice-audit; ice-build-audit; verify_ice_balance.py; verify_ice_build_balance.py | 50 seeded matches settle; no short / unresolved / one-sided run; six starting builds (including Harpoon→Scatter, EMP→Rocket and Repair→Rescue) are evaluated in 720 paired side-swapped matches with pairwise and aggregate dominance thresholds enforced; balance tuning remains an acceptance gate. |
| Visual / UX Test | Actual Bevy gameplay rendering, HUD, expanded deck, range rings, projectile telegraphs, 1v1 and match replay | Bevy 0.20 CI render and screenshot verification | Screenshots are non-black, complete and state-consistent at the required resolutions. |
| AI / Balance Test | Multi-policy 5v5 simulation, role / difficulty / immunity checks, external provider faults, 1v1 minimax | ice-audit, ice-duel-audit, multi-policy audit workflow | No single policy/build dominates beyond configured thresholds; all roles exhibit objective-aware behavior. |

### 13.3 Release gates

A passing compile is necessary but insufficient. The distance-combat milestone is considered ready for wider playtesting only when:
1. UT and IT are green on the same commit.
2. The 50-match seeded audit passes the objective, duration, rescue, push, item and weapon-interaction gates.
3. The 288 paired, side-swapped starting-build comparisons pass the pairwise and aggregate win-equivalent thresholds.
4. The Bevy client renders the actual gameplay state, warning zones and equipment UI without missing assets or black / incomplete captures.
5. The remaining limitations in section 12 are tracked explicitly and are not represented as implemented features.
