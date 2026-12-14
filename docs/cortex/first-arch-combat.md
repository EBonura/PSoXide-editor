# First arch combat and progression

**Proposed experience.** Aletha follows the empty ore carriers back to the arch. A player who understands the place can take a shorter route. A player who understands the machines can turn an incoming hit into the next attack. Both kinds of knowledge survive a death.

## What runs today

The [sorting station](../../projects/cortex-sorting/project.ron) has Aletha, the SYNC RELAY checkpoint and separate Sprint and Dash pickups. The gallery leads to a closed inspection slit. The new [Counterflow intake](../../projects/cortex-intake/project.ron) is a standalone grid with a relay, two gated grants, a bridge and two sloping side routes. See the [action inventory](action-inventory.md) for controls and runtime constraints. Enemies, hooks, the shutter, shortcut, monolith connection and guardian below are proposed. The existing [training duels](combat-duels.md) exercise combat separately.

The [player controller](../../engine/examples/editor-playtest/src/input.rs) and [action bindings](../../engine/examples/editor-playtest/src/runtime_config.rs) support the following DualShock layout.

| Input | Action |
|---|---|
| Left stick or D-pad, right stick | Move relative to camera, orbit camera |
| Cross | Interact, collect or rest when prompted |
| Circle | Hold to sprint, tap to evade after the corresponding unlock, drop when attached |
| R3 | Toggle target lock |
| Triangle | Change between Horizon and Zenith |
| Horizon R1 / R2 | Light strike / heavy strike |
| Zenith R2 | Fire directly. Hold L2 for precision aim |
| Zenith L2 + R2 with hook brackets | Launch toward the selected arch fragment. Without a valid selection R2 can fire instead |

**Current reference values.** The sorting controller uses 200 health, 60 poise and 100 Energy. Simulation runs at 60 ticks per second. Read the character record again after each tuning pass.

