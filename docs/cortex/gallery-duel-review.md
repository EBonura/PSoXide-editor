# Can the first Sorter teach the exchange?

The teal disc below is the historical control. The new Gallery build uses the [exchange rules](first-arch-combat.md#gallery-exchange). Keep the exploration camera, cold lighting and ribs unchanged while comparing the duel.

## Playable pass

- Walk into the Sorter's first sweep. The claw used to circle around Aletha. Elbow, wrist and claw now share one damage window and one hit latch. The release HUD reads 84% after a single contact both inside and at reach. A left strafe leaves 100% through the first swipe.
- Lock on and walk straight in. The camera shifts sideways at short range and reduces its offset as the boom shortens. Forward follows the target bearing. At body contact the models can still overlap.
- Test R1 against R2. The light clip plays at 544/256 speed through source frame 48. Its trail and strike stay on frames 22–29, reaching contact around frame 11 at 30 Hz. Heavy still begins contact on frame 23. A light can recover into movement sooner.
- Compare the recorded approaches in `output/cortex-plan/tempo`. Weave fires early and closes to cut into the guard. Volley stops short and spends all five shots. Both finish at full health. Weave ends with full energy. Volley ends empty. The ranged clear is still viable without moving after the opening approach. Test the timing with human players before tuning again.
- Answer fires during the exposed windup. The diagnostic log reports the opening at simulation tick 1984, interrupt at 1989, return at 2019 and first cut at 2069. These are simulation ticks, independent of the video display counter.
- The separate Crown replay on the diagnostic build launches at tick 1983, attaches at 2026, releases at 2118 and lands on the east walk at 2157. This verifies traversal alone. A contested flank and a complete relay death and card reload test remain open.

## Repeat the opening

Use the five tapes in output/cortex-plan/teal/Replays.zip with the matching Gallery.zip. Launch the reference emulator from the unpacked directory, for example

```sh
reference-emu launch --path Intake.cue --embedded-playtest \
  --input-tape replays/idle.csv --stop-at-poll=2510 --steps=5020000000 \
  --route-log idle.csv --route-screenshot-dir frames --route-screenshot-interval 1
```

Each run acquires lock at poll 1770 and releases forward at 2005. This corresponds to display tick 2162 in all five runs. The comparison ends at tick 2666, about 8.5 seconds later. These are scripted tests of one approach. Recovery, spacing and player adaptation can produce other results.

| Tape | Input after lock | Result at the cut |
| --- | --- | --- |
| idle | Walk up, then no inputs | Full health, Sorter alive |
| quick | R1 every 44 polls | Full health, Sorter alive |
| heavy | R2 every 44 polls | Full health, Sorter alive |
| bolt | Triangle at 1900, then five R2 presses 44 polls apart | Full health, Sorter dead, no energy |
| mixed | Heavy, swap, bolt, swap, heavy | Full health, Sorter alive, energy restored |

An input in recovery may be ignored. Count actual starts and hits separately when instrumenting. Verify the red contact bracket and the orange target rail at close quarters. Compare Duel.mp4 around 4 and 7 seconds. Idle.mp4 is the no-input control. The videos alone cannot distinguish a missed attack decision, a tracking error, a missed capsule and damage rejection.

## Test order

1. Log the Sorter's attack choice, facing and range, live attack capsule, nearest hurt capsule and contact outcome. Draw the volumes only in a diagnostic build. Recheck the unmoving target at contact, one step out, and just beyond reach. A swing should connect where the claw crosses Aletha and miss after a correctly timed sidestep.
2. Give lock-on a separate close-range composition. Start with a small horizontal bias, shift smoothly and keep the side stable. Reduce bias near walls before pushing the camera into Aletha. Keep the enemy's striking limb and Aletha's feet readable on both sides of the bridge. Test approach, backpedal, crossing, wall squeeze, grapple and target death.
3. Retime one light animation and its contact together. Trial contact at frame 9–11 at 30 Hz and recovery into a step at 19–22. Keep heavy contact at frame 23 as a control. Check hit and miss recoveries separately. Do not move the damage track ahead of the visible blade.
4. Test a defensive response to repeated bolts. Let the first one land. After a clean hit the Sorter can angle its armoured side toward the shooter. Keep the flank open and expose the core during its heavy windup. A bolt through the opening should interrupt and earn a close punish. No forced stance sequence.
5. Compare a new player with a repeat player. Keep a viable melee clear and a ranged clear that requires moving or timing. The exchange should buy a faster or safer clear. Check whether the player can explain a miss, a parry and the next available switch without reading a guide.

After this duel works, introduce the broken crown in safety, then make it a risky route to recover or flank during the next encounter. Time a death run from the relay with the shortcut open. Test that the shortcut survives rest, death and card reload before relying on it.
