# Elevated hook traversal

## Gallery and Sifter

Slot 41 uses HookLaunch at 10 Hz and normal playback speed. The knees compress for 12 simulation ticks. The feet leave the deck after tick 15. The actor accelerates along the swept segment and turns beneath the raised hand. The turn ends six ticks before the catch at tick 42. Both shoulder and leg chains stay visible. The cloth frame follows the motor while the neck and turn supply inertia. The crystal burst starts at tick 12. Fragments start returning at tick 22. The hand catches at tick 42 and the body becomes solid at tick 58 as the legs swing out. Keys 7 and 13 match the resting grip in ArchPerch (frame 7, zero-based). The six swing intervals each last eight ticks. A shot takes priority over the swing. Releasing blends the resting grip into Fall for 12 ticks. The charged drop strike keeps its own action.

In the editor checkout, run the motion baker with `--grapple-only` after baking RangedAim. This regenerates ArchPerch and HookLaunch together. Keep the binding at speed 256 and disable in-place compensation. Test both crown.csv and plunge.csv in Gallery. Sifter keeps only the east walk and uses crown.csv.

## Original Graybox Reach prototype

Graybox Reach has three Hook Point nodes and three solid raised platforms near
the starting courtyard. Hook transforms are landing foot positions, in authored
world units. The runtime marker floats 96 units (1536 authored units) above each
landing. Add more with the editor's Hook Point placement tool and position them
at the centre of a clear, supported platform. The cook rejects more than 32 hooks.

In Zenith/ranged stance, hold L2, aim at the crystal, and press R2 when its white corner brackets appear. R2 fires the weapon when no usable hook is selected. Selection
uses a 30-pixel radius around the actual aiming reticle, a 1600-runtime-unit
maximum range, and a destination at least 32 units above the player. It checks
camera visibility, a full player-body path, walkable floor support and live
actor/prop blockers. Hooking requires a readied gun and an idle, uninterrupted
player; enemy lock-on alone cannot enable it.

The move shares the dash polygon departure, wire body, wake, and reconstruction.
It first plays the dedicated HookLaunch anticipation for 12 simulation ticks
(about 0.2 seconds), then bursts and holds three capture ticks before flying.
The wire body plays the forward dash animation, flies toward a waypoint above the landing,
and descends to it at tick 42. Reconstruction follows for 36 ticks.
Travel checks body clearance again each tick, so a newly blocking actor or door
aborts the move at the last safe position. A hit/death cancels traversal. Holding
R2 does not retrigger it, and the movement does not refund stamina or retain fall
velocity. The camera follows the ascent while holding the travel heading and initial aiming pitch.
Cloth resets its physical origin during flight and shares the wire/reassembly
presentation, preventing the fast ascent from stretching the scarf.

| Node | Authored landing X/Y/Z | Runtime platform height |
| --- | --- | --- |
| Hook / Arrival | -4096 / 2048 / -2048 | 128 |
| Hook / Mid tower | 0 / 4096 / 2560 | 256 |
| Hook / High overlook | 6144 / 6144 / 5632 | 384 |

The first implementation uses the project's BSP collision backend. Hooks remain
ordinary editable scene nodes and cook to typed entity records; their names do
not control gameplay. Existing projects without hooks retain their input mapping.

A close-range crystal projectile crash exposed by the elevated views was also
fixed: widening a bolt could make the lower bound of its glow-size clamp larger
than its upper bound. Crystal width now stays within the screen-size limit.

Hook Launch (slot 41) reuses the existing `aletha_dash_fwd` clip (resource 36)
and the forward dash's playback options, including speed 123/256 and its full
frame range. The custom jump/flight prototypes are no longer bound to traversal.
The dedicated action slot lets hook movement retain its own collision and
breakup timing while sharing the dash animation asset.

