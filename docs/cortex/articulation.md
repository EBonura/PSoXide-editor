# Gallery motion test

Run `make cortex-stride-disc`, then `make cortex-stride` in PSoXide-editor.
The study enables sprint and dash at spawn in a disposable Gallery project.
Hold Circle to sprint, tap Circle for a dash, or press L1 to dash immediately.
The default Gallery and `make cortex-motion` still use their own discs.

## Authoring

To rebuild Poise, Flow and Drive, run `blender --background --python scripts/cortex/stride.py`
with the original Aletha rig available. Each clip has 24 samples plus a duplicate
of the first sample. The light walk covers 76 world units, full travel 136 and sprint 200.
If you change the foot paths, update the distances in the SDK guest's
`engine/examples/editor-playtest/src/motion.rs` as well. The character motor
owns displacement. Only actual horizontal travel advances the gait phase.

Aletha uses nine rotations and Artigli uses six, each specific to its cooked skeleton.
For a new rig, measure the bind pivots again at the cooked scale. Supply the
parent joint that carries each pivot and a mask of the whole moving subtree.
List distal adjustments first. A shoulder carries the hand, then a torso turn
carries both. The current mask supports joint indices 0 through 31.

Call set_articulation after setting clip phase, crossfade and any secondary
clip. The renderer, attachments and combat read the resulting snapshot.
Keep attack contact chains clear of procedural offsets during active frames.
The enemy stops following the target when the attack commits. Its head pitch
uses the same phase as the attack. Hook, knockdown and other unprofiled
actions retain their authored poses.

## Inspect the motion in MCP

The read-only `animation_joint_motion` tool accepts an Animation Clip
resource ID from the open project. Gallery examples are shown below.

| Clip | Request |
| --- | --- |
| Aletha, saved run | `{"clip":77}` |
| Aletha, Stride run | `{"clip":77,"stride_preview":true}` |
| Aletha, light walk | `{"clip":74,"stride_preview":true}` |
| Aletha, full travel | `{"clip":73,"stride_preview":true}` |
| Artigli, run | `{"clip":34}` |
| Artigli, melee | `{"clip":141}` |

Each row measures rotation relative to the parent. A hand carried through an
arc by the forearm can have zero local rotation. Check total angular travel,
maximum departure from the first pose, and which frame ends the largest
step. For looping clips, compare the last stored pose with the first using
`endpoint_gap_deg`. These are source measurements. They exclude the
runtime's distance clock, crossfade, additional joint rotations and scarf.
The root uses model space. Inspect the replay to judge the complete motion.

Run `make cortex-mcp` and then `python3 scripts/cortex/check-motion-mcp.py`
to check the installed server against both skeletons and all three Stride loops.

## Scarf

The collar follows the animated socket every tick. Two edges of four free
rows solve at half the video rate. Both histories shift together inside a
moving frame, keeping the root from pulling away during a sprint or dash.
The knot carries most of the lift and the tip falls as speed drops.
On side views the solid renderer preserves two pixels across edge-on folds
using the existing vertices. The two pinned vertices stay on the socket.
Run the `model_rendering::scarf` tests in psx-game-runtime for both video
rates. The turn tape includes a lateral sprint, braking and a dash.

## Replay checks

Build the instrumented variant and run these from the editor root.

```sh
CORTEX_CROSSCUT_CHECK=1 PSOXIDE_GUEST_OPT=size make cortex-stride-disc
python3 scripts/cortex/check-motion.py build/cortex-stride/crosscut-diag/Intake.cue
python3 scripts/cortex/check-stride.py
python3 scripts/cortex/check-articulation.py
```

The stride check measures forward toe drift on straight sections with the
sampled toe at or below the actor floor for five consecutive samples.
It does not test lateral sliding, turning or stairs. The combat check requires
both hits, a moving off hand, a neutral firing chain and a committed enemy
attack. Use the regular disc for timing because diagnostics read extra joints
and emit text on each simulation tick.

## Release timing

Run `make cortex-stride-profile` on a built disc. It uses the same pad inputs
as the contact and combat checks. Each window reports display changes per
60 emulator refreshes. The opening load is excluded. The sprint and combat
runs trained the code placement in `scripts/cortex/stride.layout`.

To retrain after changing runtime code, run `make cortex-stride-train`.
This builds a separate plain disc and writes the candidate in a new
`build/cortex-stride/training/pacing.*` directory. The playable disc
stays in place. Save the baseline report. Pass the
absolute path of the candidate to `PSOXIDE_GUEST_LAYOUT` when running
`make cortex-stride-disc`, with `PSOXIDE_GUEST_LAYOUT_REQUIRED=1` to
require an exact binding. Repeat the profile and compare the separate
`docs/cortex/replays/stride-rush.csv` run through poll 1780. Only replace
the selected layout after verifying the improvement. The sprint-turn tape
and rush tape are held out of training.