- Horizon earns 12 Energy on a light contact or 20 on a heavy. A miss earns nothing. Zenith spends 20 per projectile emitted. Grounded waiting restores no Energy. The [runtime motor rules](../../engine/examples/editor-playtest/src/playtest_runtime.rs#L3689) remove stamina limits.
- Matching attacks do full damage. Against Aletha, an opposite stance deals 1.25 times damage and poise damage. This is a defender setting. Ordinary posture breaks stagger. A critical that breaks posture can cause protected knockdown.
- Aletha's normal swap cooldown is 300 ticks, five seconds. The first eight ticks of a swap can parry a fighter's hit. Success refunds 20 Energy, clears swap cooldown and primes a double-damage, double-poise critical for 60 ticks. The next shot consumes it on release, a swing on contact. Environmental hazards cannot be parried.
- While perched and resting, Aletha heals and recovers Energy at 20 points per second. Firing pauses recovery. Six seconds aloft are shared between attachments. Two continuous seconds grounded restore the allowance. Hook selection currently requires the same runtime room and a clear path. Keep the launch, perch and drop together when cutting streaming cells.

See the runtime implementations for [combatant](../../engine/crates/psx-game-runtime/src/combatant.rs), [Energy and air budget](../../engine/crates/psx-game-runtime/src/combat_flow.rs), [hook selection](../../engine/examples/editor-playtest/src/hook_runtime.rs), [input ordering](../../engine/examples/editor-playtest/src/playtest_update.rs), [pickup grants](../../engine/examples/editor-playtest/src/playtest_runtime.rs) and [save fields](../../engine/crates/psx-game-runtime/src/save.rs). These take precedence over historical tuning in [combat flow](combat-flow.md).

## Gallery exchange

The Gallery overrides Sorting with an 18-tick transition and 120-tick cooldown. Triangle still controls the change. A Horizon blade contact or Zenith projectile hit clears an active cooldown and plays the ready cue. A miss or a projectile arriving after switching back to Horizon earns no reset. The normal parry rules still apply.

Run `make cortex-exchange-check` from the editor checkout. In [Exchange](replays/exchange.csv) the opening swipe catches a late heavy. Aletha interrupts with a shot and lands a return heavy. In [Answer](replays/answer.csv) the interrupt earns an early return to Horizon. The first light hit refunds the cooldown again. The check also requires two follow-up hits. Use `bash scripts/cortex/sorter-contact.sh` with the release disc to check actual damage at two distances and after a sidestep.

Two pale lines above the lock indicate the Sorter's temporary guard. After a clean bolt, frontal bolts for 108 ticks deal quarter base damage and zero poise damage. A glancing shot cannot extend the guard. Flank shots, critical shots and shots into an exposed windup bypass it. A blade hit consumes the guard for 50% extra base damage. Windup and interrupt cues have visual priority. There is one guard slot for this duel. Give each enemy independent state before testing multiple Sorters together.

## Dropping into the duel

In the Gallery, face the Sorter from the entrance to the Weigh House. Switch to Zenith with Triangle, hold L2 and aim up at the central crystal. Fire R2 with the hook brackets visible. The separate east crown still leads to the relay.

Once attached, press Triangle to draw the blade. The view tips toward the floor. R2 DROP releases into a heavy swing. Wait for R2 CRIT to earn double base damage and poise damage on that swing. Charging takes 75 attached simulation ticks with firing paused. The impact still needs actual blade contact. Circle releases without attacking.

The [plunge playtest](replays/plunge-playtest.json) supplies a route to the editor MCP playtest tool. Use the Gallery diagnostic build with tracking enabled. The optional `grapple_strike` flag requires `grapple_landing` and checks for one charged heavy contact from that release. It also requires a stable landing. The [poll tape](replays/plunge.csv) reproduces the same input through the reference emulator.

## Proposed first playable loop

**Decision at contact.** Spend a quick strike to keep pressure, commit to a heavy to buy separation, or hold the exchange for a timed swap. At range, reserve the last shot to interrupt the exposed half of a windup. Use the opening to close again once the swap is ready. If the player empties Zenith early, a rib offers cover, a ramp offers distance, and a floating shard offers recovery with a clear line of sight back to the enemy.

Five shots can exhaust a full bar. At 80 Energy, one heavy followed by a shot returns to 80. At zero, two light contacts or a single heavy fund one shot. Make these changes legible on the Energy bar. Give a successful contact a short rising note and mark the cost of one shot. Use a distinct hollow sound for an empty trigger. Never spend ammunition on a tutorial switch that can strand the player.

### Route and lessons

| Place | What happens | What the player can learn |
|---|---|---|
| Return duct | Aletha wakes beside the relay. Place the Sprint fragment before the first turn. Leave the second turn quiet. | Walk first, then feel how much faster the next straight goes. The turns keep the ceiling of the hall out of sight. |
| Intake threshold | The Dash fragment sits at the point where the duct opens into the hall. Keep the landing clear. | Try a dash without a threat, then choose a route. Leave an unobstructed walk back to either fragment. |
| Lower lanes | The western ramp runs beside the rollers. Add an optional hook above its low point. Stage the next chamber through a gap on the eastern ramp. | Drop back onto the slope after a miss. See the sorter from the side or recover on the perch. |
| Upper bridge | The direct path frames the exit. All three routes converge at the north landing. Widen that landing into a safe flat arena before introducing the first Light Rizer. | Read the raised inspection arm, dodge, land a heavy and turn the gained Energy into a shot when the sorter retreats. A shutter opens after the duel for the first glimpse of the arch. |
| Dunes and buried return | Cross laterally past the arch. Descend into a second intake. A Heavy holds the lower passage. A second, ranged Light activates only after the player crosses the next bend. | Use a rib to break sight, draw the Heavy onto level ground, then choose the ramp or the high angle. |
| Return gallery | Open a service door from above the return duct. A collapsed side passage holds an optional fragment and a view of the scaffold landing. | The next death costs a much shorter walk. The upper gallery was a real destination. |
| Arch foot | Exit against a wall of stone, walk across its blue vein and pass through the opening. Look back at the sorting station before climbing the scaffold. | The silhouette has become a level. The extraction factory begins on the far side. |

Use all three elevations for different jobs. The bridge exposes a clear target but offers little recovery space. The lower ramps allow retreat, with a flat pocket for each exchange. The perch exposes the player while they choose between a shot and healing. Keep ledges out of the first duel and check the lock camera on both ramps. Build the ramps, sill, rail channel and cover as grid surfaces. Reserve separate animation for the moving parts.

### Opposition and guardian

**Light, the sorter.** It checks the same pile twice, lifts one inspection arm and lunges in a straight line. The raised arm breaks the silhouette. Recovery leaves its front open. Give the first sorter only the melee kit. It cannot swap. A later variant parks behind a rib, peeks and fires. Use the same raised arm and add a charge note.

**Heavy, the carrier.** Its shoulders settle before the clamp closes. A deep double ratchet announces the planted strike. If Aletha retreats early, the carrier advances one more step before planting. Make its committed recovery long enough to try a heavy contact. Introduce its ranged follow-up only after the player has seen that recovery safely.

**First arch guardian, the Extractor.** Place this encounter at the end of the factory in Area 2. Rehearse it separately in a small duplicate of the intake. The guardian has one health bar and two patterns.

1. A clamp plants across one lane. The player can step behind the arm for Horizon contacts or interrupt the exposed windup with a saved shot. At the end of recovery the guardian changes stance. Its posture and sound announce the next attack.
2. Below half health the clamp lingers for a second beat. A pressure wave crosses the lower ramp. Climb, evade on the ground or take the perch. Firing from above trades away recovery. Keep a ground punish after every sequence.

No mandatory parry, colour immunity or airborne-only target. On victory the clamp releases its stone. The player overloads the arch and its remains become a checkpoint. Ordinary workers resume their tasks after rest. The guardian stays defeated.

### Death and progression

Start with one durable relay at the cradle. Use a second before the guardian. Rest restores resources and resets ordinary encounters. Death returns Aletha to the last claimed relay and restores health and Energy. Keep ability pickups, the service door, one-time rewards and guardian defeat. Reset transient timers, encounter alerts, projectiles and unfinished boss damage. On New Game restore the original opening state.

For the first slice, the lost ground between relays is the death cost. Do not add currency or a recovery run yet. The optional fragment reconnects a memory of 11 and reveals a route clue. If the route alone fails to make rest a hard choice, revisit the reward economy after observing players.

The save format has checkpoint, ability and world-flag storage. Verify these particular interactions across death and a cold reload before promising persistence. Use the existing Sprint and Dash identifiers while testing migration. Never make a timed field the only way back to a missed unlock.

## What to test first

1. **Control and fairness.** Record first entry, missed pickup, empty Zenith, hook failure, voluntary drop, cooldown expiry and one successful parry. Compare the 300-tick cooldown to a 120-tick trial with identical clips and stats. Count refused swaps, time spent waiting and whether repeated swapping replaces dodging. Keep the original tuning until the shorter interval earns its place.
2. **Combat reliability.** Use isolated flagged duels for Light and Heavy with 20 matched seeds each. Count stalls, hits, stance changes, Energy starvation and interruptions. On a pad, separately finish the first fight with melee alone and with both stances. Test the guardian with no perch and no parry. A bot cannot judge whether a tell reads clearly.
3. **World state.** Die before and after opening the return door. Reload after each pickup, after the shortcut and after the guardian. Check that no reward duplicates, no timed gate traps the return and no ordinary worker spawns into Aletha. Target under 20 seconds of uninterrupted movement from the relay to the rematch after the shortcut.
4. **Art and performance.** Compare identical camera positions at 320 × 240 with HUD on. Capture the bridge looking down, ramp looking up, a lock reversal, a shard drop and the boss transition. Record worst presentation gaps, missed two-refresh deadlines, disc waits and peak memory. Budget one active opponent first. The [arch walk baseline](arch-walk.md) measures traversal only. Repeat on console before claiming 30 fps.
5. **Discovery.** Give five new players the controller. Record when they first spot the arch, where they think the ore came from, whether they find the shortcut and whether they attempt to walk through the arch unaided. Change the framing before adding directions.
