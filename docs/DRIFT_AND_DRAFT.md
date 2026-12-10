# Drift Mastery and Team Drafting

## Design intent

Ice Breakout should reward more than pointing outward and holding boost. The central driving skill is to read momentum on the bowl, hold a controlled slide, then straighten the chassis and release a slingshot at the correct moment. Team movement should also matter: a driver can follow a teammate's line to build energy and prepare a stronger release, then fan out for crystals, rescue or interception.

This is a skill-expression layer, not a replacement win condition. The only 5v5 victory condition remains all five teammates simultaneously beyond the safety rim. No damage bonus, kill requirement, teleport or direct steering override is introduced.

## Controlled drift

A vehicle builds drift charge while all of the following are true:

- It is not stunned or outside the bowl.
- Its surface speed is at least 5 m/s.
- Its forward velocity magnitude is at least 2 m/s. Reverse momentum can qualify only when meaningful lateral slip is present; straight reversing does not charge drift.
- Lateral slip is at least 0.28 of total surface speed.

Charge is bounded to 0–1. It rises with slip intensity and decays when the driver straightens, loses speed, is stunned or escapes. This makes repeated steering oscillation at low speed ineffective.

Phantom accumulates charge 15% faster; Titan accumulates it 10% slower. Other roles use the baseline rate. The difference reinforces their mobility/mass identities without changing collision damage.

## Perfect slingshot

Boost consumes the current drift charge:

| Charge at release | Effect |
|---|---|
| 0–81% | Ordinary boost plus proportional impulse bonus |
| 82–100% | Perfect slingshot: maximum +1.6 m/s impulse, 45 ticks less boost cooldown, +4 energy refund and 36 ticks of gold burst feedback |

The release still uses the normal boost energy cost and legal heading. The player must point the chassis in a useful direction; extra impulse is not a steering correction. A perfect release is strongest when the player exits a drift with the heading aligned outward or toward a tactical collision.

The brief perfect-release window raises the speed cap by 1 m/s so the reward is not immediately erased by the ordinary speed clamp. The effect expires automatically.

## Team drafting

A follower drafts only when a living teammate is 3.2–8 m ahead in a forward cone, both headings and velocity directions agree, and their forward speeds are close. Enemies, stationary vehicles, stunned drivers and vehicles already outside the bowl cannot create a draft.

A valid follower receives:

- +0.75 energy per second while the formation is maintained.
- 1.20× drift-charge gain.
- A live DRAFT status indicator.

Drafting does not increase damage, collision impulse or shield strength. It is a preparation and resource-efficiency tool, not a direct combat buff. Drivers must choose whether to remain in formation or break away to contest a crystal, rescue a teammate or intercept an opponent.

## Counterplay and fairness

- A collision or hostile tow can disrupt formation and spoil a drift release.
- The follower must remain behind the teammate and match heading/speed; side-by-side travel does not count.
- Drafting stops outside the bowl and cannot be used to regenerate energy while already escaped.
- Drift charge decays when the driver stops sustaining controlled slip.
- Both teams use the same physical thresholds. Only the pre-existing role identity changes drift gain slightly.
- The fixed 60 Hz Rust simulation remains authoritative in local, duel and online modes.

## Achievement and match report

The result panel now reports an MVP contribution score and the player's push-outs, knock-ins, support actions and perfect drifts. The score rewards objective-changing actions rather than raw time alive:

- Confirmed allied boundary pushes and enemy knock-ins carry the highest weight.
- Support, linked equipment hits and perfect slingshots add smaller contributions.
- Raw weapon hits contribute modestly and cannot outscore a decisive boundary play by themselves.

The transparent score is 6× confirmed push-outs + 6× confirmed knock-ins + 3× support assists + 2× perfect drifts + 2× linked equipment hits + 2× support-card activations + half of non-support successful weapon hits (integer floor). Zero-contribution matches show no MVP. Ties use the original server seat ID, not the client-local player ordering, so every participant sees the same MVP.

This is an accolade, not a hidden win condition or ranked MMR formula.

## Verification contract

Core tests verify drafting geometry, team-only eligibility, controlled-slip thresholds, straight-line rejection, perfect-release impulse/cooldown/energy, AI release timing, MVP scoring and backward-compatible deserialization.

The 50-match AI audit reports total draft ticks and perfect slingshots. The release gate requires both to occur in actual matches and captures a real perfect-release replay. The separate 288-game equipment comparison remains in place to catch build imbalance.

A successful CI run is required before calling these tuning values balanced. Human controller feel, mobile thumb ergonomics and competitive playtests remain separate acceptance gates.