Initial placement benchmark before revising the arm swing and stride lengths

| Window in pad polls | Plain FPS | Placed FPS |
| --- | ---: | ---: |
| Combat route 450–2000 | 22.51 | 23.85 |
| Strike and shot 1540–1800 | 24.92 | 26.08 |
| Sprint route 450–1120 | 22.98 | 24.27 |
| Untrained rush 450–1780 | 22.33 | 23.70 |

Measured with PSoXide on SDK 295155057 and the local Gallery overlay.
The rush replay uses an early sprint and a rightward dash. Its intervals
lasting at least four refreshes dropped from 54 to 28. Sustained 30 FPS
requires more work. The older exchange tape stalls at an interaction in
this build and cannot verify the combat section.

With the longer gait cycles and revised arm timing, the release replay
measured 23.83 FPS overall on the combat route, 26.21 during the strike
and shot, 24.27 on the sprint route and 23.68 on the rush route. The
Blender bake checks the elbow and wrist motion relative to each parent
and the angle between successive samples, including the loop seam.
The hands in the cooked mesh have no separately weighted fingers.

With the revised scarf and the matching layout, the combat route measured
23.77 FPS, the exchange 26.08, sprint 24.23, rush 23.64 and turn 23.25.
The same guest without placement measured 22.54 on the combat route,
23.05 on sprint, 22.30 on rush and 22.00 on turn. Long gaps on the turn
fell from 29 to 15. These are emulator display flips per second at 60 Hz.

The next gait pass brings the foot closer under the pelvis at touchdown,
lets the elbow open behind the hip and delays the returning wrist. The
installed MCP check now limits local leg steps on each side of both loops.
The maximum sprint knee step fell from 48 to 24 degrees per source sample.
In the diagnostic replay the toe moved a median of one unit and a maximum
of four over four ticks across 48 travel and 43 sprint windows. The
release scored 23.77 FPS on the combat route, 26.18 during the exchange,
24.27 on sprint, 23.67 on rush and 23.25 on the turn tape.

## Motion references

