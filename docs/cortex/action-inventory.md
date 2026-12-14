# Cortex Ignition player actions

Source audit of the editor playtest guest and [Sorting v2](../../projects/cortex-sorting/project.ron) at project SHA-1 `81ed81f534a4a1e3a07c29ce8403a86f44eeb404`. The replay covered walking and a pickup. Combat, persistence and traversal below describe code paths. Timing uses 60 simulation ticks per second, independent of rendered fps.

## What Sorting actually provides

- **Sprint and dash already work on a fresh save.** World node 1 omits `start_abilities`. The [schema](../../crates/psxed-project/src/scene_types.rs#L54) defaults to all, the [cook](../../crates/psxed-project/src/playtest.rs#L848) exports the bits, and the [guest](../../engine/examples/editor-playtest/src/playtest_runtime.rs#L1916) unions them with saved grants. The two one-use TAKE fragments (`tunnel_frag_sprint`, `tunnel_frag_dash`) teach existing moves. Their rewards grant ability bits, no modules. To gate either move, explicitly start it false and test with a fresh save.
- [Nodes 1–7 and 464–469](../../projects/cortex-sorting/project.ron#L51) provide Aletha, one REST relay and two fragments. There is no opponent, hook target, vitality circle or module pickup here. The monolith needs authored traversal geometry or hook targets to support those paths.
- [Character 62 uses animation set 61](../../projects/cortex-sorting/project.ron#L1402). It binds light, heavy, ranged, Roll, HookLaunch, ArchPerch, fall, land and reactions. The nearby set with Intro and lateral dash clips is a different resource. [Kits and fallbacks](../../engine/crates/psx-level/src/combat_verbs.rs) determine what can execute. An available clip alone does not create an input.

## Field controls

| Input | Result and constraints |
| --- | --- |
| Left stick or D-pad | Camera-relative movement. The D-pad takes over inside the stick deadzone. Move while locked to strafe. Falling and landing are automatic. |
| Right stick | Orbit and pitch. Flick horizontally while locked to change enemy. With precision aim it offsets the reticle instead. |
| R3 | Toggle hard lock. With no eligible target and no aim, recenter. Automatic soft framing is camera-only. |
| Hold Circle while moving | Request sprint immediately if learned. Aiming or firing suppresses sprint. Holding for 16 ticks consumes the tap. |
| Release Circle before 16 ticks | Dash if learned and the mobility kit is bound. Direction is latched. Neutral goes forward, toward the target when locked. Locked slides preserve facing. Attack and evade windows govern buffering and recovery. |
| Cross | Use the available nearby prompt when free. Advance pages, reveal text or acknowledge a reward. Circle also closes a legacy panel. |
| Triangle | Swap Horizon and Zenith if both kits are present and cooldown permits. Knockdown and a claimed field can prevent it. Swap clears pending strike and evade requests. |
| Horizon R1 / R2 | Light / heavy strike. Presses can buffer into authored windows. Connected strikes restore Energy. No separate combo button. |
| Zenith R2 | With Aletha’s ranged kit, request a shot. Free fire follows facing, lock targets an enemy, and held L2 gives precision aim. R1 does not perform a second ranged attack. |
| Zenith L2 + R2 | After eight uninterrupted aim ticks, a selected reachable hook takes priority over a shot. A regular shot does **not** require those eight ticks. |
| Circle during hook travel or perch | Drop immediately. Release is consumed. Timeout and disabling reactions can also detach the player. |

Sources include the [pad adapter](../../engine/examples/editor-playtest/src/input.rs#L24), [bindings](../../engine/examples/editor-playtest/src/runtime_config.rs#L136), [tap logic](../../engine/examples/editor-playtest/src/main.rs#L941), [motor](../../engine/crates/psx-engine/src/character_motor.rs#L1104), [update order](../../engine/examples/editor-playtest/src/playtest_update.rs#L824), [shot vs hook dispatch](../../engine/examples/editor-playtest/src/playtest_update.rs#L1688), [target selection](../../engine/examples/editor-playtest/src/player_ranged.rs#L70) and [hook lifecycle](../../engine/examples/editor-playtest/src/hook_runtime.rs#L382).

## Combat and recovery

- **One health pool, one Energy pool, two stances.** [Sorting’s controller](../../projects/cortex-sorting/project.ron#L55) sets 200 HP, 100 Energy, 20 per shot, 12/20 per light/heavy connection and 1.25× opposite-stance damage and poise scaling for incoming hits. Ground waiting supplies no Energy. [Cortex disables stamina limits](../../engine/examples/editor-playtest/src/playtest_runtime.rs#L3689) even though the serialized motor contains costs.
- **Parry by swapping.** Sorting specifies 300 ticks cooldown, 72 ticks swap duration, 25 ticks of swap protection and an initial eight-tick parry window. A qualifying fighter hit refunds 20 Energy, clears cooldown and arms a 2× damage and poise critical for 60 ticks. The timer waits through swap. A critical poise break can knock down. Hazards cannot be parried. See [defender](../../engine/examples/editor-playtest/src/playtest_runtime.rs#L1855) and [hit resolution](../../engine/crates/psx-game-runtime/src/combatant.rs#L545).
- **Perch.** An authored hook requires a clear body path and air allowance. Aim and fire within an outward arc. While attached and not firing, restore 20 HP and 20 Energy per second up to capacity. The 360 attached ticks reset after 120 consecutive grounded ticks. See [air budget](../../engine/crates/psx-game-runtime/src/combat_flow.rs#L157) and [arc clamp](../../engine/examples/editor-playtest/src/player_ranged.rs#L36).
- **Level-dependent interactions.** Strikes can damage authored destructibles and [claim matching vitality circles](../../engine/examples/editor-playtest/src/game_logic_runtime.rs#L940). A claimed [field](../../engine/crates/psx-game-runtime/src/vitality_circles.rs#L68) locks swap inside, restores both resources on match and drains HP nonlethally on mismatch. Cross can activate a wired switch, read a message, collect a reward or rest. [Rest and death](../../engine/examples/editor-playtest/src/playtest_runtime.rs#L1204) reset combat and rearm transient world state. Rest records the resume point and attempts a card save. Death returns to the checkpoint or initial spawn. A [pickup grant](../../engine/examples/editor-playtest/src/playtest_runtime.rs#L473) updates in-memory save state, which alone does not prove a successful card write.

## Menus and limits

- Where an [opening](../../engine/examples/editor-playtest/src/opening_sequence.rs#L90) is bound, release menu confirmation then hold Cross for 30 ticks to skip. The initial message takes Cross. Both block the gameplay menu.
- [Sorting flow states](../../projects/cortex-sorting/project.ron#L784) bind Start to inventory and back. **Inventory runs live**, with the UI taking input. System pauses. [D-pad](../../engine/crates/psx-engine/src/game_app.rs#L1995) navigates and adjusts sliders, L1/R1 change tabs, Cross confirms and Circle backs out. [Inventory](../../engine/examples/editor-playtest/src/playtest_scene.rs#L809) supports selecting, assigning and removing modules with Square at a socket. [Four sockets](../../engine/crates/psx-game-runtime/src/vitality.rs#L1) correspond to low/high HP and low/high Energy. Effects fade toward the bar midpoint and work across stances.
- No regular jump, free grapple, climb, block, dedicated parry, manual heal, item-use or independent backstep input is mapped. [Select + L2](../../engine/examples/editor-playtest/src/duel.rs#L100) belongs to the duel harness. [Select + L1/R1](../../engine/examples/editor-playtest/src/playtest_update.rs#L692) are training resets. L3 is conditional collision debug. Square + D-pad belongs to the characterless fallback.
