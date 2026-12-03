# DUCHE / INK MOBA visual acceptance
Target: approved vertically aligned top-down mobile MOBA concept (2026-12-03). The screenshot is a visual reference, not a runtime texture.
- Real 3D fixed orthographic camera, zero lateral roll/yaw; road aligned vertically. Camera follows player laterally without turning.
- Three active skills Q/E/R, basic attack, separate horn/flash; joystick drag with pointer/touch; keyboard retained. All damaging actions use authoritative live-target checks. Ultimate: 4x damage, at most 6 eligible targets, 20-second cooldown (initial tuning decision).
- Runtime assets: original procedural icon PNGs; faceted vehicle meshes, cylinder wheels, layered armored player, streets, trees, barriers, traffic cones, road wear. WESL extended material quantizes lit colors and adds halftone shadows.
- HUD: live minimap, time, stage, KO, health, build statistics, target states and real cooldowns. No invented team scores in solo mode.
- Acceptance requires compilation, rule tests, rendered screenshots, visual review (camera and spacing, visual quality, model detail, HUD readability, VFX) and separate touch testing; passing build alone is not visual equivalence.
- Remaining gates: compare runtime against concept; more original gear artwork, high-poly vehicle diversity, cinematic comic hit typography, responsive sizing, physical counterattack, audio, mobile multiplayer device tests. No claim of concept parity until verified.
