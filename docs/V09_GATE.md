# V0.9 development gate
- Regression fixture isolates the traffic director; relief only accelerates cars with positive cruise. The old static immunity assertion remains.
- Whole traffic formations are admitted atomically or deferred, rather than partially spawned. Next formation and countdown shown in HUD.
- Recovery uses unique intervention IDs, excludes the destroyed root, limits attribution window and awards GRIDLOCK BREAKER only for three recovered descendants of a single intervention. Still an approximation rather than a parallel counterfactual simulation.
- Exclusive evolved branches: Siege +25% hit damage; Tempo doubles passive energy regeneration and accelerates skill readiness on kills; Recovery adds energy/score on release and small repair on breaker. No branch bypasses live attack permission.
- Added mouse/touch-accessible auto-fire and difficulty toggles; keyboard retained. Result panel repositioned. Visual and input quality still require real captures and device tests.
- New commit must pass actual CI, 1000 simulation runs, screenshot and runtime checks. No 80/100 claim before evidence.