Use the [CMU Graphics Lab subject 16 index](https://mocap.cs.cmu.edu/search.php?subjectnumber=16)
for the 120 Hz walk (15) and run (55). Save 16.asf, 16_15.amc and
16_55.amc together and pass their directory to
`python3 scripts/cortex/stride-reference.py` with NumPy installed.
The motion database was supported by NSF Grant 0196217.

The script computes joint positions through the ASF hierarchy and takes
one cycle between peaks in left ankle reach. It averages the left arm
with the opposite arm shifted half a stride and smooths across the seam.
The first four printed pitch curves feed the arm keys in stride.py. Walk uses
a larger swing for visibility. Run offsets the pitch to suit Aletha's
proportions. Wrist lag, lateral sweep and spine remain authored.
The game advances the cycle by distance, independent of capture duration.

The bake checks hand triangles against the trunk and thighs at 24 keys
and their midpoints. This covers the authored loops before compression,
blending and runtime articulation. In the emulator the median and peak
toe drift were 0 and 2 for walk and 1 and 2 for sprint.

## Analog walk

Poise uses the foot timing of CMU 16_15 as a reference. The hips rise
over the planted foot and settle while both feet touch the floor. Vertical
lift starts before horizontal release to keep the toe clear at PS1 precision.
Stride bypasses the original WalkWindup transition, so its disposable
project uses that slot for Poise. The saved Gallery keeps the original clip.

At a pace of 576 or lower in Q8 the game selects Poise. On the way back up
it holds that gait until 672. A change in pressure during walking blends
the two poses and stride lengths over eight ticks with one phase clock.
Entering a walk directly selects the gait for that pressure. The travel
and sprint motor speeds are unchanged.

The pressure replay in check-stride.py verifies the phase increment for
each tick, both transitions, and foot movement while grounded. With the
third gait, the placed release measured 23.71 FPS on the combat route,
26.18 during the exchange, 24.04 on sprint, 23.55 on rush and 23.10
on the turn replay. Heap headroom after the safety margin was 29,746 bytes.


## Sprint contact and recovery

For Drive, stride-reference.py also prints thigh and shin angles from
samples 102 through 173 of 16_55. Average the two sides half a stride
apart and take every third sample. Use the measured angles to reconstruct
the ankle path with Aletha's leg lengths. Both the arms and legs start
three keys past maximum ankle reach so the cycle opens at contact.

The toe stays planted through key 5. During recovery the foot clears
slopes and reaches forward over the final four keys to match the 200-unit
stride. The thigh peaks around 56 degrees from vertical versus 85 before
and 46 in the source. The capture guides the poses while the game keeps
the original speed and Circle input. The final sprint replay yielded 33
grounded windows over four ticks each. Peak drift was two world units.

## Forward lean and follow-through

The local spine angles understated the effect of the rearward bind pose.
The earlier Drive clip leaned 7–10 degrees from the hips to the shoulders
during left support. CMU 16_55 measured 16–20 degrees over the same phase.
The new clip exaggerates the lean slightly for the gameplay camera.
The exported shoulder midpoint relative to the hip midpoint varies from
18.1 to 23.6 degrees over the cycle. Neck pitch relative to the bind
orientation varies by 2.1 degrees before runtime gaze adjustments.

The pelvis leads compression. The clavicles drop with loading and the
wrists trail the forearms by half a source sample. The foot reaches
12.6 units at contact and the stride still covers 200 units. Changes
to the arm, chin and bank springs use stick pressure and the pace ramp.
They do not change speed, turning authority or collision.

For a diagnostic build, run python3 scripts/cortex/check-stride.py.
The guest writes bends records with player actor -1 and states 5 for
locomotion and 0 for idle. The replay checks the first turn for the
head leading the chest, then measures each arm crossing neutral after
release. These values are spring offsets, before the final skin.
On the test route, head yaw peaked one tick before chest yaw and
the arms crossed neutral three and five ticks after release.

The retrained layout bound 478 functions and placed all 645 ordered
sections. The PSoXide release measured 23.67 FPS on the combat route,
25.85 during the exchange, 24.09 on sprint, 23.52 on rush and 23.18
on the turn. Remaining heap after the guard margin was 29,586 bytes.

## Starts, turns and braking

Drive uses the captured shoulder and forearm timing with a larger trailing
reach and higher forward hand. The rig now has an independent rotation
at the spine root, carried by hip joint 0 at cooked offset [0, 512, -347].
It affects joints 7 through 25. The legs stay on their distance clock.
The chest tips into the launch, carries speed into a stop and recovers
over several displayed frames. The neck counters most of that pitch.
Aim, lock and melee keep their authored torso pitch.

The outgoing forward gait samples the same normalized phase as the new
one. At release, its last fractional sample stays fixed while the body
settles into idle over seven simulation ticks. A dodge hands off over
six ticks. Control, invulnerability and attack timings remain motor-owned.

The Blender bake checks the hands against the torso and thighs both
on the source keys and at half steps. It also checks three representative
pitch and arm combinations for straight running. This does not cover
every turn, interrupt, compression error or collision response.

Run the three diagnostic scripts on the current Stride diagnostic disc.

```sh
python3 scripts/cortex/check-stride.py
python3 scripts/cortex/check-motion.py build/cortex-stride/crosscut-diag/Intake.cue
python3 scripts/cortex/check-articulation.py
```

The untrained transfer tape includes a side sprint, stop, L1 dash,
reversal and a second sprint. The profile reports two short windows
and the whole sequence. Use the longer sprint and combat routes to
judge general performance.

The seven-channel release bound all 479 profiled functions. After the
guard margin, heap headroom was 27,058 bytes. The short transfer measured
29.07 FPS. Longer routes measured 23.43 for combat, 23.64 for sprint,
23.30 for rush and 22.88 for turn. Sprint previously measured 24.09.

## Rotation and pose-copy cost

A hinge stores the two pivot coordinates in its rotation plane. The
union of active joint masks skips joints outside every moving group.
The low-word three-product rotation rounds only the final coordinates.
The full-angle engine test compares 4096 combinations to the original
four-product calculation. Distance timing and the masked firing layer
update the retained player pose in place before articulation.

Run `python3 scripts/cortex/check-stride.py baseline.log candidate.log`
on logs from identical diagnostic stride tapes. It ignores host timing
and requires equal ordered camera, stride, bend and transition samples.
The two builds matched on 938, 630, 948 and 24 samples respectively.
This compares simulation records. Presentation timing can still differ.

| PSoXide route | Seven channels | Compact planes |
| --- | ---: | ---: |
| Combat | 23.43 | 23.51 |
| Exchange within combat | 26.08 | 25.85 |
| Sprint | 23.64 | 23.87 |
| Rush | 23.30 | 23.40 |
| Turn | 22.88 | 22.95 |
| Transfer | 29.07 | 29.30 |

The retrained release bound 478 functions and placed 635 ordered sections.
Although the pose is smaller, the linked program grew by 4160 bytes.
The heap guard reported 22,898 bytes to spare after the safety margin.

## Mirror depth scheduling

The MIPS facet walker computes the average camera depth during the first
reflection UV division. The three SZ loads and the following integer work
leave the divider alone. Run `python3 scripts/cortex/check-facet-depth.py`
after linking Stride. It reads the instructions from Intake.exe using
Intake.map and tests the division by three for every hardware depth sum
and signed extremes. For a separate diagnostic build, enable
`CORTEX_VERIFY_REFLECTIONS=1` to compare UVs and depths per accepted
facet against the scalar path. Profile with this option off.

The shipping replay measured 23.56 FPS on combat, 26.08 in the exchange,
23.96 on sprint, 23.41 on rush, 23.00 on turn and 29.53 on transfer.
The combat route had 28 gaps of four refreshes or longer, down from 34.
All 57 distinct framebuffer hashes in the 120-refresh sprint comparison
matched the previous release. Presentation timing differed at 16 refreshes.
Remaining heap after the guard margin was 22,786 bytes.

## Ordered framebuffer comparison

Capture both releases with the same pad tape, stop poll and emulator.
Save run.csv and tick-NNNNNN.ppm at a screenshot interval of one in
each directory. Keep every frame from the requested poll onwards.

```sh
python3 scripts/cortex/check-stride-frames.py before --start 580 > before.sha
python3 scripts/cortex/check-stride-frames.py before.sha after --start 580
```

The check ignores consecutive holds of the same image. It fails on a
changed image, a reordered frame or an unexpected return to an earlier
image. Inspect the two reported ticks before attributing a mismatch to
geometry. A different presentation time can select a different pose.
Use check-stride.py separately to compare simulation records.

A trial that advanced wall projection by constant increments reduced
the instructions per call but increased long combat gaps from 28 to 32.
Three of 57 sprint presentations changed. The playable disc retains
the original projection and layout.

## Sprint contact poses

Drive now times the backswing to same-side foot contact. At keys 0 and
12 the wrist on that side must be at least 7 cm behind the hip and the
opposite wrist at least 40 cm ahead in rig space. The bake checks both
positions before runtime blending. The heel folds higher during flight.
Travel and Poise remain byte-identical. The cooked sprint occupies 2,348
bytes, four fewer than the previous clip.

The PSoXide replay measured 23.96 FPS for sprint and 23.56 for combat.
Turn had 17 gaps of four refreshes or more (previously 20), rush had 37
(previously 35). The sprint contact test covered 33 windows with median
drift of one world unit and peak drift of two.

## Rear sprint silhouette

At contact the trailing wrist now opens about 25.5 cm out from its own
shoulder in the rig's lateral axis, then returns within 6 cm seven samples
later. The bake checks this sweep on both arms alongside the fore-aft
contact test. The sprint clip grew from 2,348 to 2,464 bytes. The walk
clips are unchanged. The standard sprint replay measured zero median
drift and two units peak over 33 contact windows.

All five route averages matched the previous sprint build. Rush had
42 gaps of at least four refreshes, up from 37. The direct sprint into
the corner also pushed the camera close to Aletha when she hit the wall.

## Compact rotation decode

The SDK reads a size-zero rotation as one unaligned word and maps its
three ten-bit fields to signed Q12 components with a 2 KiB table. The
wider tracks keep the existing arithmetic. Both use the same omitted
component reconstruction, interpolation and matrix conversion. Run
`cargo test --manifest-path sdk/Cargo.toml -p psx-asset --lib` from the
SDK checkout. The compact rotation test sweeps all codes, omitted slots
and byte alignments against the variable-width decoder.

The unplaced combat profile averaged 415.0 instructions per joint decode
(previously 447.5), and sprint averaged 437.1 (previously 472.7). The
release with 652 placed sections has 19,954 bytes spare after the heap
margin, down 2,288 bytes. Use the new link layout with the new decoder.

| Route | Previous FPS | Current FPS | Previous gaps ≥4 | Current gaps ≥4 |
| --- | ---: | ---: | ---: | ---: |
| Combat | 23.48 | 23.73 | 32 | 28 |
| Sprint | 23.82 | 24.04 | 14 | 15 |
| Rush | 23.30 | 23.57 | 39 | 34 |
| Turn | 22.95 | 23.07 | 20 | 17 |
| Transfer | 29.30 | 29.53 | 0 | 0 |

The diagnostic runs agreed through tick 1117 on 937 camera samples,
630 stride samples, 947 bend samples and 24 transitions. Only the new
run included tick 1118. In a separate release corner capture 136 image
hashes matched in order across 162 previous and 163 current presentations.
The presentation schedules differ.

## Mirror scheduling experiment after compact rotations

The linked checker also rejects writes to HI/LO between either DIVU and
its MFLO. Packing the texture bounds and preparing U during the V divide
increased the second interval from 15 to 27 instructions. Even with the
joint cache flag removed, the retrained release averaged 23.67 FPS in
combat, 23.95 sprint, 23.52 rush, 23.02 turn and 29.30 transfer. Rush
had 37 gaps of four refreshes or more. Keep the prior shader and layout.

## Loaded sprint and scarf

Drive transfers the pelvis toward the stance leg before toe contact.
The shoulder on that side dips under load as the opposite arm comes
forward. The spine counters the pelvis so that the neck stays nearer the
travel line. On keys 2 and 14 the bake checks for a 12–21 degree shoulder
bank and 3.5–8 cm of lateral separation between the hip midpoint and neck.
The current export measures about 17 degrees and 4.9 cm on both sides.
The wrist follows the forearm by half a source sample. Flow and Poise
are unchanged. The cooked sprint is 2,404 bytes, down from 2,464.

The scarf used to receive sideways pressure in only one direction.
The fold now crosses behind the spine during a straight sprint. The
fixed-step test checks the tip on both sides of center at 50 and 60 Hz.
Use the runtime tests and the Gallery replay together. The test uses an
upright socket, and the in-game socket also follows the animated neck.

### Compare a rear sprint

Keep the original pad-poll input as tape.csv in each capture directory
alongside run.csv and tick-NNNNNN.ppm or lossless PNG files. Use two NTSC
captures from the same start with a 320×240 display. With Pillow 10.1+
and ffmpeg on PATH, choose a new output path and run

```sh
python3 scripts/cortex/compare-stride.py before after sprint.mp4 --start 450 --refreshes 144
```

The first pass shows both complete views at 60 refreshes per second.
The second crops the center of the chase view and holds each refresh
twice. Frame holds, including any stalls, remain visible. The clips
align on the first requested pad poll and then follow display time, so
two builds can show different phases later in the comparison.

The 639-section release has 19,954 bytes of heap headroom after the margin.
Sprint averaged 24.00 FPS, combat 23.73, rush 23.57, turn 23.10 and transfer
29.30. Combat gained one gap of at least four refreshes (29), and the
other four gap counts stayed level. Sprint toe drift measured one unit
median and two peak across 33 windows. The previous median was zero.
The changed scarf motion preserved all 630 stride, 938 camera, 948 bend
and 24 transfer samples compared with the same sprint using the old scarf.

## Stops, restarts and changes of direction

The motor stops on release. Aletha's outgoing sprint holds its final
fractional distance sample while the legs settle into idle over eleven
ticks. Walk still takes seven ticks. The shoulder over the supporting leg
carries through the stop and the spine rises. The signed turn response
decays over several displayed frames. Aiming and melee clear it.

After a full stop, round the previous cycle to the nearest of its two
contacts before adding the first step. If the same gait resumes during
the fade, keep the exact cycle instead. Reverse the mix using the last
sample's complementary weight. Releasing during the initial blend uses
the same rule. This preserves the part of the pose already on screen.

Run `python3 scripts/cortex/check-stride.py` on the diagnostic disc.
The 48-tick pause checks a full stop, the other leading foot and the
opposite shoulder response at the wall. The four-tick pause checks the
mixed toes and immediate translation on re-entry. With phase preservation
alone, the larger of the two relative toe changes along the travel axis
was 19 world units on that tick. Reversing the blend reduced it to three.
This measures a transient during re-entry separately from planted toe drift.

The diagnostic balance record contains simulation tick, cycle in Q12,
requested gait speed, spine pitch, retained turn and signed shoulder
offset. The last three use 4096 units per revolution. It is sparse and
only emitted during free movement or recovery. On the standard route
the previous build matched all 938 camera, 630 stride and 24 transfer
records. The additional restart routes exercise the changed behavior.

The reprofiled release places 653 sections and leaves 19,074 bytes
after the heap margin. Combat averaged 23.71 FPS, sprint 24.04, rush
23.57, turn 23.05 and transfer 29.53. Gaps of at least four refreshes
numbered 27, 13, 34, 17 and zero, respectively. Combat and sprint
had two fewer long gaps each than the preceding build.