The lens is an additive focal-length multiplier over the selected camera profile:
+8/256 during anticipation, -52/256 during flight, easing by at most 6/256 per
tick. With the current 43-degree vertical FOV this is roughly 42 -> 53 -> 43
degrees. Landing or interruption eases back to the unmodified profile; reset
clears the effect. Free and locked base camera settings remain editable.

Validation: all three updated landings replayed successfully in PSoXide; 316 runtime
tests, three project hook tests, and the motor teleport regression pass. The final
guest has zero remaining scanned load hazards and passes its scratchpad stack
guard checks. This build has not been tested on a physical console. Review media,
input tapes, logs and the shipped disc hash are in `build/graybox-reach/hooks/`.


Text-free signposting uses a mint octahedron inside four separated shards.
These render in the world ordering table, visible outside aiming mode and
occluded by level geometry. Selected hooks brighten and gain four white screen
corner brackets; the normal aiming reticle yields to those brackets. There is
no hook text prompt, landing-pad outline, vertical guide or ledge arrow.
The beacon has a two-unit bob and remains visible after landing. Decoration
never bypasses range, LOS or body-clearance validation.

Current signposting review media and the shipped disc hash are in
`build/graybox-reach/hooks/crystal-only/`.


During traversal the camera aligns behind the fixed departure-to-landing
bearing, preserving the initial aiming pitch. Right-stick and recenter inputs
are ignored until landing/cancellation. Anticipation permits a short heading
alignment; the flight holds that heading through the vertical descent without
flipping. The FOV swell and collision handling remain active. A deterministic
neutral-stick versus full-stick replay produced identical flight screenshots.
Flight-v2 review media and validation logs are in `build/graybox-reach/hooks/flight-v2/`.

Latest dash-reuse build and replay evidence: `build/graybox-reach/hooks/dash-reuse/`.

## Return channel study

Open projects/cortex-span/project.ron with the traversal editor. Run
`make cortex-span` to regenerate from the saved Cleft and
`CORTEX_SPAN=1 make cortex-gallery-disc` to export to build/cortex-span.
This overwrites the study on regeneration. The source Cleft stays intact.

The only fragment is across the open channel. Take the west incline to reach
the far bank on foot, or climb out of the channel along the east side after
a missed crossing. The generator checks walkability from the approach,
the far side and the bed. It also checks both corners of each longitudinal
floor seam on the entrance and both ramps. The arrival deck is 1600 grid
units above the departure deck. The drain is 1600 units below it.

Use the pad-poll tapes under docs/cortex/replays on the Span release disc.
Both span.csv (fragment) and span-west.csv (incline) open the ASSAY 07
message by poll 2930. The span-drain.csv fall opens ASSAY 08 and returns
to the entrance deck via the east incline. The two ridges flanking the far
bank are decorative. The entrance has a continuous ceiling across bays
11–13. Generation checks its seams both along and across the passage.

Use span-drain-playtest.json for the MCP playtest. Each ground_zones entry
is a pair of inclusive minimum and maximum positions in editor units. The
checker requires separate, ordered ground contacts after warm-up. The
tracked run reached the drain, the east slope and the entrance deck at
polls 2701, 3168 and 3410. Airborne and attached samples do not count.

### Inspect a passage

Run `grid_check_seams` on a continuous run of single-storey sectors. In
Cleft and Return Channel the entrance uses the following world coordinates.

```json
{"room":3,"from":[10,-21],"to":[12,-19],"show":"both"}
```

The query compares both endpoints of each internal edge. It reports missing
panels and height changes in grid units. Use `floor` for an open deck or
`ceiling` above steps. Leave intentional ledges outside the rectangle.
Subdivided sectors and stacked spans need separate inspection.

Both generators join the Weigh House to the last rib using the same panel
profiles. To repair just these three panels in an existing Cleft copy, run
the traversal-enabled cleft example with `--repair-entry` in the editor
workspace. The full generator discards the Gallery-only strike crown so
the shelf keeps its original movement slot.
