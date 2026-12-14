# Weigh House service galleries

Play the packaged Gallery disc with `make cortex-play`. This opens a window
using the normal per-game memory card and Recent discs entry. It leaves the
editor project and the guest build alone. The traversal frontend also accepts
`.tools/cortex/editor --windowed --play build/cortex-gallery/Intake.cue`.
Run `make cortex-editor` once if the installed launcher predates `--play`.
For a missing disc, run `make cortex-gallery-disc`.

Open the saved intro from the editor repository with the modified sibling PSoXide checkout available. The Cortex targets build against a temporary overlay and leave pinned components untouched.

```sh
make cortex-editor
CORTEX_OPAQUE_SHUTTERS=1 .tools/cortex/editor --editor --editor-project projects/cortex-gallery
```

The cortex-gallery MCP server opens the same project. Close or reload the desktop project after external edits. Running `make cortex-gallery` regenerates the saved scene and the freight, ladder and sluice textures from cortex-link and overwrites gallery edits. Save a separate copy before regenerating. Run `make cortex-gallery-disc` to cook current edits and write `build/cortex-gallery/Intake.cue` and its BIN. This uses the sibling SDK changes. The launcher built by `make cortex-editor` uses a persistent workspace under `.tools/cortex/play.*`. It cooks the open document, including unsaved edits, into its own generated directory. Its private Makefile uses the same guest sources and features as the gallery disc. Rebuild that launcher after changes to guest code. The ordinary pinned desktop build remains separate. Keep the workspace named by the launcher while using it.

The editor now pins SDK `11f00bc8fb93d548096a566fc4176cbfa82f1274`. Run `make bootstrap` after changing the pin. The `cortex-editor` build installs the matching MCP server alongside the traversal frontend. Restart existing MCP sessions after rebuilding. Both Cortex servers use that frontend for screenshots and playtests. The gallery server enables solid shutter culling. Remove its `CORTEX_OPAQUE_SHUTTERS` environment setting in `.mcp.json` when testing transparent doors.

## Editing the route

Select Press access or Return lift and edit the Logic kind in the inspector. One sector is 1,280 editor units here. Travel times use 60 Hz ticks.

* The west ladder starts at [8320, 3840, -10880]. It rises 2560 and exits 1280 west over 96 ticks. Use grid_ladder for another link. The two rails and eight rungs are separate planes. Move these with the link and keep both endpoints clear.
* The east lift starts at [19840, 3840, -10880]. It rises 2560 in 120 ticks. Use grid_lift to create the controller with a deck. Keep the deck aligned with the stops and leave a clear shaft. At the upper stop step east. Walking north drops to the floor. Stand beside the empty shaft at either stop and use Cross when CALL appears. The empty lift waits while a player occupies the shaft.
* Use the existing Door kind or grid_door for a sliding door. Use grid_lever for a switch. Check the opening, lock and slide direction against the surrounding geometry. The East Sluice opens upward. Cross at the first approach displays RELEASE FROM LOWER GALLERY. Follow the loop to the far side and press Cross to open the shortcut. The return trip is recorded in `docs/cortex/replays/sluice.csv`. The door uses a 128×128 four-bit texture with palette index zero reserved for transparency. Both frames use half-sector leaves from Rib Hall. Keep the central two sectors level with the slab and leave the sloping feet against the side walls.

## Returning through the shutter

The free camera can swing sideways near a closed door. Aiming and target lock keep their regular framing. Back into the shutter from the lower gallery and hold the stick through release. Check that Aletha stays visible, the stick direction stays fixed, and the camera returns to its original bearing once clear.

The East Sluice uses the box surface lattice at detail 4 with displacement set to zero. Keep the amount at zero to preserve the seal. Smaller faces keep the light strip aligned during the side view and reduce near-plane clipping.

## Closed door visibility

The gallery disc enables `opaque-shutters`. This assumes solid rectangular sliding doors with no holes or transparent windows. Use `CORTEX_OPAQUE_SHUTTERS=0 make cortex-gallery-disc` for glass, grates, eroded faces or shaped doors. The general traversal editor keeps this optimization off unless launched with `CORTEX_OPAQUE_SHUTTERS=1` after rebuilding the launcher.

The rendered slab and portal must overlap fully. The East Sluice ceiling meets the top of its slab at grid height 5632. A higher ceiling leaves a visible opening in the portal data. Movement restores the view from the first nonzero slide offset. The draw filter leaves streaming, collision and game logic alone.

Replay `replays/sluice-approach.csv` from spawn and compare pad polls 450 through 1037, including the refusal at the closed door. Replay `replays/sluice.csv` to verify the return shortcut and check the view through the raised door.

## Replay checks

Use replays/link.csv from the original checkpoint. For the side tests change only Aletha's initial translation in a separate copy and enable camera-pose-log in the diagnostic guest. Use replays/gallery.csv from the ladder foot and replays/gallery-east.csv from the lower lift stop. Both use Cross up, down and up again, then Square and a walk. The upper walk should keep world Y at 400 after landing. West finishes at X 435 and east at X 1313. The lower floor is Y 240.


Use replays/gallery-recall.csv at the lower lift stop to exercise raising, lowering, dropping, calling the empty deck and riding it again. Use replays/jump.csv from the checkpoint to jump through the first rib and over the bridge. The second Square press comes before landing to check for relaunch. The jump-sill tape continues straight into the observation window instead of turning, to check that the raised reveal blocks entry.

## Rib profiles and visibility

The source is the first seven rows of Rib hall in rib-room-h. The two complete bays retain their half-sector flanges, sloping feet, UV assignments and wash light positions. The bridge repeats the five-sector clear section over the crest. The two Weigh House crowns double the source width and height. The original camera and lock profile remain in the saved scene.

The cook with PSXED_GRID_LOD_FAR=4 merges eligible distant floors. All three rooms fit the resident pool. Use the separate panel experiment below when testing distant pictures. The sealed-interiors guest feature limits distant geometry to the view through end portals. Use this only for enclosed architecture with solid side walls. Never use the clipped view for outdoor vistas.

For camera checks, stand under a rib, face diagonally through the next one and look back at the last bend. At the bridge crest the Weigh House floor should already be visible through the lower opening. The room beyond the bridge used to vanish until it was within twelve sectors.

The saved gallery disc with distant floor merging uses 214 KiB for rooms. On the emulator, polls 450–2049 averaged 14.5 fps on both the walking and jumping tapes. Both reach the Weigh House. Keep the original camera profile for comparisons. Verify the opening turn at normal speed and view the enemy against the cyan slot before judging the new palettes.

## Repeatable profiling

Use `CORTEX_ROUTE=crosscut make cortex-profile` to profile the bridge, both ramps and the return through the lower passage. The full tape runs for 3,250 controller polls. The report skips the first 450 polls and splits the rest into four equal intervals. Use `CORTEX_ROUTE=crosscut bash scripts/cortex/profile.sh` to repeat the capture against the same build. Compare matching routes. The Crosscut and jump tapes spend different amounts of time in the open hall.

Inspect the tread near screenshot ticks 1410 and 1470. The span uses the Weigh House deck material on top. Its UVs follow the local width and length, with one shared collision slab under the visible panels. Keep the lamps above the deck separate from the three lights in the passage below.

Run `make cortex-profile` in the editor root to build the saved gallery with its link map, then replay `docs/cortex/replays/jump.csv` on the headless emulator. To repeat the replay against the last build, run `bash scripts/cortex/profile.sh`. Each run creates a fresh directory under `build/cortex-gallery` containing the tape, map, hashes, log, screenshots, raw samples, timing rows and `summary.txt`. Keep the BIN, CUE and map from the same build together.

The four intervals cover controller polls 450 through 2049. FPS@60 normalizes display changes to 60 ticks per second for comparison with previous measurements. FPS@bus uses actual emulator bus cycles at 33,868,800 Hz. I-stall reports the share spent waiting for instruction cache refills. Function shares are sampled instruction counts. Only complete 100-tick windows contribute to each share. Review the screenshots to check that the level actually loaded and the route still reaches the same locations.

The Graphite replay with continuous sight lines reached 390 display changes in 1600 ticks (14.45 FPS by bus cycles). Polls 850 through 1249 reached 11.00 FPS. A successful build alone does not establish 30 FPS.

### Indoor far-panel experiment

Use `CORTEX_PANELS=1 make cortex-profile` to build a separate copy in `build/cortex-gallery/panels`. This leaves the saved project and the ordinary disc intact. The experiment bakes at a four-sector spacing. It uses the memory normally reserved for floor merges. The linked image with both features exceeded the heap budget. Compare whole configurations when assessing frame rate.

A sealed level with the sky off reserves six contiguous VRAM pages for its primary picture atlas. The previous loader waited for an absent cube sky before it began counting down the timeout. When every room fits in memory, the renderer uses the portal walk's visible rooms to mask their own panels. Mixed tiles sit at the back of the ordering table. Check the cyan slot at the far end of the bridge around route tick 1500. It should retain its thin horizontal lines as the camera approaches.

Keep merged floors as the playable default. These three rooms all fit in memory. The panel experiment exercises picture streaming and visibility, but cannot validate room eviction or the full progression to the monolith.

### Range study

Use these commands from the editor checkout. Each diagnostic writes its own disc and timeline under build/cortex-gallery/range. The second uses the panels subdirectory.

~~~sh
CORTEX_RANGE=1 CORTEX_ROUTE=exchange make cortex-profile
CORTEX_RANGE=1 CORTEX_PANELS=1 CORTEX_ROUTE=exchange make cortex-profile
~~~

The first measures how much time is spent beyond the authored draw_far setting. In this mode the guest also uses that setting as view depth in sectors. Zero keeps the unbounded view. Selection clips row spans conservatively before testing cells. Free planes, merged blocks crossing the boundary and actors can still draw beyond it. Expect open ends at long sightlines.

The second includes the camera room in the panel bake. Picture coverage starts at seven sectors for a 12-sector range and four-sector spacing. The guest keeps speed optimization for the engine and builds the game crate for size to fit the extra streaming buffers. Compare these as whole configurations. The ordinary panel bake still excludes rooms drawn in full.

| Configuration | Crosscut FPS | Exchange FPS | Longest Exchange gap in VBlanks |
| --- | ---: | ---: | ---: |
| Full view, plain link | 18.87 | 16.78 | 7 |
| Range only, plain link | 21.35 | 18.54 | 6 |
| Range with streamed panels, size-optimized guest | 15.80 | 13.51 | 47 |
| Full view, placed build before split tile merging | 19.25 | 17.15 | 7 |

Inspect Exchange at ticks 1470 and 1650 for the seam between the bridge and distant hall. The panel version distorts the ribs. From ticks 2100 through 2199, CD audio pause and stop polling accounted for 42.96% of instruction samples in that version. Keep both studies out of the playable gallery. The full-view placed build measured 19.96 FPS on Threshold.

### Crosscut

From the entrance turn west, cross the raised central bridge north and follow the east ramp down from the far landing. Turn west between the blue lights near the bottom. The passage runs under the bridge. The west ramp climbs back to the entry apron. The East Sluice remains closed on this route.

Run `make cortex-crosscut-check` to replay `docs/cortex/replays/crosscut.csv` with pose logging. The diagnostic disc stays in `build/cortex-gallery/crosscut-diag`. The check requires the bridge crossing near engine Y 310, the lower crossing near Y 15, both ramps and a return to the entrance in order. It also rejects vertical jumps over three units per simulation tick. This replay holds the original camera bearing to check lateral travel and camera clearance.

The deck and curbs are three editable span meshes in Counterflow 4–26. The upper tread connects grid Y 3840 to 4096, with a 512-unit underside. The lower floor sits at 192 and meets both lane slopes at the edges. Edit those heights together. The high ends of the bridge sit on solid abutments. They close the old isolated depressions at the tops of the ramps.

### Bridge visibility

The outer walkways stay at x 2–4 and 16–18. A sealed room may skip a cell only when the projected shadow of solid columns covers the full cell, including its two-unit safety margin. Any occupied subcell breaks a solid run. The camera and authored rib profile are unchanged. Use the centre route and both lower lanes when checking changes to the support spacing.

## Lift and ladder surfaces

The gallery generator writes the 128×128 pressure plate in freight.psxt and the 128×16 edge strip in skirt.psxt. In grid_lift set `material` to `Freight tread` and `side_material` to `Freight skirt`. The strip wraps the four vertical faces. Leaving it out keeps the original single material behaviour. The ladder uses two separate 64×64 grid tiles for its vertical rails and horizontal rungs. Keep each plane on Stretch so its socket accents land at the ends.

Use the two side replays above with camera pose logging. The ladder dismount itself still reaches X 440. Facing west during the climb means the subsequent turn north now finishes at X 435, Z −755. For each log, check that the full ascent, descent and repeat ascent keep the camera focused and that the walk after jumping stays on the upper floor.

```sh
rustc --edition 2021 scripts/cortex/traversal-check.rs -o build/traversal-check
build/traversal-check ladder "$WEST_LOG"
build/traversal-check lift "$EAST_LOG"
```

## Broken crown prototype

From the Weigh House entrance, switch to Zenith with Triangle. Hold L2 and look up and right at the fragment over the east walk. Press R2 when the latch brackets close. Circle releases Aletha onto the walkway. The lift still runs independently.

After building the diagnostic disc with `CORTEX_CROSSCUT_CHECK=1 make cortex-gallery-disc`, run `bash scripts/cortex/crosscut.sh crown`. This replays `docs/cortex/replays/crown.csv` for 2340 polls and checks the launch, sustained perch and landing. The check expects a resting height of 400 on the walkway. Run `bash scripts/cortex/crosscut.sh crosscut` on the same disc to check all eight crossings and underpass camera clearance.

The gallery uses `PSXED_GRID_LOD_FAR=4`, `PSXED_GRID_LOD_MIN_TILES=2` and `PSXED_GRID_LOD_JOIN=1`. The last switch lets split decks and ceilings compete with floor rectangles for the same number of distant quads. Set it to zero when building the disc to compare the original floor merges. The normal SDK cook keeps its previous behavior.

The cook accepts complete planar tiles on a half-sector lattice. It rejects missing pieces, changes in material, mismatched samples along shared edges, and deviations above one texel or 24 light units per channel. The near geometry and collision stay in place. The three rooms still occupy 105 pages (210 KiB).

| Room | Distant quads | Faces replaced before | Faces replaced now |
| --- | ---: | ---: | ---: |
| Intake | 4 | 10 | 16 |
| Central crossing | 59 | 118 | 178 |
| Weigh House | 17 | 46 | 58 |

On the placed release, Crosscut measured 19.36 FPS, Exchange 17.25 and Threshold 20.05. The longest interval on each route was seven VBlanks. During Exchange polls 965–1479, the GPU command log recorded 794.6 textured triangles and quads per display flip, down from 824.0. This includes the actors and scenery. Check the distant door and rib lights at ticks 1140, 1470, 1650 and 1860. The renderer can still introduce small changes in shading or texture interpolation as a block changes detail.

### Crosscut performance

The same emulator input tape runs for 3250 polls. The figures below use frame flips per emulated bus time over polls 450 through 3249. These are emulator measurements. The two omission experiments are diagnostics only.

| Build | Overall FPS | Second quarter FPS |
| --- | ---: | ---: |
| Full view with passage follow | 13.82 | 11.31 |
| Row clipping | 13.89 | 11.43 |
| Six-row limit with visible holes | 17.55 | 14.08 |
| Room drawing disabled | 23.73 | 19.34 |
| Crown prototype with revised wall bands and compact LOD | 12.90 | 10.18 |

The following runs share the revised wall bands, screen cache and camera. The control omits the hook node in a temporary project copy. Every other run keeps the playable grapple.

| Build | Overall FPS | Second quarter FPS |
| --- | ---: | ---: |
| Two-tile merges, control without hook | 14.01 | 11.62 |
| Four-tile merges, original arch draw | 12.85 | 10.18 |
| Two-tile merges, original arch draw | 12.82 | 10.28 |
| Two-tile merges and arch doorway culling | 13.31 | 10.87 |
| Doorway culling and distant arch silhouette | 13.42 | 10.87 |
| Separate bounds for crown and contact slab | 13.55 | 11.20 |

The largest new instruction costs were drawing arch stones, projecting their triangles and submitting Gouraud packets. All three rooms are resident, so this run does not measure CD streaming under pressure. Use `CORTEX_ROUTE=crosscut bash scripts/cortex/profile.sh` on the release disc. The report writes all symbol counts to `samples.tsv` next to the console summary.

### Collision and scarf replay

The next release kept the level, camera cadence and grapple from the 13.55 FPS run. Each row adds one change and represents one emulator run.

| Change | Overall FPS | Second quarter FPS |
| --- | ---: | ---: |
| Reject disjoint prop boxes before point intersection | 13.87 | 11.55 |
| Skip endpoint scans for rays clear of free planes in a fully resident world | 14.12 | 11.72 |
| Simplify cloth distance arithmetic and skip pinned particles | 14.12 | 11.79 |

The three main scarf routines fell from 54,131 to 46,813 instruction samples over the same tick windows. Both builds presented 667 frames in the measurement window.

The diagnostic runner stores the tape and pose records in its printed output directory. To check a new build against a previous run, pass that directory as the second argument, for example `bash scripts/cortex/crosscut.sh crown "$PREVIOUS_CROWN_RUN"`. This compares the input and every recorded pose before running the route checks. The release comparison matched 3,062 Crosscut poses and 2,151 crown poses. Use a separate `bash scripts/cortex/crosscut.sh exchange` run for melee and ranged event order.

### Crown 4 visibility and frame budget

A sealed room beyond the next room can be skipped when every facing entrance misses all exit cones of the camera room. Adjacent rooms retain their existing doorway projection. For an opaque shutter, the renderer also removes fully covered trailing portal panels while another opening remains on that wall. This benefits the two aisles in Intake. A partially open door, a camera in the slab or a panel in the middle of the list keeps the conservative draw. No change to residency, fog, camera distance or art.

Crosscut release, emulator bus time, one run per variant over controller polls 450 through 3249. All three rooms stayed resident. The two omission tests were temporary builds for isolating cost. Their gains cannot be added.

| Build | Overall FPS | First quarter | Second quarter | Third quarter | Fourth quarter |
| --- | ---: | ---: | ---: | ---: | ---: |
| Crown 3 | 14.12 | 14.29 | 11.79 | 18.10 | 12.30 |
| Distant entrance check alone | 14.23 | 14.65 | 11.79 | 18.10 | 12.37 |
| Entrance check with room list cleared before draw | 23.21 | 25.58 | 18.97 | 26.77 | 21.51 |
| Entrance check with player lighting filtered out to skip player draw | 19.50 | 18.95 | 15.95 | 26.81 | 16.29 |
| Crown 4 with shutter filtering and all draws enabled | 14.65 | 16.24 | 11.86 | 18.15 | 12.35 |

At diagnostic tick 248, selected cells fell from 368 to 109, projected vertices from 1786 to 690 and grid packets from 514 to 270. Crosscut and Crown matched the Crown 3 pose logs exactly over 3062 and 2151 records respectively. The eight crossings and the east walk grapple landing passed. The linked release retained 31130 bytes beyond the heap margin.

The second quarter still takes about 84 ms per presented frame. Profile that interval separately for the next experiment. Isolate character projection, facet shading and fixed updates before reducing any authored detail.

### Crown 5 collision summaries and pacing

The editor now calls `summarize_leaves` when cooking a mixed-size collision tree. The bridge gained 214 flat-floor and 244 flat-ceiling flags across its 460 records. The game can read those elevations directly. Slopes and split surfaces retain their original tests. The regular 3 by 3 neighbourhood shortcut remains disabled on tree records. Rebuild the editor or disc to recook the room pack.

| Crosscut release | FPS at bus speed | Second quarter FPS | Intervals within two VBlanks | Median VBlanks | 95th percentile | Longest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Crown 4 | 14.65 | 11.86 | 58 / 691 | 4 | 6 | 11 |
| Crown 5 | 15.39 | 12.42 | 86 / 726 | 3 | 6 | 9 |

Each row represents one emulator run over polls 450 through 3249. The profiler counts complete gaps between display flips. Quarter counts exclude intervals crossing the boundary. The total includes them. The last section of the profile shows the instruction samples from the complete 100-tick window with the fewest flips. Use the starting poll and screenshots to check what happened. Windows can shift across builds. For Crown 5, ticks 1600 through 1699 had 14 flips. The long gaps continue during the turn onto the east walk. Two VBlanks is the nominal NTSC 30 fps budget.

Temporary experiments on Crown 4 measured 15.29 fps with fixed reflection coordinates, 14.67 with a dedicated 128 by 128 polished material path, and 14.55 with a tighter ray search over subdivided cells. A further experiment on Crown 5 rejected clear columns before clipping and reached 15.30. All four experiments were removed. The shipped disc retains the full mirror shader and the original traversal code.

The diagnostic Crosscut and Crown tapes matched all 3062 and 2151 pose records from Crown 4. All eight crossings, grapple hold and landing, and combat exchange passed. The release retained 31130 bytes after the heap margin.

### Crown 6 prop visibility

The renderer now rejects offscreen props before checking up to seven sight lines per object. The view uses the same axis remap as the room pass. Sealed rooms can also reject boxes entirely behind end walls. Doors and lifts use their live collision boxes. Open doors skip the draw. Breakable boxes retain their existing checks because debris can travel beyond the original bounds. The camera test covers both authored and floor-adjusted beacon heights. Prompt visibility and gameplay line of sight are unchanged.

| Crosscut release | FPS at bus speed | Bridge quarter | At most two VBlanks | 95th percentile | Longest |
| --- | ---: | ---: | ---: | ---: | ---: |
| Crown 5 | 15.39 | 12.42 | 86 / 726 | 6 | 9 |
| Crown 6 | 18.91 | 17.05 | 330 / 892 | 5 | 7 |

One emulator run per row over polls 450 through 3249. At ticks 1600 through 1699, the approach to the north landing went from 14 to 20 flips. Samples in functions whose names contain `psx_grid::collision` fell from 272957 to 168268 over the same complete sampling windows. The release retained 28954 bytes beyond the heap margin.

Omitting enemy body draws on Crown 5 gave 15.39 fps overall. Bypassing every prop visibility ray gave 19.36. A first camera test reached 19.48 but incorrectly hid the shutter and beacon at tick 420. Discard that result. Check the entrance at tick 420 and the enemy at tick 1680 in addition to running the four-direction unit test.

The diagnostic crossing and grapple replays matched Crown 5 over 3062 and 2151 poses. All eight crossings, 52 frames of active merges between the bridge and north landing, grapple hold and east walk landing, and the expected melee, shot interrupt and return to melee passed. The host suites passed 448 engine, 516 game runtime, 192 grid and 194 playtest tests.

## Spillway frames and stance cues

The two inclined passages use half-sector sections from Rib Hall. The lit flanges face down the grade. The central tread is two sectors wide. Edit West return rib and East descent rib to adjust the two cold pools. The Crosscut replay passes the first frame around route tick 2040 and looks back through the second at 2880.

The stance emblem folds down during exploration. Amber wings mark Horizon and a cyan chevron marks Zenith. The emblem changes with the weapon, even while the bars are moving. A hollow crystal means the return swap is locked. It flashes white as soon as the cooldown ends, including early recovery from a hit or parry. The exchange replay shows the first swap around tick 2270 and the white flash near 2370. Compare by controller poll if a build changes loading time.

## Inside the gauge

Walk past the opponent toward the horizontal cyan light. Turn left inside the recess and climb behind the wall. Turn left again at the upper landing to reach the top of the west ladder. The route stays open in both directions. The lift and grapple still lead to the east gallery.

Edit `gauge_walk` in the gallery generator. It checks six locations from both ends before saving. On a diagnostic disc run `bash scripts/cortex/crosscut.sh threshold` to test the controller route through all six locations, including continuity of movement and missing or overflowing draws from the court onward.

## Reviewing frame pacing against gameplay

Crosscut now checks camera clearance through the first lateral turn and continues recording after the eighth crossing. Keep holding back to the wall at the end of the tape. The camera needs room to look along the wall and hold its chosen shoulder when Aletha stops. The regression check expects at least 30 samples there. The first turn and the return stop both measured 208 runtime units of camera distance on the revised replay. The earlier camera fell to 88 at the turn and 17 at the stop.

For new corners, use the MCP playtest route with `track_player` enabled. Find the reported player coordinates in the editor and inspect the frames around the collision. The reported interval covers the obstruction. The camera can still be easing out on subsequent frames. Use the release disc for performance measurements.

The Cortex profiler writes a standalone timeline.html beside summary.txt when the replay has 320×240 captures at 30-tick intervals. Each column corresponds to a complete 100-tick sample window. Click a column or use the arrow keys to inspect the nearest capture to its midpoint. The page opens at the lowest measured display rate.

Compare the same controller polls on successive builds. Changes in loading time can shift the tick numbers. The category bars group samples by symbol name. Inlined work is attributed to the containing function. Use samples.tsv for individual functions and the text report for whole-route frame pacing.

## Gallery code placement

The solid-shutter release uses the project's link-order.layout. The profile combines Crosscut and Exchange instruction counts. Threshold covers the climb and was kept out of training. The diagnostic and transparent-door variants default to plain placement because they compile different code.

To measure the current disc without rebuilding, run the following from the editor checkout. Set CORTEX_DISC_DIR to compare a saved directory containing Intake.bin, Intake.cue and Intake.map. Use the same emulator executable for all runs and compare inputs.sha256 for the controller tape and emulator.

~~~sh
for route in crosscut exchange threshold; do
    CORTEX_ROUTE=$route bash scripts/cortex/profile.sh
done
~~~

On SDK 9593b2a1 the plain and placed builds measured the following full-route rates, excluding the first 450 controller polls. On-time intervals span at most two VBlanks.

| Route | Plain FPS | Placed FPS | Plain on time | Placed on time |
| --- | ---: | ---: | ---: | ---: |
| Crosscut | 18.66 | 19.00 | 34.55% | 37.17% |
| Exchange | 16.73 | 17.01 | 16.03% | 17.12% |
| Threshold | 19.39 | 19.69 | 41.28% | 43.16% |

The reflection build batches reflection packets and schedules UV unpacking during the GTE area test. With the same emulator and tapes, its full-route results were as follows.

| Route | Plain FPS | Placed FPS | Plain on time | Placed on time |
| --- | ---: | ---: | ---: | ---: |
| Crosscut | 18.80 | 19.18 | 35.63% | 38.56% |
| Exchange | 16.82 | 16.96 | 16.30% | 17.18% |
| Threshold | 19.49 | 19.93 | 41.75% | 44.97% |

Compared with the previous placed build, Crosscut improved in all four quarters. The last quarter of Exchange fell from 18.04 to 17.65 FPS. The last quarter of Threshold rose from 27.33 to 27.83 FPS. The longest gap on every route grew from seven to eight VBlanks. Check these gaps again before promoting the candidate. All three routes remain below the 30 FPS target.

The corner queue build schedules corner index loads and address calculations in the MIPS delay slots while preserving vertex order. On the plain Exchange replay, selection took 20,597,782 instructions, down from 23,275,950. This counts the whole selection routine from tick 610 onward. Both builds use the same level and material data.

| Route | Plain FPS | Placed FPS | Plain on time | Placed on time |
| --- | ---: | ---: | ---: | ---: |
| Crosscut | 18.83 | 19.28 | 36.04% | 38.94% |
| Exchange | 16.87 | 17.16 | 16.58% | 17.82% |
| Threshold | 19.58 | 20.00 | 42.70% | 45.39% |

The longest gap is back to seven VBlanks on every placed route. The last quarter of Exchange reaches 18.07 FPS. Its two middle quarters still have zero intervals within the two-VBlank target. The climb ends at 27.93 FPS, with a small regression from 17.24 to 17.17 FPS in the preceding quarter.

To refresh after changing guest code, build a plain release and collect counts from the first playable section onward. The script copies the input disc, executable, map and tapes before replay. It prints the directory containing the candidate.

~~~sh
PSOXIDE_GUEST_LAYOUT=off make cortex-gallery-disc
cargo build --locked --release -p psoxide-pgo --bin psoxide-pgo
bash scripts/cortex/train-layout.sh
CORTEX_ROUTE=threshold bash scripts/cortex/profile.sh
~~~

Training records Crosscut and Exchange timing, screenshots and instruction counts together. The two logs in the training directory give the replay directories containing summary.txt and timeline.html. Run Threshold separately as shown above to keep its counts out of the layout. Keep all three plain reports before building the candidate. Set CANDIDATE to the absolute path of the resulting link-order.layout. Run the three profiles again after the build. Check the late fight and the west turn in the timelines as well as the overall numbers.

~~~sh
PSOXIDE_GUEST_LAYOUT="$CANDIDATE" PSOXIDE_GUEST_LAYOUT_REQUIRED=1 make cortex-gallery-disc
~~~

Copy the candidate to projects/cortex-gallery/link-order.layout only after the comparison. Use PSOXIDE_GUEST_LAYOUT_REQUIRED=1 for verification so a stale profile fails visibly.

## Crown grapple replay

Run `CORTEX_ROUTE=crown make cortex-profile` to replay the arch approach, capture, release and landing from spawn. The tape ends at 2340 polls. Crown saves an image every six display ticks to catch the brief selection before R2. Inspect ticks 2136, 2160, 2190 and 2370 on the placed gallery build. Capture ticks can shift with loading time.

Triangle switches to Zenith. Hold L2 and aim at the broken arch. White brackets indicate a clear path. The small R2 HOOK prompt beneath it indicates launch readiness. Press R2 to travel, then Circle to release over the walk. The prompt uses the existing text atlas and `ui.prompt.hook` translation key. It disappears with selection on launch.

The reference emulator measured 17.58 FPS before the cue and 17.54 FPS with it over polls 450–2339. Both had a 13-VBlank gap while aiming at the fragment. This short stall needs separate investigation from the sustained slower approach across the bridge.

### Crown clearance and frame pacing

The guest now shares the resident grid trace memo across repeated perch sweeps. Actor cylinders and prop bounds stay outside the memo. Grapple selection and flight use traversal_clear to check the portion of each rising or falling segment at obstacle height. Ground motor step rules are unchanged.

On the reference emulator the longest interval ending in polls 1960–1995 fell from 13 to 5 VBlanks. Crown averaged 17.64 FPS, with its longest interval now 8 VBlanks at polls 1524–1537. Exchange averaged 17.23 FPS. The profiler prints the first longest interval in display ticks and pad polls. Verify the prompt, tether and upper walk at capture ticks 2136, 2190 and 2370. The grid test repeated_perch_sweep_rechecks_a_moving_door exercises the same world query with changed dynamic blockers.

## Weigh House entrance and room costs

The north landing now frames the Weigh House through three sectors at world X 9–11, Z 4. Keep the walking surface level and match the landing ceiling to the adjacent room at Z 3. The Weigh House floor is 3072 grid units higher in world space. The editor generator in `gallery.rs` sets both ceiling profiles and removes the old open edge on the east jamb in both rooms. Leaving that edge open exposes a thin view through the wall.

Run `make cortex-crosscut-check` for a breakdown by room. For an existing diagnostic disc use `CORTEX_DISC_DIR=/path/to/crosscut-diag bash scripts/cortex/crosscut.sh crosscut`. Each grid-room record counts one room in one render attempt. The report drops abandoned attempts and compares the packet sum with the committed room draw. The approach runs from entry to bridge crest. The crossing runs from crest to north landing. Room 0 is the intake, 1 is the bridge, 2 is the Weigh House. Counts include zero contributions on frames when a room is hidden.

| Measurement | Original | New |
| --- | ---: | ---: |
| Weigh House packets per approach frame | 266.1 | 177.2 |
| Weigh House packets per crossing frame | 346.4 | 301.9 |
| Exchange polls 965–1479, FPS | 13.85 | 14.97 |
| Exchange full sample, FPS | 17.23 | 17.62 |
| Crown full sample, FPS | 17.64 | 18.08 |

Packet counts come from diagnostic runs. Frame rates come from separate placed releases on the reference emulator. All 3064 Crosscut pose records matched. Crown held and released at the east walk, and Exchange completed both swaps and the shot interrupt. The closed sides of the new opening are easiest to inspect around capture ticks 1560–1710. The original side bays beneath the bridge remain open.

### Screen bounds experiment

Projecting the opening into screen coordinates and reusing the four vertex outcodes saved packets after projection. Weigh House packets averaged 142.2 on approach and 268.0 on the crossing. Vertices projected on approach stayed around 510. With the same camera tape, all 3064 pose records matched. Four held views of the bridge showed the same level geometry.

| Placed release | Crosscut FPS | Exchange FPS | Crown FPS |
| --- | ---: | ---: | ---: |
| Three-sector entrance | 20.46 | 17.62 | 18.08 |
| Extra screen bounds | 20.44 | 17.61 | 18.07 |

The screen bounds build used a fresh link profile trained on Crosscut and Exchange. The longest Crosscut interval rose from six to seven VBlanks. The sample is too close to establish a consistent speed difference. The gallery keeps the original outcodes. The next optimization should avoid queuing and projecting hidden vertices in the first place.

### Upper wall trial

The cooker marked 152 trailing Weigh House faces above three fifths of the room height. Projecting the doorway lintel before vertex selection reduced approach vertices from 509.4 to 396.3. All 3064 Crosscut poses matched. Exchange bridge speed rose from 14.97 to 15.11 FPS, but whole-route Crosscut, Exchange and Crown fell to 20.31, 17.41 and 17.94 FPS. The shipped renderer retains the existing cell format and selection.

### Crown relay

The east gallery has a second checkpoint at [21120, 6400, -13440]. The Crown relay entity and its Checkpoint child are editable. Keep its 800-unit activation radius on the fixed walk clear of the lift. Keep the stable ID `weigh_house_crown` across renames. Grappling and riding the lift both lead to this gallery. Resting is optional and stores the actual standing position. The game skips checkpoint selection during hook travel and while airborne.

Run `CORTEX_ROUTE=relay make cortex-profile` after building the gallery disc. It extends Crown with Cross at polls 2340–2349 to rest and 2590–2599 to dismiss the dialog. It runs through poll 2979 and captures the stereo mix in relay.wav. Check the captures for TETHER in flight, REST after landing, then the east gallery sync message.

A separate diagnostic run dismissed the message, moved from [1339, 400, -812] to [1284, 400, -755] in game units and triggered the death countdown. The hazard respawn returned to [1339, 400, -812]. The diagnostic trigger is absent from release builds. This exercises in-session respawn only.

### Background checkpoint saves

The gallery disc and traversal editor enable background-card-write. The SDK overlay supplies the matching psx-mc job. A checkpoint starts the save immediately, even with the message open. SAVING stays visible during directory probing, writing and verification. Each step reads or writes at most one card frame. The writer checks the bytes after each commit wait before sending the next frame. Failure leaves the session checkpoint active and progress dirty for retry. SAVE FAILED appeared with both slots empty. Returning to the title still uses the synchronous save boundary.

The relay profile creates a private relay.mcd inside the replay directory. It checks the active directory entry, save checksum, Crown ID and exact landing. The maximum interval ending in polls 2340–2589 must stay within eight VBlanks. From dismissal to the end of the replay the limit is six. Both measurements include the interval straddling the button press. The gameplay target remains two.

On the reference emulator, the maximum during rest fell from 66 to 6 VBlanks. A fresh card matched the previous synchronous save byte for byte. The release heap guard reports 18,622 bytes spare after its margin. Crosscut measured 20.43 FPS, Exchange 17.53, Crown 17.88 and the extended Crown route with rest 18.58.

### Combat music fade

On the earlier build the display interval from tick 2797 to 2809 took 12 VBlanks. The leading samples in ticks 2798–2807 were XA look_pause and poll_stopping. The pause also occurred with both card slots empty.

At zero volume the music player now sends Pause and keeps the audio lease. Subsequent updates poll for completion even while the requested cue is silent. A new cue waits for the previous Pause to complete. A data reader that needs the drive immediately still finishes the pause synchronously and takes the lease. The faded song stays stopped.

The reference emulator measured a maximum of three VBlanks after dismissal, down from twelve. The checkpoint interval remained six. The save matched the prior disc byte for byte. Both stereo mixes reached silence by second 48. Crosscut ran at 20.25 FPS and Exchange at 17.38, down from 20.43 and 17.53 respectively. The fade addresses a discrete stall. The sustained frame budget remains open.

## The Cleft

At the court, take the north opening instead of turning west for the ladder gallery. Follow the sloping blue deck through the split stone to the factory overlook. Return up the same incline. The ledge ends here. The factory silhouette uses four 64×64 tiles on background planes. The descent, ribs and split use editable sectors. All four rooms fit in the resident pool, so this route tests visibility and traversal without a streaming handoff.

The study shares gallery assets and the save identity. Use a separate memory card for testing. Its animation track budget is 28 units versus 16 in the gallery to fit the fourth room. Source clips are unchanged. Running `make cortex-cleft` replaces the study scene and five generated textures from the saved three-room gallery. Preserve manual edits before regenerating.

```sh
CORTEX_OPAQUE_SHUTTERS=1 .tools/cortex/editor --editor --editor-project projects/cortex-cleft
CORTEX_CLEFT=1 PSOXIDE_GUEST_LAYOUT_REQUIRED=1 CORTEX_ROUTE=cleft make cortex-profile
CORTEX_CLEFT=1 CORTEX_CROSSCUT_CHECK=1 make cortex-gallery-disc
CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh cleft
CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh threshold
```

The profile target builds the playable disc under `build/cortex-gallery/cleft`. The diagnostic target writes a separate disc under `cleft/crosscut-diag`. Both route checks require continuous movement, a camera arm of at least 200 units and complete grid draws after reaching the court.

### Cleft visibility and ordering depth

The 1100–1749 poll interval is the long bridge sightline. The enemy only comes into view toward the end. In the diagnostic Cleft run before pose tick 1250, room 3 accounted for 13,277 projected vertices across 85 room attempts and emitted zero packets. Testing the nearest point of the room against the ordering table before drawing reduced that to 158 vertices in one attempt, still with zero packets. Counts include redraw attempts.

The table has 2048 slots. A triangle at GTE depth 8200 still reaches slot 2047 because AVSZ3 uses 341. The camera-relative test allows that depth, an extra depth unit for translation, and two units of expansion on every box face. It keeps the normal frustum test for extreme coordinates. It changes neither residency nor room activation.

| Release, unplaced, reference emulator | Bridge FPS | Overall FPS | Longest interval (VBlanks) |
| --- | ---: | ---: | ---: |
| Original Cleft | 13.11 | 20.16 | 7 |
| 12-sector depth fade study | 15.87 | 21.34 | 6 |
| Fade plus room range test | 16.94 | 22.06 | 5 |
| Full view with ordering depth test | 13.48 | 20.50 | 7 |

These are single runs using bus time. Code placement also affects the measurements. The two temporary fade builds obscured the approach and revealed an enemy against a black background. Keep the full view. The Cleft and Threshold diagnostic tapes matched all 2866 and 2426 camera pose records respectively. The main route still needs substantial work to reach two VBlanks per frame.

### North seal

The Cleft study now uses the original sluice material for a second sliding pressure door. On the bridge, walk toward the cyan line. The panel rises automatically to reveal the Weigh House and the split beyond it. The door stays open for backtracking during this run. It resets on a fresh load.

The scene contains three editable nodes. The North seal panel spans the three portal sections at world Z 320. North seal moves it 3520 editor units up in 42 simulation ticks. North approach is a one-shot trigger on both sides. Keep the trigger wide enough for either approach and the panel fully opaque across the opening. The renderer selects a closed slab ahead of the camera before considering one behind it. A moving slab immediately stops hiding rooms.

Rebuild with `make cortex-editor` and launch directly with `--editor-project projects/cortex-cleft`. The launcher and Cleft disc target set `PSXED_GRID_LOD_PERCENT=70`. If starting the editor on another project, set that variable and `CORTEX_OPAQUE_SHUTTERS=1` before launch to preview Cleft. The percentage limits the per-room number of replacement quads when joining tiles. Highest savings come first. The bridge retains 39 replacements for 118 original faces. Two 2 KiB pages are recovered across the level. The source surfaces and animation budget are unchanged from the first Cleft study.

The reference emulator measured 16.05 FPS across bridge polls 1100–1749 and 20.95 FPS overall using the same unplaced release settings as the previous table. The longest display interval rose to eight VBlanks during opening. The Cleft check verifies no Weigh House or Cleft draws on the closed approach, a visible court before crossing and continuous traversal. A separate out-and-back run turned around inside the court at Z −25 and returned past the trigger to Z 604.

### Lift textures and the North Seal reveal

The first view through the rising pressure door exposed the freight lift. The old diagnostic trace first resolved the freight skirt and tread at pose tick 1532. A release trace with one-tick PC windows put 703 samples in psx_vram::upload_bytes at display ticks 1697–1699, with a GPU wait at 1698. The longest display interval lasted eight VBlanks at 1699–1707.

With opaque shutters enabled, the loading screen queues textures on lift and door faces once the initial world and panels are ready. One upload step runs before leaving the screen. The normal visible-object path still handles any texture left over. The Cleft diagnostic now checks for queue-asset records before gameplay and rejects any texture resolution on the seal crossing from Z 550 to 300. The checker caught the old transfer at Z 480. Asset identifiers come from the cooked manifest and can change with edits.

The Cleft release uses its own link-order.layout trained on Crosscut and Exchange. The Cleft tape was held out. To measure plain placement, set PSOXIDE_GUEST_LAYOUT=off and omit PSOXIDE_GUEST_LAYOUT_REQUIRED.

| Route on the reference emulator | Preload, plain FPS | Preload, placed FPS |
| --- | ---: | ---: |
| Crosscut | 19.88 | 20.38 |
| Exchange | 17.12 | 17.56 |
| Cleft | 20.77 | 21.28 |

The original Cleft with the seal averaged 20.95 FPS. With preloading, both plain and placed versions peaked at six VBlanks between flips. The placed release averaged 16.39 FPS on the bridge. The profile reports complete display intervals inside polls 1500–1649 as reveal. None of the 33 reveal intervals in this run met the two-VBlank target. No upload_bytes samples were recorded in complete gameplay windows. Zero samples alone cannot rule out a brief upload.

### Mirror strip lookup on the North Seal route

The SDK prepares eight reflection band descriptors per batch in the scratchpad walker. The two divisions still run for each visible facet. The general mapper remains the reference for the packed UV tests. The signed rounding test now covers all eight band codes and widths on either side of the four-texel threshold.

Train link-order.layout again when changing the walker. This run used Crosscut and Exchange for training and held out Cleft. Each cell is one reference emulator run measured in frames per second using bus time.

| Route | Preload plain | Lookup plain | Preload placed | Lookup placed |
| --- | ---: | ---: | ---: | ---: |
| Crosscut | 19.88 | 19.92 | 20.38 | 20.61 |
| Exchange | 17.12 | 17.14 | 17.56 | 17.77 |
| Cleft | 20.77 | 20.81 | 21.28 | 21.47 |

The plain Cleft mirror walker fell from 11.29% to 10.66% of sampled instructions. The placed numbers include the effect of retraining. The placed Cleft bridge averaged 16.64 FPS. Only one of 32 complete display intervals during the reveal took at most two VBlanks. There were zero gameplay samples in upload_bytes. The next comparison should isolate the cost of drawing the newly visible court behind the partially raised panel.

### Rising seal experiment

The default Cleft build still uses the closed-door test. To try continuous occlusion in the editor, set CORTEX_RISING_SHUTTERS=1 when launching the traversal editor on projects/cortex-cleft. This assumes sealed interiors with solid, opaque rectangular door slabs. The feature enables opaque-shutters and uses plain placement unless a layout is supplied explicitly. A test disc replaces the local Cleft build, so package a release separately.

Run the motion and submission checks from the editor checkout.

```sh
export CORTEX_CLEFT=1 CORTEX_RISING_SHUTTERS=1
make CORTEX_CROSSCUT_CHECK=1 cortex-gallery-disc
bash scripts/cortex/crosscut.sh cleft
bash scripts/cortex/crosscut.sh exchange
```

For a rising panel the renderer bounds the view of the next room by a ray through the opening with six units of clearance. It replaces the upper culling plane only while the lower edge is below eye height. It keeps the original screen bound at the threshold, outside the fixed-point range, or when another opening could expose geometry beside or above the slab. The Cleft check requires visible packets during the initial rise and less than half the later quad count.

On the Cleft tape the first Weigh House draw fell from 539 to 50 quads, then grew to 548. The Cleft beyond it still submitted 87 quads on the first draw. The two-route placement study measured 20.49 FPS on Crosscut, 17.59 on Exchange and 21.36 on Cleft. Weighting Crosscut twice gave 20.60, 17.61 and 21.46 respectively. Keep this opt-in. The opening covers only a few rendered frames, and once the lower edge reaches eye level most of the court is visible again. Test sustained visibility of the distant rooms separately.

### Upper faces on the bridge

The split-tile cooker (PSXED_GRID_LOD_JOIN=1) uses the six spare bits in each render cell to mark individual faces. A mark requires every snapped corner to stay inside the cell footprint and at or above the room midpoint. No faces move in the packet order. The ordinary cook keeps the existing reference bytes, and older rooms without marks still draw.

For each row the renderer tests the selected span above that midpoint against the upper edge of the view. It includes the rounding allowance and expands the bounds by two units. Only when the whole span is outside can the renderer skip marked faces before queuing their corners. The mask shares the existing distance LOD byte. Faces beyond the sixth, free planes and replacement tiles keep their usual tests.

The Cleft cook marked 206, 490, 255 and 12 faces in rooms zero through three. The room data still occupies 109 pages. The initial diagnostic comparison for room one at simulation ticks 1050–1319 averaged 628 versus 510 selected faces per draw, 746 versus 672 projected corners and 309 versus 310 emitted packets. Frame times changed the sampling positions. The host packet test checks identical inputs across twenty camera positions, including a lintel entering the frame.

| Route | Previous placed FPS | New plain FPS | New placed FPS |
| --- | ---: | ---: | ---: |
| Crosscut | 20.61 | 20.53 | 21.20 |
| Exchange | 17.77 | 17.91 | 18.51 |
| Cleft | 21.47 | 21.28 | 21.86 |

These are bus-time rates from individual reference emulator runs. The new link-order.layout was trained on Crosscut and Exchange, with Cleft held out. On the Cleft bridge, polls 1100–1749 rose from 16.64 to 17.61 FPS. Only 21 of 193 complete intervals there met the two-VBlank target. Exchange polls 1480–1994 averaged 15.05 FPS. All three runs peaked at six VBlanks. Keep rising shutters disabled for these comparisons.

### Grapple visibility in North Seal

During the Exchange fight, the old sphere around the arch often crossed the screen even when the stones were entirely outside it. In sealed interiors the renderer now tests the slab and floating crown separately before doing wall tests and building triangles. A selected, targeted or attached fragment bypasses this extra rejection. The host tests include the combat camera and screen edges at 64 yaw angles and three pitches. The diagnostic Exchange replay preserved all 2,326 pose rows byte for byte. Crown passed latch, hold, release and landing on the east walk.

| Route | Previous FPS | Equal weights | Crosscut weighted twice | Intervals within two VBlanks |
| --- | ---: | ---: | ---: | ---: |
| Crosscut | 21.20 | 21.49 | 21.63 | 48.43% |
| Exchange | 18.51 | 19.08 | 19.06 | 24.05% |
| Cleft | 21.86 | 22.03 | 22.18 | 52.21% |

Each column uses a single reference emulator run per route and bus time. For the installed layout run `CORTEX_CLEFT=1 bash scripts/cortex/train-layout.sh` on the plain Cleft build. The script counts Crosscut twice and Exchange once, leaving Cleft out of training. All 459 functions bound and 12,262 bytes remained after the heap margin.

Exchange samples in draw_hook_beacons_world fell from 12,773 to 3,565. Polls 1480–1994 rose from 15.05 to 15.92 FPS. The Cleft bridge still slipped from 17.61 to 17.51 FPS, with 20 of 191 complete intervals meeting the target. All three routes still peaked at six VBlanks.

### Recessed grapple socket

The target diamond sits in a tapered recess five units deep. Cool Gouraud gradients on the six surrounding facets carry the light from the upper fracture down to the point. The distant stones use the same blue steel palette. The profiles, bevels and centers are computed at compile time. Only the three moving stones receive the additional visibility test, each about its own animated center. The socket and gameplay trigger remain in place. Bare points under architectural arches still omit the floating stones.

The Crown and Exchange diagnostic replays matched all 2,155 and 2,326 previous pose rows respectively. The host test covers each rotating stone vertex at every integer angle from −48 to 48 in Q12 turn units. The release has 12,022 bytes of heap headroom after the reserve. The separate diagnostic build has only 482 bytes left after that reserve.

| Route | Previous FPS | Recessed socket FPS | Intervals within two VBlanks |
| --- | ---: | ---: | ---: |
| Crosscut | 21.63 | 21.71 | 49.02% |
| Exchange | 19.06 | 19.29 | 24.66% |
| Cleft | 22.18 | 22.33 | 52.66% |
| Crown | 18.76 | 18.95 | 25.21% |

Single reference emulator runs with the layout retrained using the same weights. The measurements include changes in instruction placement. Crown peaked at six VBlanks. The Cleft bridge measured 17.79 FPS and the third quarter of Exchange measured 16.43 FPS.

### Model depth conversion

The Cleft grid fits 2,046 usable depth intervals into 2,731 camera units. The model renderer now prepares the number of slots per unit once per batch, rounded up with 30 fractional bits. For positive spans up to 32,768 with no more slots than depth units, a single scaled product gives the exact generic slot. Larger spans and denser tables keep the saturating mapping. This replaces the previous power-of-two specialization. The tests compare every depth in ten ranges including the 65,536 by 65,536 case where a plain shift would bypass saturation.

The normal and UV calculations are unchanged. On plain Crosscut, sharing a reciprocal between UV coordinates took 20.89 FPS and a branchless edge clamp took 20.87 FPS against 20.99 FPS before either experiment. Neither change shipped. The retained depth conversion reached 21.08 FPS there before placement. The release still trains on Crosscut twice and Exchange once.

| Route | Previous FPS | New FPS | Intervals within two VBlanks |
| --- | ---: | ---: | ---: |
| Crosscut | 21.71 | 21.65 | 48.87% |
| Exchange | 19.29 | 19.33 | 24.63% |
| Cleft | 22.33 | 22.28 | 52.15% |
| Crown | 18.95 | 19.08 | 25.37% |

Single reference emulator runs. All four peaked at six VBlanks. The final Crown segment rose from 19.10 to 19.76 FPS. On Cleft the mirror routine fell from 130,458 to 125,433 instruction samples, while the bridge averaged 17.76 FPS. The release has 11,910 bytes spare after the heap reserve and the diagnostic build has 370. All 454 engine tests passed. Crown and Exchange matched the prior diagnostic pose logs byte for byte.

### Cleft gameplay mesh

The Cleft project uses the [reduced Prism mesh](model-study/PRISM.md#cleft-gameplay-mesh) throughout play. The original comparison used the full model in Gallery. Gallery now uses both reduced models. The same four-strip reflection texture, motion sources and 28-unit animation budget apply. Recooking the tracks against the reduced mesh can change the selected keys. The new model occupies 6,748 bytes on disk. Memory after the heap reserve increased from 11,910 to 15,574 bytes in release and from 370 to 4,034 bytes in diagnostics.

| Route | Full mesh FPS | Reduced mesh FPS | Intervals within two VBlanks |
| --- | ---: | ---: | ---: |
| Crosscut | 21.65 | 22.30 | 52.85% |
| Exchange | 19.33 | 19.95 | 29.48% |
| Cleft | 22.28 | 22.94 | 57.01% |
| Crown | 19.08 | 19.66 | 28.75% |

Single reference emulator runs using the same training weights and a fresh link layout for the new model. The Cleft bridge rose from 17.76 to 18.33 FPS. The third quarter of Exchange reached 16.92 FPS. All routes still peaked at six VBlanks. Crown passed latch, hold, release and east walk landing. The diagnostic camera pose logs for Crown and Exchange matched the previous release across 4,481 rows.

### Cleft Graphite and row selection

The [Cleft Graphite bake](model-study/PRISM.md#cleft-graphite-mesh) reduces the peak projected model buffer from 410 to 372 vertices. After the heap reserve the disc has 17,286 bytes free and the diagnostic has 5,746 bytes free. This is a 1,712 byte improvement in each. The two diagnostic pose logs matched all 4,481 rows from the previous build. The editor example regenerated the saved project byte for byte.

| Route | Previous FPS | Graphite FPS | Intervals within two VBlanks |
| --- | ---: | ---: | ---: |
| Crosscut | 22.30 | 22.34 | 53.32% |
| Exchange | 19.95 | 19.96 | 29.58% |
| Cleft | 22.94 | 22.96 | 57.55% |
| Crown | 19.66 | 19.53 | 28.30% |

These single reference emulator runs use freshly placed code and the existing training weights. The main benefit is memory. The Cleft bridge averaged 18.43 FPS, and the third quarter of Exchange averaged 16.81 FPS. All four routes still peaked at six VBlanks.

Two row selection changes were tested and removed. Clipping to the room before the camera planes took 19.39 FPS against 19.49 on plain Exchange. Stepping the plane constants between rows saved about 3% of cell selection samples, but after placement it reached 19.85 FPS on Exchange and 22.90 on Cleft. The release retains the previous grid renderer.

### Crown release cue

The stance display keeps its existing art. While attached, the strip beneath the pills shows one section per second of remaining air. Below two seconds it turns amber. The hollow red Circle marks the same evade input that releases the arch. The label uses `ui.prompt.release` with an English fallback. There are no new texture uploads.

On the Crown tape check capture ticks 2136 (R2), 2232 (Circle), 2304 (detached) and 2370 (east checkpoint). For the timeout case, keep the first 2120 polls of Crown, then supply neutral inputs through poll 2519. At capture tick 2448 the strip is amber and by 2568 Aletha has dropped. Capture ticks include startup.

With the Graphite link layout the Crown run averaged 19.76 FPS. Of 621 complete intervals, 173 took at most two VBlanks and the longest took six. The release retained 16,758 bytes beyond the heap reserve. This is a single run and does not establish a speedup.

### First arch guidance

The first elevated HookPoint can introduce the Zenith route without rotating the camera. Every 30 simulation ticks, the guide checks the nearest perch in the current room within 1,000 runtime units and at least 128 above the grounded player. The normal body sweep must pass. This check only controls the compass. Selection still requires the live reticle, sight line and clearance checks. Launch checks the sweep again.

On the Crown replay, check the upper right at capture ticks 1938 (Triangle for Zenith), 2040 (L2 to aim) and 2112 (turn toward the arch). The world brackets and R2 cue take over at 2136. During combat lock the guide is hidden. A successful latch retires it for this session through rests and deaths. New Game resets it. It is not written to the memory card. The English fallback keys are `ui.arch.swap`, `ui.arch.aim` and `ui.arch.find`.

The two diagnostic camera logs matched all 4,481 records from Graphite. The new layout bound all 468 profiled functions. The release retained 14,374 bytes after the heap reserve and diagnostics retained 2,898.

Single emulator runs averaged 22.30 FPS on Crosscut, 19.96 on Exchange, 22.69 on Cleft and 19.58 on Crown. The third quarter of Exchange reached 16.69 FPS. All routes peaked at six VBlanks.

### Comparing sealed room draws

Run `bash scripts/cortex/compare-draws.sh reference-run candidate-run` on two diagnostic directories printed by crosscut.sh. It requires identical controller tapes and simulation poses. It compares room indices and packet counts on shared simulation ticks and draw attempts, including retries. A missing room on a shared sample is an error. Different display cadence leaves some ticks unpaired. The script cannot prove identical pixels or packet contents. Supply a third argument to start counting at a specified simulation tick. Inspect the full run first because this can exclude loading differences.

The sealed row study tested early rejection at GTE depth 8201 without changing fog. The broad version checked the room extent and each free plane. The lighter version clipped rows only when the room origin itself was too far. Both were removed after the release comparisons.

| Emulator build | Cleft FPS | Bridge FPS | Exchange FPS |
| --- | ---: | ---: | ---: |
| Compass | 22.69 | 18.24 | 19.96 |
| Room bounds and planes | 22.65 | 18.24 | 19.87 |
| Rows with retrained placement | 22.64 | 18.22 | 19.70 |
| Rows with Compass placement | 22.53 | 17.88 | 19.69 |

The lighter version saved 2,258 projected vertices over 766 paired Cleft room draws and 2,258 over 336 paired Exchange draws. Each tape had only 14 affected draws. The routes share the same approach. Packet counts matched throughout. The unplaced gains on Crosscut and Exchange did not predict a release improvement. An older Graphite comparison had one unpaired room during loading at tick 202. Replaying the current Compass baseline cleared that discrepancy.

### Verifying Aletha’s reflections

Use the diagnostic disc when changing the GTE normal transform, packed gradient offsets or material bands. From the editor checkout run

```sh
CORTEX_CLEFT=1 CORTEX_VERIFY_REFLECTIONS=1 make cortex-gallery-disc
CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh crown
CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh exchange
```

The flag selects the crosscut-diag directory and enables the SDK diagnostic feature `psx-engine/verify-facet-reflections`. For every surviving triangle in the fast reflection walker it checks all three UV words against the scalar mapper. A mismatch stops the guest. The check does not compare pixels or validate authored normals. Use the regular build for speed measurements. The host packet test now alternates depth ranges with the same silhouette and covers four material strips plus the full map.

On the reference emulator Crown completed latch, release and landing. Exchange completed both swaps and the shot interrupt. The verification disc had 1,666 bytes beyond the heap reserve. Its log started at tick 180 instead of 181. Player positions matched across 4,481 shared ticks. Camera and streaming records differed, so those logs cannot serve as identical-pose references. Rebuilding without the feature reproduced the Compass executable and disc image byte for byte.

| Release trial | Exchange FPS | Cleft FPS |
| --- | ---: | ---: |
| Compass | 19.96 | 22.69 |
| Schedule gradient reads during divisions | 19.92 | 22.69 |
| Delay depth reads in both face walkers | 19.78 | 22.67 |
| Delay reflection depth reads only | 19.85 | 22.71 |

Single runs with a fresh layout for each trial. The two-walker version avoided 661,512 depth loads on 220,504 rejected reflection faces over the plain Crosscut trace. This did not translate to a release speedup. None of the three runtime changes shipped.

### Graphite distance trial

Kept Compass. Moving small islands into trailing parts reduced distant Graphite draws from 372 vertices and 401 faces to 273 and 322 at a nominal projected height under 48 pixels. The reduced mesh appeared in 112 of 343 eligible Exchange draws and 150 of 177 Crown draws in separate diagnostic replays. All 4,481 camera records matched across the two uninstrumented camera comparisons. Single release runs with fresh placement measured 22.24 FPS Crosscut, 19.86 Exchange, 22.62 Cleft and 19.49 Crown. The slow Exchange approach held at 16.69 FPS. No measured release gain justified the extra 1,072 bytes of memory. The SDK workspace holds the patches and trial results in `output/cortex-plan/graphite-distance`.

### Cleft distant floors and CD sector padding

The Cleft launcher and disc build enable PSXED_GRID_LOD_REPEAT=1. Set it to 0 for the previous Compass cook. A standalone launch needs PSXED_GRID_LOD_FAR=4, PSXED_GRID_LOD_MIN_TILES=2, PSXED_GRID_LOD_JOIN=1 and PSXED_GRID_LOD_PERCENT=70 as well. The normal split-tile pass establishes the per-room page budget. The second pass can spend unused bytes in its last 2 KiB sector. Both versions use 109 sectors total. Renderer scratch increased by eight bytes.

Opaque, stationary 64×64 textures can repeat across adjacent flat sectors using the GPU texture window. The new path checks tile orientation, all four corner UVs and both possible diagonals for light interpolation. It rejects a new repeat if the removed samples differ by more than 24 per colour channel. It shares the existing distance threshold and also admits more ordinary split-tile candidates within the same page count. Near vertices, materials, UVs, colours and surface order matched on all four rooms. At distance some interpolation differences remain possible.

| Route | Compass FPS | Sector FPS |
| --- | ---: | ---: |
| Crosscut | 22.30 | 22.30 |
| Exchange | 19.96 | 19.99 |
| Cleft | 22.69 | 22.74 |
| Crown | 19.58 | 19.62 |

Single reference emulator releases using the same placement. Exchange polls 1480–1994 measured 16.84 FPS against 16.69. The worst interval still reached six VBlanks. The Weigh House has 23 distant quads covering 72 faces, up from 11 covering 39. During Exchange simulation ticks 1500–1850, average Weigh House packets per draw fell from 230.6 to 221.5 across 78 and 79 diagnostic draws respectively. Input tapes and all 7,347 pose samples matched on Exchange, Crown and Cleft. The door, Arch landing and return checks passed.

Use a separate memory card for Cleft because the gallery shares its slot. Extract both files and open Intake.cue.

### Counterweight at the Cleft

The court now ends in a dark stone slab with a single bright vein. Approach the north sill and the slab sinks beneath the deck in 42 simulation ticks. The top of the arch comes into view first. The approach is automatic and remains open for the return trip during that run. Defeating Graphite is optional. A fresh load resets the trigger.

The editable project is projects/cortex-cleft. The three scene nodes are Cleft / counterweight, Cleft / release and Cleft / approach. The 64×64 indexed surface is counterweight.psxt. Every texel avoids transparent index zero. The editor example in editor/crates/psxed-mcp/examples/cleft.rs generates the scene and texture together. The animation track budget increased from 28 to 34 for this project to keep the fourth box, texture and sliding-door logic resident. Source clips are unchanged. Check hands and foot placement under compression when revising clips.

An opaque slab spans X 800–1040 at Z −1440, covering all three entrance panels from Y 285–510. The destination check only applies from outside a sealed room with at least one portal, when the slab covers every portal and the camera is outside its thickness. Keep the surface solid. Transparent openings require disabling opaque shutter culling.

Build and run from the editor checkout.

~~~sh
CORTEX_CLEFT=1 make cortex-gallery-disc
CORTEX_CLEFT=1 CORTEX_CROSSCUT_CHECK=1 make cortex-gallery-disc
CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh cleft
~~~

Use the .cue and .bin together and a separate memory card from the gallery. The clip is a continuous reference emulator capture with game audio, from the bridge through the descent and back. It uses nearest-neighbour enlargement. The camera follows an input tape.

| Bus FPS | Sector | Counterweight |
| --- | ---: | ---: |
| Crosscut | 22.30 | 22.00 |
| Exchange | 19.99 | 19.87 |
| Exchange polls 1480–1994 | 16.84 | 17.42 |
| Cleft | 22.74 | 22.83 |
| Cleft polls 1750–2399 | 24.03 | 24.85 |
| Crown | 19.62 | 19.50 |

Single release runs using separately trained layouts. The 30 FPS target remains open. Every route reached a worst interval of six VBlanks. The release retained 12,470 bytes above the heap guard. The ordinary diagnostic retained 882. The reflection verifier exceeded the guard by 318 bytes with speed optimization. The Cleft disc script now defaults that verification build to size optimization. It passed the Cleft replay with 129,634 bytes to spare. Its timing is not comparable to the release.

Cleft diagnostics recorded 165 court draws before the counterweight opened, 25 Cleft draws before crossing and 54 after returning. Exchange recorded zero Cleft room submissions, previously 116. On the overlapping Exchange, Crown and Cleft tapes all 7,347 player positions matched the Sector build. Eye position differed on 38 samples per route between ticks 729 and 771 at the earlier lateral turn, with the full 208-unit arm. The grapple landing and Crosscut return checks passed. No physical console run was performed.

### Finding sustained stalls in Counterweight

Run `CORTEX_CLEFT=1 CORTEX_ROUTE=exchange bash scripts/cortex/profile.sh` from the editor after building the Cleft disc. Open timeline.html and select **Show start of run**. The lower chart selects a 100-tick window. Each upper bar selects a complete frame interval ending in that window. Select a bar to read exact controller polls and ticks. The capture and instruction samples belong to the selected window. Neither identifies the precise work responsible for an individual late frame.

The longest run uses elapsed VBlanks across consecutive intervals longer than two VBlanks. Intervals can cross window boundaries. Both flips must occur in the plotted range. A two-VBlank interval ends a run. The first run wins a tie.

All four Counterweight traces reproduced their earlier route.csv byte for byte. The longest run in each covers ticks 1019–1453, polls 861–1295, with 116 consecutive late frames spanning 434 VBlanks. At ticks 1100–1199 Exchange measured 13.04 bus FPS. Grid drawing took 38.3% of instruction samples, collision and traversal 18.2%, and facet reflections 5.0%. Compare these windows before changing the approach or its sight lines.

| Bus FPS | Counterweight | NCLIP scheduling trial |
| --- | ---: | ---: |
| Exchange | 19.87 | 19.81 |
| Crosscut | 22.00 | 21.96 |
| Cleft | 22.83 | 22.84 |
| Crown | 19.50 | 19.45 |

The trial used the NCLIP setup and result gaps to unpack the material and sum projected depth. Its guest checker compared signed area, depth sum, palette and UVs on Cleft and Exchange. The release showed no consistent gain after retraining, so the renderer and saved layout remain unchanged. These are reference emulator results. No hardware run was performed.

### Comparing distant bridge geometry

The editor's `compare-draws.sh --lod` compares the committed room draws on common simulation ticks. Both input tapes and pose logs must match. The range starts at the first specified tick and excludes the last. The report ignores superseded packet reservations, checks the final draw totals, rejects overflows and requires the same rooms at each shared tick. It cannot establish pixel identity. The original packet equality check remains available without `--lod`.

From the editor checkout, run the following against the saved Crosscut captures.

~~~sh
runs=../PSoXide/output/cortex-plan/bridge-visibility/replays
bash scripts/cortex/compare-draws.sh --lod "$runs/full" "$runs/current" 939 1303
bash scripts/cortex/compare-draws.sh --lod "$runs/current" "$runs/small" 939 1303
~~~

The bridge is room 1. From entry to crest, the existing 4×4 blocks reduced GPU packets from 325.1 to 314.1 compared with full detail, but raised projected vertices from 655.2 to 669.8 over 49 common frames. The 2×2 trial compared with current on 81 common frames reduced projected vertices from 680.0 to 670.1 while increasing packets from 320.8 to 325.1. Compare within each pair because the overlapping ticks change with frame timing. The lower route and return completed in all four captures.

| Reference emulator trial | Exchange FPS | Crosscut FPS | Longest late run on Exchange, VBlanks |
| --- | ---: | ---: | ---: |
| Current 4×4, four sectors | 19.87 | 22.00 | 434 |
| Earlier merges, two sectors | 19.85 | — | 434 |
| Full bridge detail | 19.91 | — | 428 |
| Smaller 2×2 blocks | 19.91 | 22.02 | 446 |
| Door visibility test | 19.81 | 21.95 | 427 |

The two distance changes used the same executable and changed just byte 24 of the bridge room header. The smaller blocks used the current link order, kept 109 pages resident and needed 272 more bytes of renderer scratch. The separate door trial shared the current shutter between prop, grapple and room drawing and used a retrained layout. All Exchange trials showed only 22 flips in the slowest 100-tick window. Each row represents a single run. These small differences do not justify changing the default. Capture ticks in release profiles and simulation ticks in guest diagnostics use different origins.

## Counterweight performance with height bands

The split-tile cooker marks each face that fits entirely within its cell using the lowest of its four corners. Four thresholds divide the upper geometry. For each visible row, the renderer checks whether even the most favourable corner of each band is outside the view. This saves vertex projection work on tall walls and rib crowns. Overhangs stay on the normal path. No new room bytes or changes to the artwork, HUD, camera or route were needed.

Build the cooker and renderer together. Older readers reject the newly assigned bits in Quad.flags2. The new renderer accepts older rooms and leaves unmarked faces on the normal path. The LOD replacement counter includes covered faces that would also fail the height test.

| Route | Previous FPS | New FPS | Frames within two refreshes | Projected vertices before → after in paired diagnostics |
| --- | ---: | ---: | ---: | ---: |
| Cleft | 22.83 | 23.27 | 58.19% | 116,528 → 106,976 |
| Crosscut | 22.00 | 22.55 | 53.19% | 165,115 → 142,069 |
| Exchange | 19.87 | 20.23 | 29.29% | 86,000 → 76,571 |
| Crown | 19.50 | 20.03 | 30.48% | 84,139 → 74,938 |

One reference emulator release replay per route, normalized to 60 Hz. These results include a new link order. All four share the same slow bridge approach. The longest uninterrupted run of late frames increased from 434 to 446 refreshes. The worst 100 refreshes still showed 22 frames, and the longest frame took six refreshes. The 30 FPS target remains open.

Separate diagnostic replays matched packet counts on 2,016 paired room draws. This checks counts only. A host comparison with simplified materials and reconstructed cameras matched emitted commands with height rejection enabled and disabled across 1,868 bridge poses. Grid tests passed 203 of 203. Cooker tests passed 182 with one ignored.

From the editor repository, run `CORTEX_CLEFT=1 make cortex-gallery-disc`. Open Intake.cue with Intake.bin beside it. Use a separate memory card because Cleft shares the gallery save slot.

### Finding the cost of a room or encounter

In the offline route profile, select the bridge or encounter on the lower chart. The function table follows that interval. Choose a group to isolate grid drawing, reflection or traversal work. The percentage column always uses all instruction samples in the selected 100 ticks. Selecting a frame above changes its pacing details only. The raw counts are also in `window-samples.tsv`, ordered by tick and then by descending sample count. The poll column marks the start of the window.

On the height-band Exchange release at ticks 1100–1199, select_quads and the two emit_straight instances together account for 9,498 of 46,405 instruction samples. The facet reflection walker accounts for 2,326. These counts exclude hardware waits. Compare absolute counts and displayed frames together when changing the draw path.

### Offscreen polygon test

A trial tested four packed screen coordinates against a 1024 by 512 rectangle centred on the viewport before the exact span check. All 203 host grid tests passed. On the unplaced Crosscut run the two emit_straight routines dropped from 93,249 to 88,874 samples. The release used a fresh code layout trained with Crosscut twice and Exchange once.

| Route | Height bands FPS | Rectangle trial FPS |
| --- | ---: | ---: |
| Exchange | 20.23 | 20.28 |
| Crosscut | 22.55 | 22.64 |
| Cleft | 23.27 | 23.27 |
| Crown | 20.03 | 19.88 |

Single emulator runs at 60 Hz normalization. The longest late run shortened from 446 to 440 refreshes. Ticks 1100 through 1199 still showed 22 frames. The trial used 128 extra bytes and showed no consistent gain, so the project keeps the height-band release.

### Counterweight rib crowns

The bridge room spans 1,200 runtime units vertically. Its old 450 and 600 thresholds grouped most of the rib crowns together. The cooker now uses bit 6 of Quad.flags2 for a fifth threshold halfway between the third and fourth eighths of a room, rounded up. The renderer tests this height once per row. The new reader still accepts previous rooms. Rebuild the cooker and renderer together because older validators reject bit 6.

Comparing the packed rooms showed 266 changed flag bytes and no other differences. A host comparison with simplified materials and reconstructed cameras produced matching GPU commands on 1,868 bridge poses. At pose 1140 projected vertices fell from 754 to 696 and the packet count stayed at 373.

| Route | Previous FPS | New FPS | Within two refreshes | Paired room draws |
| --- | ---: | ---: | ---: | ---: |
| Cleft | 23.27 | 23.45 | 59.21% | 884 |
| Crosscut | 22.55 | 22.78 | 54.61% | 1,102 |
| Exchange | 20.23 | 20.45 | 30.67% | 579 |
| Crown | 20.03 | 20.13 | 31.12% | 493 |

Single release replays on the reference emulator, normalized to 60 Hz, including retrained link order. Exchange polls 965–1479 rose from 18.61 to 19.19 FPS. The longest late run fell from 446 to 436 VBlanks. The worst 100 refreshes still showed 22 frames. All four peaked at six VBlanks. The target remains 30 FPS.

Separate diagnostic runs matched 10,421 simulation poses. Counts matched across 3,058 paired room draws, with 867 projecting fewer vertices and none projecting more. These are packet counts, not pixel comparisons. The grid suite passed 204 tests and the cooker suite passed 182 with one ignored.

From the editor checkout use `CORTEX_CLEFT=1 make cortex-gallery-disc`. Extract the ZIP and open Intake.cue with Intake.bin beside it. Use a separate memory card because the gallery shares the same save slot. Each HTML file contains a standalone replay profile. Its matching TSV lists CPU samples per function over each 100-tick interval.

### Broken crown landing regression

The [MCP route](replays/crown-playtest.json) checks the elevated walk in editor coordinates. The Cleft replay launched at tick 1983, entered the attached state at 2026, released at 2118 and reached ground at 2157. Both the reference emulator and the editor frontend accepted [21424, 6400, -12992] and rejected the lower floor at Y 3840. The two diagnostic builds had the same guest executable. The standalone Crown check also requires the exact perch and the final 30 poses on the walk.

To repeat the transport test, point `CORTEX_CROWN_TEST_ROOT` at a scratch directory containing projects/cortex-cleft with the current camera-pose-log disc in baked, its usual sibling asset directories, an executable frontend named frontend, and copies of crown.csv and crown-playtest.json. From the traversal workspace run `cargo test --locked -p psxed-mcp --features traversal --test crown_route -- --ignored --nocapture`. The test uses the latest baked disc in that copy. For an edited scene, call playtest with the saved arguments directly so it rebuilds.

### Assay shelf

At the fissure the right-hand arch fragment carries Aletha over the low passage. Release over the upper shelf, read the night shift record with Cross and follow the switchback to the lower lookout. Both paths work in reverse on foot.

From the editor checkout, run `CORTEX_CLEFT=1 CORTEX_CROSSCUT_CHECK=1 make cortex-gallery-disc` then `CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh assay`. The diagnostic replay checks touchdown at [16352, 4880, -34560] and continuous ground contact through both turns. For the MCP transport test above, set `CORTEX_TEST_ROUTE=assay` and supply assay.csv and [assay-playtest.json](replays/assay-playtest.json) in the scratch root.

For release timing run `CORTEX_CLEFT=1 make cortex-gallery-disc` then `CORTEX_CLEFT=1 CORTEX_ROUTE=assay bash scripts/cortex/profile.sh`. The first release replay measured 21.18 FPS normalized to 60 Hz and 20.93 at the emulated bus rate. On the same normalized basis Exchange fell from 20.45 to 19.69 and Crosscut from 22.78 to 22.48. These measurements include a new link order.

### Closed shutter visibility

Extract Cleft.zip and open Intake.cue with Intake.bin beside it. Use a separate memory card because the gallery shares the same slot.

The renderer resolves the current opaque shutter before drawing objects or rooms. The grid checks each end-wall opening separately. A partially exposed doorway, another aisle and a camera inside the shutter retain visibility. Grapple targeting and arch detail are unchanged.

| Replay | Assay shelf FPS | Shutter pass FPS |
|---|---:|---:|
| Exchange | 19.46 | 19.98 |
| Exchange polls 1480–1994 | 15.51 | 17.35 |
| Crosscut | 22.21 | 22.40 |
| Assay | 20.93 | 21.61 |

Each figure is a single release replay at the emulated bus rate. Each build has its own link order trained with Crosscut twice and Exchange once. Before training the combat window rose from 15.28 to 17.12 FPS. The new release still took up to six refreshes per frame in combat. The HTML files contain the timing traces.

The grid suite passed 205 tests. Diagnostic Exchange, Assay, Crown and Cleft replays passed. The diagnostic heap has only 250 bytes beyond the required 4096-byte margin. The release has 11918 bytes beyond that margin.

### Projecting character vertices in triples

Extract Cleft.zip and open Intake.cue with Intake.bin beside it. Use a separate memory card because the gallery uses the same save slot.

The guest now pairs three source vertices with three output slots before starting RTPT. It checks screen extents with one packed subtraction. Vertices outside the proof rectangle still take the exact bounds check. The models, material lookup and camera are unchanged.

| Release variant | Exchange FPS | Crosscut FPS | Assay FPS |
|---|---:|---:|---:|
| Shutter pass | 19.98 | 22.40 | 21.61 |
| Packed check alone | 19.83 | 22.37 | — |
| Paired triples with packed check, retained | 20.03 | 22.43 | 21.72 |
| Also pack the pending result | 19.91 | 22.30 | — |

One release replay per cell at the reference emulator bus rate. Each layout was trained with Crosscut twice and Exchange once. Exchange polls 1480–1994 rose from 17.35 to 17.50 FPS. The slowest interval still spanned six refreshes. Differences of a few frames can depend on code placement and presentation timing.

In the plain Exchange training runs the main textured geometry function executed 36,411,859 instructions before and 34,326,239 after, excluding callees. The pending-result experiment took 33,676,636 instructions but lost time in the release replays. The retained build has 12,334 bytes above the heap guard in release and 682 in diagnostics.

All 456 engine tests passed. Diagnostic replays passed Exchange, Assay, Crown and Cleft, including both grapple landings. All six cooked room chunks matched the release disc.

### Aletha’s scarf

The comparison video shows the previous release on the left and the new release on the right. Each view uses the Exchange input tape and samples alternate display refreshes at about 29.65 Hz. Presentation timing differs slightly. The clip is silent.

Extract Cleft.zip and open Intake.cue beside Intake.bin. Use a separate memory card because Cleft shares the gallery save slot.

The scarf still draws 30 triangles. Both neck pins follow the socket every simulation tick. The solver advances four free pairs at 30 Hz NTSC or 25 Hz PAL and fills three intermediate rows along the edges. Each intermediate point still checks the torso and floor. There are now 32 length corrections per solve, down from 80. This changes the folds in motion.

| Release replay | Previous FPS | Ribbon FPS |
|---|---:|---:|
| Exchange | 20.03 | 20.25 |
| Exchange polls 1480–1994 | 17.50 | 17.58 |
| Crosscut | 22.43 | 22.66 |
| Assay | 21.72 | 21.92 |

Single emulator runs at the emulated bus rate with each release trained on Crosscut twice and Exchange once. On the plain Exchange training runs the combined instruction samples for advance, constrain and collide_body fell from 33,062 to 20,104. That 39.2% reduction applies only to these three functions. In the optimized combat replay 32.15% of frame intervals met the two-refresh target. The release retains 12,222 bytes beyond the heap reserve and the diagnostic retains 554 bytes.

The runtime suite passed 517 tests. Exchange, Assay, Crown and Cleft passed their diagnostic replays. All six editor room chunks matched the disc.
### Cleft CPU budget

Open bridge.html or fight.html locally. Filter by subsystem and sort by total cycles or individual stalls. Stack reads are a subset of the raw RAM load column in the TSV. The dashboard splits them out. The final partial refresh contributes to function attribution only. The frame rate estimate uses complete refreshes and display changes.

From the editor checkout, build the Cleft disc once. Use a frontend with per-PC stall logging. Set CORTEX_EMULATOR to its path if needed.

```sh
CORTEX_CLEFT=1 make cortex-gallery-disc
export CORTEX_CLEFT=1 CORTEX_ROUTE=exchange
CORTEX_CYCLES_FROM=1123 CORTEX_CYCLES_STOP=1480 bash scripts/cortex/profile.sh
CORTEX_CYCLES_FROM=1637 CORTEX_CYCLES_STOP=1995 bash scripts/cortex/profile.sh
```

FROM is the last route tick to exclude. STOP is a controller poll target. The emulator can cross the target during a refresh. Each output directory includes the actual interval, input hashes, costs.html and costs.tsv. Check the replay after timing or layout changes since the same interval may cover a different encounter.

For a hitch, call `route_cadence` on the saved run and use its suggested
`CORTEX_CYCLES_FROM` and `CORTEX_CYCLES_STOP` with the same route, disc
and emulator. The two display ticks delimit the gap. A poll stop can land
inside that gap, before the ending display change. A report with zero
flips still includes the CPU breakdown for the captured interval. Never
divide those costs by the number of flips. Extend the stop poll to capture
more of the interval and check route.csv for the actual ending tick.

### Cleft animation and replay budgets

Train the shipping layout on Crosscut twice and Exchange once. Compare with the same settings and keep Assay out of training. The Cleft camera logging build defaults to PSOXIDE_GUEST_OPT=size to fit the heap reserve. Use it to check simulation poses and gameplay events. Measure timing on the shipping build.

Set CORTEX_SPARSE_SHOTS=1 when profiling on a nearly full volume. This captures one screenshot per 30 ticks while retaining every route row, timing sample, thumbnail source and motion check. Leave it unset for dense footage.

### Cleft instruction cache search

The Cleft reflection release uses a searched layout. Keep the plain training directory printed by train-layout.sh with its Intake.map, Intake.exe and link-order.layout. Build the greedy release using that layout first. From the editor root with the same frontend and psoxide-pgo as training, run the following with TRAIN set to that directory.

```sh
CORTEX_CLEFT=1 PSOXIDE_GUEST_LAYOUT="$TRAIN/link-order.layout" make cortex-gallery-disc
bash scripts/cortex/search-cleft.sh "$TRAIN" build/cortex-gallery/cleft
```

Set SEARCH to the printed search directory. Build again with CORTEX_CLEFT=1 and PSOXIDE_GUEST_LAYOUT="$SEARCH/link-order.layout". Check the build log for recorded placement and verify the final link followed it. Profile Exchange, Crosscut and the held-out Assay on the new disc before copying the selected layout into projects/cortex-cleft/link-order.layout. Keep the search inputs and search.log with the measurements.

The search samples Crosscut after tick 1270 until poll 1152 and Exchange after tick 1880 until poll 1763. Ticks include startup. Check the windows again after changing the level or boot sequence. Refresh the layout when hot code changes. Capture on the release disc since camera logging changes the instruction stream.

### Reading a bolt interrupt on hard lock

The space above the two enemy arcs now mirrors the target's live attack state. Amber brackets signal a windup. A closed cyan diamond uses the exact shot_opening check from damage resolution, including poise protection. It describes vulnerability at impact, so a distant bolt needs a lead. The tip splits outward for 15 gameplay ticks when the player's projectile actually breaks the locked enemy. The confirmation belongs to that entity and resets on HUD initialization. It is independent of the top-left emblem that flashes when the stance swap becomes available.

Run CORTEX_CLEFT=1 make cortex-exchange-check to check both the action sequence and the visible feedback. A shot can land on the first vulnerable tick before the next draw. The check therefore requires a visible opening on the approach and a confirmation after the actual interrupt. It does not require the intervening opening to last a full rendered frame.

### The suspended foundry

The Cleft generator paints one 128 × 128 indexed backdrop in `editor/crates/psxed-mcp/examples/cleft/skyline.rs`. Keep the ring on the far wall. The lower side panels reuse the upper pair with a vertical flip so that turning toward the shelf does not reveal copies of the ring. The artwork occupies four 64 × 64 4-bit tiles (8,432 bytes in PSXT files). The ring and conveyors are scenery. The cleft, grapple and shelf remain playable geometry.

Check the Cleft replay at ticks 2490 and 2730 for the light through the split, then Assay at 2790 for the full silhouette and the READ prompt. The approach crops most of the upper artwork. The low opening sees approximately x=40–83 and y=72–101 in the source painting. Check at native resolution before moving the light.

### Flat-column ray clearance

The PS1 grid checks the ray's room-local vertical range before constructing the collision frame of an undivided leaf. A clear column skips both slab tests. Walls, split levels, extra spans, sloped surfaces and subdivided leaves still take the detailed path. The editor overlay includes the shared leaf lookup. The Cleft project uses the two-window search.

| Replay | Previous FPS | Clearance FPS | Intervals within two refreshes |
|---|---:|---:|---:|
| Exchange | 21.69 | 21.82 | 44.52% |
| Exchange polls 1480–1994 | 19.46 | 19.57 | 26.63% |
| Crosscut | 23.49 | 23.61 | 61.58% |
| Cleft | 23.57 | 23.73 | 61.54% |
| Assay | 23.06 | 23.24 | 57.88% |

Single release runs at the reference emulator bus rate. Exchange and Crosscut use the previous lock-ring baseline and the other two use the foundry baseline. The results include retrained function placement. On plain training runs the instruction count attributed to GridCollision methods dropped from 52,701,680 to 50,963,912 on Exchange and from 83,020,550 to 80,576,434 on Crosscut.

The 95th percentile during Exchange polls 1480–1994 improved from five refreshes to four. A six-refresh frame between ticks 1727 and 1733 raised the previous maximum of five on Exchange, Cleft and Assay. For comparison, CORTEX_PRESSURE_WINDOW=1 on search-cleft.sh adds Exchange after tick 1695 to poll 1580 and increases search effort. That layout moved the six-refresh frame to ticks 1187–1193 and returned that window’s 95th percentile to five. Leave the option off to reproduce the saved layout.

The diagnostic build uses PSOXIDE_GUEST_OPT=size. All 206 grid tests passed, as did Exchange, Crown, Assay and Cleft. The diagnostic traces differ in startup timing and camera state. The moving arch on Assay landed the player at [16336, 4880, -34560] in editor units on tick 2600, 32 editor units farther along X. Ground contact lasted at least 30 ticks.

### Mirror register traffic

For a training replay, profile.sh now emits traffic.tsv alongside summary.txt when Intake.exe is present. To read an existing word log, run the report binary with `--traffic Intake.map Intake.exe exchange.words` from the matching build. The word log starts at route tick 610. This is a dynamic instruction count, independent of the sampled timeline. Loads and stores include only integer instructions addressed directly through the stack pointer. Computed addresses, frame-pointer accesses and cycle penalties are outside those columns.

The reflection loop reuses the two numerators, the divisor and four addresses for the outputs of the two divisions, depth sum, strip descriptor and gradient deltas. The texture math is unchanged. In the plain training builds, divide the reflection function's counts by NCLIP executions to compare work per triangle tested, including culled triangles.

| Route | Instructions before | After | Direct stack accesses before | After |
|---|---:|---:|---:|---:|
| Exchange | 147.49 | 137.50 | 19.94 | 10.71 |
| Crosscut | 150.07 | 139.84 | 20.40 | 10.96 |

The diagnostic build enabled verify-facet-reflections and passed Exchange, Crown, Cleft and Assay. The assertion compares the texture coordinates and depth sum of surviving triangles against the reference path. Use the speed build for timing. The diagnostic deliberately performs both calculations.

| Reference emulator route | Clearance FPS | Mirror register change FPS |
|---|---:|---:|
| Exchange | 21.82 | 21.90 |
| Exchange polls 1480–1994 | 19.57 | 19.65 |
| Crosscut | 23.61 | 23.68 |
| Cleft | 23.73 | 23.78 |
| Assay | 23.24 | 23.30 |

Single bus-rate runs on the same input tapes with a fresh two-window search. Cleft and Assay stayed out of training. The maximum interval was five refreshes on all four routes. Exchange polls 1480–1994 had a worse 95th percentile (five refreshes, previously four). Only 27.65% of that window’s intervals met the two-refresh target. The optimized link has 8,302 bytes above the heap reserve.

### Shared view rotation for animated joints

The staged joint pass loads the view rotation once after sampling and blending. Parent-relative decoding can write a different rotation, so the fused path still reloads the view after sampling. The SDK reads the GTE’s signed IR results for rotation columns and keeps full MAC precision for translations. The reflection diagnostic also verifies the staged view and compares joint columns with the software-clamped MAC results.

| Reference emulator replay | Previous FPS | Shared view FPS |
|---|---:|---:|
| Exchange | 21.90 | 22.05 |
| Exchange approach, polls 1480–1994 | 19.65 | 19.84 |
| R3 through end, polls 1770–2509 | 23.52 | 23.64 |
| R2 through end, polls 2005–2509 | 24.26 | 24.30 |
| Crosscut | 23.68 | 23.80 |
| Cleft | 23.78 | 23.92 |
| Assay | 23.30 | 23.43 |

Single emulator replays measured at the emulated bus rate. The Exchange report now derives the two overlapping suffixes from the first R3 and R2 presses in tape.csv. The historical third quarter ends before the first attack. Use the R2 row to measure the melee, swap, interrupt and follow-up sequence. The new build delivered 123 of 206 complete intervals in that sequence within two refreshes. The slowest interval there was four refreshes. The entire Exchange route peaked at five.

The plain Exchange training trace counted 9,451,355 instructions in transform_loaded_joint versus 11,535,995 in the old joint helper. The new count excludes the rotation load moved to the caller. The release uses the two-window link search and leaves 8,894 bytes above the heap reserve. The Cleft, Crown, Assay and Exchange diagnostic routes passed. Physical console timing remains unverified.

### North seal visibility from the south aisle

In sealed interiors the renderer now checks up to three opaque shutters each draw. The closest shutter still bounds nearby geometry. A second shutter can hide a remote room if every opening on its facing end is covered and all other openings lie on the opposite end. Side openings, a camera inside the slab and incomplete coverage keep the room visible. The normal release stops using a shutter as soon as it moves.

The Cleft check now starts at Z 2400. It catches the previous build drawing the Weigh House at Z 2387. On Exchange the diagnostic guest logged 13,767 room 2 quads across 44 draws during simulation ticks 864–1101 before the change and zero afterward. The new run first submitted room 2 at player Z 492. All 208 host tests and the Exchange, Crown, Cleft and Assay diagnostic routes passed.

| Reference emulator replay | Shared view FPS | Facing seal FPS |
|---|---:|---:|
| Exchange, ticks 1022–1258 | 15.26 | 18.01 |
| Exchange overall | 22.05 | 22.33 |
| First R2 through end | 24.30 | 24.26 |
| Crosscut | 23.80 | 24.03 |
| Cleft | 23.92 | 24.17 |
| Assay | 23.43 | 23.69 |

Single reference emulator runs using bus time and a retrained link order. The matched 237 refreshes went from 61 to 72 flips. The first R2 through end still had 207 flips but the worst interval increased from four to five refreshes. The longest continuous stretch of late frames has moved to the opening and approach, ticks 1688–1910, with 60 flips in 223 refreshes. The release leaves 8,702 bytes above the heap reserve. Physical console timing remains unverified.

### Room geometry from a replay

Run scripts/cortex/crosscut.sh exchange with the Cleft diagnostic disc. Pass the printed replay directory as run_dir to the editor MCP tool grid_draw_report. The optional first_tick and end_tick are simulation ticks from camera-pose, including the first and excluding the end. For example, 1528 to 1754 covers the North seal opening on the facing seal Exchange replay. The server reads guest.log without rebuilding the disc or changing the scene.

Rooms are ranked by total selected quads. The first and last columns give the first and last observed submission ticks for each room. The means divide by all complete draws in the window, including draws where that room was absent. The peak line gives the player and camera positions in editor units at the highest combined quad count. A retry replaces the abandoned room list. Missing materials, refused rooms, incomplete draws and mismatched totals invalidate the report. Use a release replay for timing because diagnostic logging changes draw cadence.

On the facing seal diagnostic Exchange replay the opening covered 45 complete draws. Room 2 averaged 326.5 selected quads, 461.8 projected vertices and 249.3 packets. Its 15.6 merged quads replaced 44.7 faces on average. Another 78 selected quads per draw failed screen culling in that room. These counts identify where to test earlier visibility rejection. They do not measure cycles.

### Cleft visibility at the rib crowns

Cleft uses PSXED_GRID_FACE_BANDS=0,11,19 on top of the split-tile cook. This is a comma-separated list of unsigned bytes indexed by cooked room. Omitted rooms use zero. Set PSXED_GRID_FACE_BANDS=0 to cook with the original heights. The upper byte of RoomHeader.flags holds four two-bit adjustments for face hints 2 through 5. Each adjustment raises its bound by zero to three quarters of the interval before the next bound, with integer rounding down. The fixed midpoint between bands 3 and 4 stays in place. An earlier reader that supports all five face hints uses a conservative lower bound. No vertex, texture, light or portal data changed.

The two settings were selected from 256 candidates per room sampled along Exchange. The bridge now uses heights 412, 487, 525, 600 and 750. The Weigh House uses 207, 228, 269, 329 and 390. In the diagnostic opening window of simulation ticks 1528–1753, the Weigh House averaged 446.7 projected vertices per draw, down from 461.8. Screen rejections after projection fell from 78.0 to 67.2. Each build completed 45 diagnostic draws with slightly different sample ticks.

| Reference emulator release | Facing seal FPS | Fitted FPS |
|---|---:|---:|
| Exchange | 22.33 | 22.45 |
| Exchange from first R2 | 24.26 | 24.42 |
| Crosscut | 24.03 | 24.03 |
| Cleft | 24.17 | 24.24 |
| Assay | 23.69 | 23.74 |

These are individual bus-time runs including a fresh code placement. The unplaced test gave 21.30 FPS on Exchange. Ticks 1688–1910 gained one flip from 60 to 61. On Crosscut, intervals at or below two refreshes fell from 707 to 704 of 1,134 despite the same mean. The release has 8,126 bytes above the heap reserve, down from 8,702. Physical console timing remains unverified.

Exchange, Crown, Cleft and Assay matched all 10,122 recorded pose rows. The optional host test compare_room_packets compares commands using the cooked portals, reconstructed 320×240 views and one simplified material. Set GRID_LEVEL to grid_level.pgl, GRID_BEFORE and GRID_AFTER to the old and new chunk files for the same room, GRID_POSES to the diagnostic poses.csv, and GRID_START and GRID_END to the inclusive and exclusive simulation tick bounds. Run the following in the SDK checkout.

```sh
cargo test --manifest-path engine/Cargo.toml --locked -p psx-grid compare_room_packets -- --ignored --nocapture
```

The paired tests used ticks 864–1691 for room 1 and 1528–2239 for room 2 across the four tapes. All 6,159 room and pose pairs had identical packet streams. Some tapes follow the same route for part of the interval. The host test excludes character rendering and streaming.

### Aletha's 128×128 reflection atlas

The PS1 reflection walker now multiplies each projected normal coordinate by 127 using a shift and subtraction. The signed normal, quantization, two divisions, strip selection, authored gradient and clamp are unchanged. Other texture sizes still use the general scale. Rust's optimizer combined a first version back into a multiply, so the PS1 path uses four register instructions inside the existing Rust walker. The host comparison includes 2,400 additional 128×128 cases.

The editor profile script appends mult, div and mvmva to traffic.tsv on training runs. The first two count signed and unsigned R3000 instructions together. The third counts GTE matrix-vector commands across all parameter combinations. Each column sums execution counts in the PC word log starting at tick 610. The report excludes addresses outside the executable payload. Use the matching map, binary and word log to regenerate a table.

```sh
rustc --edition=2021 -O scripts/cortex/profile.rs -o "$run/report"
"$run/report" --traffic "$disc/Intake.map" "$disc/Intake.exe" "$run/exchange.words" > "$run/traffic.tsv"
```

In submit_facet_reflection_extent_safe, divide mult by mvmva to see multiplies per transformed normal. Both training tapes went from four to two. The remaining pair handles depth. Use instructions divided by nclip to include rejected faces in the work estimate. These ratios measure instruction traffic and exclude stall cycles.

| Plain training replay | Instructions per face before | After | SP accesses per face before | After |
|---|---:|---:|---:|---:|
| Exchange | 137.54 | 135.79 | 10.72 | 9.85 |
| Crosscut | 139.85 | 138.04 | 10.96 | 10.07 |

The diagnostic build compared all surviving reflection UVs and depth sums with the reference path. Exchange, Crown, Assay and Cleft reproduced all 10,122 prior simulation pose rows. The speed build uses a fresh two-window placement, with Cleft and Assay held out.

| Reference emulator release | Fitted bands FPS | Reflection scale FPS |
|---|---:|---:|
| Exchange | 22.45 | 22.50 |
| Exchange approach, polls 1480–1994 | 19.88 | 20.07 |
| Exchange from first R2 | 24.42 | 24.37 |
| Crosscut | 24.03 | 24.06 |
| Cleft | 24.24 | 24.31 |
| Assay | 23.74 | 23.83 |

Single replay per build at emulated bus time. The first R2 segment displayed 208 frames in both runs, taking 506 refreshes instead of 505. The maximum gap there fell from five refreshes to four, and 126 of 207 intervals met the two-refresh budget, down from 127. The release leaves 8,062 bytes above the heap reserve, down 64 bytes. Physical console timing remains unverified.

## Cleft west fin

From the low passage, walk left at the suspended ring. Follow the blue vein up two inclines, turn back along the outside ledge and use Cross at READ for Assay 08. Cross dismisses the ticket. Continue down the two panels and turn right on flat ground to rejoin the court descent. The eastern grapple and switchback still lead to Assay 07.

The western bay has a higher ceiling so the camera can see up the first incline. The outer parapet adds 704 grid units to the default 448. At the old height the motor could step onto the lip and skip part of the slope. Keep the two flat turns when editing the rises.

Run these checks from the editor repository with the corresponding Cleft diagnostic and release discs built.

```sh
CORTEX_CLEFT=1 bash scripts/cortex/crosscut.sh west
CORTEX_CLEFT=1 CORTEX_ROUTE=west CORTEX_SPARSE_SHOTS=1 bash scripts/cortex/profile.sh
```

The diagnostic replay passed ten position gates and 613 complete grid draws from the court, including a return through the counterweight. The camera arm check stays at 200. The guest reserves one more 2 KiB page and has 5,630 bytes above the 4,096 byte heap margin. The updated layout trained on Crosscut and Exchange, with all 419 placements verified.

Single release runs at emulated bus time gave 25.19 FPS on West, 24.26 on Cleft, 23.76 on Assay and 22.39 on Exchange. West polls 2518 through 3319 cover the turn, reading and rejoin. All 400 consecutive display intervals there took two refreshes (29.645 FPS). The approach still has six-refresh gaps. Compare the full runs when tuning the renderer.

### Cell selection and held camera poses

The renderer advances the X contribution to both vertical planes by one sector per column, including hidden and empty columns. Since room-local X starts at zero, only positive plane requirements can raise the left bound. In the plain Exchange window starting after route tick 1637 and ending at poll 1995, both runs showed 161 display changes. Cell selection used 6,253,906 cycles before and 5,570,587 after. The older replay ended one refresh later. This measurement includes CPU stalls.

The two-window release search placed all 382 requested functions. In single emulator runs, Exchange rose from 22.39 to 22.47 FPS, West from 25.19 to 25.28, Cleft from 24.26 to 24.36 and Assay from 23.76 to 23.87. Exchange polls 1480–1994 still took five refreshes at the 95th percentile, up from four. The release has 5,550 bytes above the heap reserve. No console timing was measured.

Five diagnostic tapes matched all 13,344 pose rows. On 1,429 paired room draws the packet and projected vertex counts matched. The grid_draw_report MCP tool and both draw comparisons now count each completed draw while a message holds a single pose. The West replay includes 92 complete draws at ticks [2847, 3050). A changed packet count on the second draw at tick 2847 fails the comparison.

For a byte comparison between renderer builds, keep a copy of the psx-grid unit test binary from each build. Both must include GRID_PACKET_TRACE support in the ignored compare_room_packets test. Build with `cargo test --manifest-path engine/Cargo.toml --locked -p psx-grid --lib --no-run` in the SDK. Run this in the editor with the Cleft generated directory and a diagnostic replay directory.

```sh
bash scripts/cortex/compare-packets.sh "$before" "$after" "$generated/grid_level.pgl" \
    "$generated/stream_chunks/room_004.psxc" "$run/poses.csv" 1528 1754
```

The four-room comparison covered 12,815 room and pose pairs using reconstructed views and a shared test material. All 91,622,744 bytes matched including tick and length headers. This comparison excludes character rendering, CD residency and the live GPU.

### Measuring a stance swap

The Cortex MCP server exposes `route_cadence` for a saved release run. Pass the directory printed by `scripts/cortex/profile.sh` as `run_dir`. Use controller polls for this tool. Use camera pose ticks for `grid_draw_report`.

| Exchange segment | first_poll | end_poll (exclusive) |
|---|---:|---:|
| Weigh House approach | 1480 | 1995 |
| Horizon to Zenith | 2100 | 2172 |
| Zenith to Horizon | 2270 | 2342 |

The tool counts display changes over the logged bus time at 33,868,800 cycles per second. A poll may appear on several refreshes and the final poll can occur after the last completed refresh. Check the reported bounds. Only intervals with both display changes inside the requested range enter the histogram and longest-gap measurement. The initial row at cycle zero is excluded. A 72-poll sample can move by almost one FPS from a single additional flip. Compare full routes alongside individual actions.

### Stance flight

The renderer now derives the boundaries between waiting, moving and landed facets once per draw. It inverts both fixed-point rounding steps used by the scarf. Only travelling shards need an exact flight age and easing factor. Before landing begins, alternate faces that emit neither wire nor shards skip the projection lookup. The 72-tick swap and gameplay timing are unchanged.

For crystal stances the wire uses three quarters of each channel rounded up. A full parry flash still reaches the stance colour. Other materials keep the original one-third tint. The reference packet test compares the optimized draw with the previous algorithm using the same palette. A separate test checks flash headroom and fallback colours.

For a fresh layout, set `CORTEX_STANCE_WINDOW=1` when running `scripts/cortex/search-cleft.sh`. This adds an Exchange trace from refresh 2260 to poll 2145 to the bridge and approach traces. The release uses the first swap for training. The other routes remain separate.

In the plain builds, from refresh 2167 through 2667 on Exchange, the player draw closure used 13,468,675 cycles before and 12,707,010 after the change. These are measured samples of the entire closure. The replay displayed 196 and 198 frames respectively, with the first sampled poll differing by one. Five diagnostic tapes matched all 13,344 simulation poses. Across 1,752 paired room draws the packet counts and projected vertex counts matched.

The release build placed all 499 sections as planned. These are single reference emulator runs measured in FPS over bus time. Small differences need repeat runs before attributing them to a specific change.

| Route | Cell stride | Stance flight |
| --- | ---: | ---: |
| Exchange | 22.47 | 22.58 |
| Exchange from first R2 | 24.35 | 24.94 |
| West | 25.28 | 25.20 |
| Cleft | 24.36 | 24.29 |
| Assay | 23.87 | 23.82 |

The isolated western loop held 29.645 FPS across polls 2518 through 3319. The two stance windows averaged 22.74 and 23.55 FPS. Sustained 30 FPS remains open.

### Camera room reuse

The object, actor and room passes can share the last successful observer lookup when all three world coordinates and the resident epoch still match. A hit uses the existing room hint, which wins ties on overlapping floors. A read-only query for a different eye leaves the hint alone. The eviction test checks both cases.

On the plain Exchange build, starting after refresh 2167 through poll 2510, the lookup took 6,041,884 cycles before and 5,464,348 including the cache helper after. Both samples began at poll 2008 and displayed 198 and 199 frames respectively. A separate experiment splitting the hinted column check out of the search raised the combined cost to 6,706,807 cycles and was discarded.

The release used a fresh layout with CORTEX_STANCE_WINDOW=1. All 498 placements matched, with 5,310 bytes left above the heap margin. The figures below compare single reference emulator runs and include the change of layout.

| Route | Stance flight FPS | Camera room reuse FPS |
| --- | ---: | ---: |
| Exchange | 22.58 | 22.77 |
| Exchange from first R2 | 24.94 | 25.12 |
| West | 25.20 | 25.36 |
| Cleft | 24.29 | 24.48 |
| Assay | 23.82 | 24.00 |

With facet verification enabled on both size-optimized diagnostic discs, all 13,344 simulation records matched across Exchange, West, Cleft, Assay and Crown. The 1,691 paired room draws agreed in packet and projected vertex counts. Match the reflection verification feature before comparing pose logs because it changes diagnostic timing. The Exchange approach from poll 1480 to 1995 still averages 20.15 FPS.

### Paired grid reads

Queueing a quad on the PS1 now takes two aligned index loads. Straight packet emission reads the indices and texture coordinates in pairs and reads each depth with its outcode. The format, corner order and material rules stay unchanged. The CPU still masks each UV independently after adding the page origin.

For the plain Exchange builds, use CORTEX_CYCLES_FROM=1637 and CORTEX_CYCLES_STOP=1995. Both runs covered refreshes 1638 through 2153 and polls 1479 to 1996 with 163 flips. The combined select_quads and two emit_straight costs fell from 22,580,237 to 21,359,468 cycles. RAM load stalls in those functions fell from 10,188,902 to 8,521,344 cycles.

The host packet comparison matched every word for bridge and Weigh House over simulation ticks [1480, 1995). Use stream chunks 003 and 004 for grid rooms 1 and 2. The five diagnostic routes matched all 13,344 poses and all 1,766 shared room draws agreed on packet and projected vertex counts.

Single reference emulator release runs with the new link order gave these bus-time rates. The isolated West loop held 29.645 FPS. The executable and disc image matched a second build byte for byte. All 536 placements matched with 4,942 bytes free above the heap margin.

| Route | Camera room reuse FPS | Paired reads FPS |
| --- | ---: | ---: |
| Exchange approach | 20.15 | 20.26 |
| Exchange | 22.77 | 22.92 |
| Exchange from first R2 | 25.12 | 25.17 |
| West | 25.36 | 25.48 |
| Cleft | 24.48 | 24.64 |
| Assay | 24.00 | 24.13 |

### Suspension mark

The automatic north seal at the end of the bridge now shows the suspended stone, interrupted ring and luminous filament seen again beyond the court. The East sluice shortcut keeps its horizontal light. The mark is an embossed image on the two broad faces of the existing moving slab. Its edges retain the steel texture. The exterior view and playable ledges are in the Cleft.

The Cleft generator writes seal.psxt from editor/crates/psxed-mcp/examples/cleft/seal.rs. Run the cleft example tests with traversal enabled in the editor overlay. The 64×64 four-bit indexed material costs 2,128 additional bytes of linked memory. The release retains 2,814 bytes above the heap margin. All 529 code placements matched.

Crown, Exchange, Assay, West and Cleft passed their diagnostic checks. The reference emulator displayed 796 frames across Exchange in both builds, averaging 22.91 FPS with the new texture. The bridge approach measured 20.30 FPS. On Crown the launch at simulation tick 1983 reached the arch at 2026 and landed at 2157. Use the same input tape from the start to check the uninterrupted approach, gate lift, latch and landing.

## Cleft approach and split stone

The Cleft generator places a closed 14-triangle basalt crown over the low passage. Its tip meets the sector ceiling. The sector supplies collision. The distant ring is still painted. Check the return view from the west shelf as well as the descent when moving the crown.

Use MCP `get_node` on `Cleft / approach`. The trigger starts at court floor Y 3840 and extends upward. Its near edge is Z −17120 in editor units (−1070 in the replay). Raising its base can delay activation until Aletha climbs the sill even if the volume extends far into the court.

The Cleft and West threshold checks require room 3 to draw between Z −1070 and −1180 on approach, stay hidden behind the closed shutter, and draw again on return. The first submission moved from simulation tick 2147 to 2077. On the reference emulator the Cleft route went from 24.63 to 24.39 FPS and Exchange went from 22.91 to 22.88 FPS. The linked build had 2814 bytes of heap headroom beyond the 4096-byte margin.

## Constant joint translations

The SDK decoder shares translation sampling between full poses and translation queries. Zero total axis width means the three signed minima already hold the translation before the clip shift. A constant playback rate alone does not establish this. The Cleft cook contains 328 such descriptors among Aletha's 780 and 128 among the enemy's 374.

The former placement bound 97.2% of profile instructions, below the 98% gate. Regenerate with CORTEX_CLEFT=1 for train-layout.sh and CORTEX_STANCE_WINDOW=1 for search-cleft.sh. The replacement binds all 471 profiled functions and places all 536 ordered functions at their predicted starts. Use the matching SDK working tree with the editor overlay.

The standalone comparison sampled both translation paths against the previous decoder at each Q8 position through the last frame of 49 clips, matching 10,783,878 joint samples. The verification disc matched 13,344 simulation pose records across Cleft, West, Exchange, Assay and Crown. The reference emulator measured 22.98 FPS on Exchange and 24.43 on Cleft, up from 22.88 and 24.39. The share of display intervals within two refreshes rose from 50.25% to 50.82% and from 63.42% to 64.02% respectively. Both still peaked at five refreshes.

## Grid packet emission trials

The host compare_room_packets test now renders each input twice, checking the suffix of a descending arena against the prefix of an ascending one. The optional GRID_PACKET_TRACE still writes one forward stream per sample. Use the same room as GRID_BEFORE and GRID_AFTER for comparisons between SDK builds.

For Cleft, Exchange, Crown, West and Assay, compare room_003.psxc at ticks [864, 1692) and room_004.psxc at [1528, 2240). Add room_005.psxc at [2080, 2900) for Cleft, West and Assay. Across the 10,106 sampled views, both trials matched the constant-track build byte for byte with the host test material. Samples include repeated poses and shared approaches.

Combining the two arena directions into one packet loop freed 4528 bytes. Exchange fell from 22.98 to 22.80 FPS and Cleft from 24.43 to 24.28 FPS. The median Exchange interval rose from two refreshes to three. Keep separate loops.

The second trial marks shared vertices during projection. A polygon entirely inside X −352 through 671 and Y −136 through 375 fits the GPU span limits. Polygons extending beyond this rectangle retain the exact test. On the three-window placement, projection and straight emission together fell from 78,816 to 76,100 instruction samples on Exchange and from 95,616 to 92,886 on Cleft. Both routes displayed the same number of frames as before. The verification build matched 13,344 simulation records and 1,940 paired room draws across the five routes.

The selected layout also uses the Exchange pressure window. For this search, pass the traces in pressure, bridge, combat, stance order to psoxide-pgo search with --threads 3 --passes 4 --top 48 --offsets 7. Cleft stays out of training. The release bound 470 of 470 profiled functions and matched all 526 predicted addresses. It retains 2814 bytes beyond the heap reserve.

On single reference emulator runs, Exchange delivered 800 frames at 23.03 FPS and Cleft delivered 1073 at 24.47 FPS, two extra frames apiece. The share of intervals at most two refreshes long went from 50.82% to 51.44% and 64.02% to 63.99% respectively. Both paths still peaked at five refreshes. Projection and straight emission used 76,597 and 93,422 instruction samples respectively across those routes.

## Character joint transforms

For a Q12 scale below 2048 and translations in [−65536, 65535] on all axes, the view transform can multiply each coordinate directly and shift by 12. Negative translations retain floor rounding. The transposed matrix uses the existing half-unit bias. The wider path handles the remaining cases and now computes unsigned magnitudes so rounding the extreme signed inputs cannot overflow.

Run psx-engine's compact_joint_matches_wide_transform_at_scale_and_position_limits and joint_quantization_handles_full_range_and_rounds_ties_away_from_zero tests. With verify-facet-reflections enabled, the guest also checks compact matrix and translation inputs against the general calculations. Exchange, Cleft, Crown, Assay and West matched 13,344 recorded simulation poses. Across 2,121 paired room draws both packet and projected vertex counts matched.

For an instruction comparison, run train-layout.sh with CORTEX_CLEFT=1. In the unplaced Exchange traffic.tsv, four MVMVA operations represent one transformed joint. The previous transform_loaded_joint used 9,718,561 instructions across 28,293 joints. The new one used 5,694,385 across 28,615 joints. This reduces instructions per joint from about 343 to 199 and multiplies from 18 to 12. Neither training route used transform_wide_joint.

For placement, run search-cleft.sh with CORTEX_PRESSURE_WINDOW=1 and CORTEX_STANCE_WINDOW=1. The release bound all 472 profiled functions and matched all 536 predicted addresses. It costs 416 bytes and leaves 2,398 bytes of heap beyond the 4,096-byte reserve.

On the reference emulator, Exchange went from 23.03 to 23.21 FPS and Cleft from 24.47 to 24.61 FPS. Display intervals of two refreshes or less rose from 51.44% to 53.29% and from 63.99% to 65.12% respectively. Each run gained six displayed frames. The slowest Exchange window at ticks [1700, 1800) still displayed 25 frames, and the longest run of late intervals lasted 188 refreshes, up from 184.

## Vertical room guard

For sealed 320×240 play, the room-local frustum uses four pixels of vertical overscan. Keep the sixteen-pixel horizontal guard. A trial narrowing both axes lost visible bridge packets at nine sampled poses starting at tick 1114. The world, object and streaming tests retain their existing frusta. No camera, model or level data changed.

To compare the guards, use the compare_room_packets test with GRID_AFTER_VERTICAL_MARGIN=4, GRID_BEFORE and GRID_AFTER set to the same chunk, and the tick windows from Grid packet emission trials. Both directions matched on all 10,106 room views using the host test material. On the five diagnostic routes, all 13,344 simulation poses matched. Among 1,582 paired draws, 982 projected fewer vertices and none projected more. The total fell from 287,689 to 275,476. Packet counts agreed throughout.

Train the layout with CORTEX_CLEFT=1 and search with CORTEX_PRESSURE_WINDOW=1 and CORTEX_STANCE_WINDOW=1. The release bound all 472 profiled functions, matched all 522 predicted placements and left 2,254 bytes over the heap reserve. Reference emulator Exchange improved from 23.21 to 23.31 FPS and Cleft from 24.61 to 24.73 FPS. At most two refreshes elapsed on 53.34% and 66.39% of the respective intervals. The slowest Exchange window still displayed 25 frames over ticks [1700, 1800).

## Comparing slow and smooth views

Run `make cortex-mcp` and use `route_pressure` on the directory printed by the Cortex release profiler. The tool reads route.csv and window-samples.tsv from the same run. The profiler now writes the sample table even if a sparse capture lacks a timeline thumbnail. Choose two different complete 100-refresh windows by their first emulator tick. For Exchange use `reference_tick=800` and `target_tick=1700`, then repeat with `reference_tick=2400` to compare the fight with the approach.

The vertical guard release gave 50, 25 and 44 flips at ticks 800, 1700 and 2400 respectively. These are instruction samples. Use the cycle trace to measure stalls. The windows show different parts of the level, so this comparison helps locate work but cannot measure the benefit of a code change.

| Group | Samples per refresh at 800 | At 1700 | Samples per flip at 800 | At 1700 |
|---|---:|---:|---:|---:|
| Grid render | 108.74 | 118.14 | 217.48 | 472.56 |
| Collision and walk | 57.54 | 93.19 | 115.08 | 372.76 |
| Models | 85.56 | 92.82 | 171.12 | 371.28 |
| Reflections | 52.90 | 25.95 | 105.80 | 103.80 |
| Pad | 31.31 | 32.37 | 62.62 | 129.48 |

The per-refresh columns distinguish repeated fixed work from work tied to a displayed frame. Controller polling stays close to 32 samples per refresh. In contrast, ray_tree_cell rises from 3.74 to 11.27. Check the same simulation poses and collision results before keeping changes to the tree walk.

### Basalt fragments in Gallery

The hanging arch now consists of four closed shards. Each has a front and back ridge with two tapered light facets. The lowest shard stays fixed relative to the moving grip. The three upper stones oscillate independently. A ready drop turns the grip light pale gold. Bare sockets below authored arches keep the small targeting crystal.

The guest uses a copy of the vault texture in `engine/examples/editor-playtest/src/arch-basalt.psxt`. After changing the Cleft basalt generator, compare this file with `projects/cortex-cleft/basalt.psxt` and update the guest copy. The opaque 64 by 64 texture uses the room upload queue. Before it arrives, the geometry and light still render in flat shades. This fallback also applies to projects that assign asset ID 65505.

Gallery uses both lighter gameplay models. Keep the full-resolution inputs for baking. [Prism](model-study/PRISM.md) describes the skirt checks. [Sifter](model-study/SIFTER.md) is a separate design study.

On the reference emulator, the placed build recorded 834 flips over 2060 ticks on Exchange (24.00 bus FPS), 1149 over 2799 on Crosscut (24.34) and 29.29 after poll 2005 on Exchange. The bridge still measures 18.50. The previous placed build with full meshes averaged 22.92 on Exchange. These are combined model, rendering and placement changes. Crown, Plunge, Exchange and Answer retained all 8,963 recorded simulation poses across the arch change. The diagnostic charged drop connected on tick 2159.

### Comparing the Gallery grapple and drop strike

Run both inputs on the same Gallery release. Use the archived cue, binary,
map and executable together when setting CORTEX_DISC_DIR.

```sh
for route in crown plunge; do
    CORTEX_ROUTE="$route" CORTEX_CYCLES_FROM=2100 CORTEX_CYCLES_STOP=2174 \
        bash scripts/cortex/profile.sh
done
```

The start is a display tick and the stop is a controller poll. Check the
reported first and last polls, complete ticks and buffer flips. Divide the
costs.tsv rows by the flip count to compare work per displayed frame. The
two tapes have different camera coverage, actor visibility and attacks.
Their difference is useful for prioritising work but does not isolate the
cost of one gameplay action. For a renderer comparison, repeat each tape
on both builds with the same link policy and compare like with like.

The 14 December 2026 depth experiment left-aligned the Q30 scale once
per model to take the high product word on each triangle. In the plain
link the plunge replay went from 85 to 86 flips and crown stayed at 96.
With each release trained on crosscut and exchange and placed using the
four search windows, plunge stayed at 89 and crown went from 99 to 98.
The runs cover 230 or 231 refreshes. The one-frame difference is too small
to establish a speedup. Keep the previous depth mapping and Gallery layout.

The original placed build spent about 168k cycles per displayed plunge frame
in submit_textured_model_geometry_impl and its closures, compared with 86k
in crown. The combat face loop loaded three corner words and three projected
positions for each of 37,699 triangles. Only 18,207 survived to load depth.
Look at vertex reuse before spending more time on per-survivor arithmetic.

### Shared edges, offline check

[edges.rs](model-study/edges.rs) checks a candidate replacement for the
predecoded face stream. Run from the editor checkout after building psx-asset.

```sh
rustc --edition=2021 -L dependency=target/debug/deps \
  --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" \
  docs/cortex/model-study/edges.rs -o /tmp/cortex-edges
/tmp/cortex-edges assets/models/cortex-characters/{artigli-cleft,aletha-cleft,sifter}.psxmdl \
  projects/cortex-gallery/assets/models/{enemy_reduced/heavy,light_body_v1/light_clawless}.psxmdl
```

Two triangles can share two corner words if the edge reverses and both
UVs and the palette match. The tags restore the original corner order.
Keep separate culling, depth and packet submission per triangle. Never
pair across parts. Clawless has 46 faces outside its part ranges, counted
at full size. All five streams decode exactly.

| Mesh | Pairs | Original bytes | Packed bytes |
|---|---:|---:|---:|
| Artigli Cleft | 165 | 4812 | 3492 |
| Aletha Cleft | 0 | 4608 | 4608 |
| Sifter | 104 | 3276 | 2444 |
| Heavy | 263 | 7572 | 5468 |
| Clawless | 175 | 5484 | 4084 |

These are face words alone. Runtime savings depend on the price of tag
decoding and holding shared screen coordinates across the first triangle.
Bypass the decoder for Aletha. Measure a paired walker on the same plunge
and crown replays before changing the format used by the game.

### Runtime edge and arch trials

The paired-face trial tagged the frequent (A,B,C) then (A,D,B) case at
load time. It kept full records for the general walker, but the fast
backface walker skipped the two redundant corner and position reads.
On plunge, face-loop RAM stalls fell from 1,696,580 to 1,450,195 over
the sampled window. The extra instructions and code footprint consumed
the savings. Plain link flips fell from 85 to 83 on plunge and 96 to 95
on crown. The game retains the original face decoder.

The arch trial put one scratchpad stack around the four stones of each
visible arch. The first call tree took 1,128 bytes. Inlining draw_shard
reduced that to 1,016 bytes, still over the guard's 1,004-byte limit.
Projecting directly into the ten corner slots and checking screen Y at
the same time brought it to 928 bytes in the plain release. The test
remains equivalent for corners behind the near plane. A stone with no
projectable corners is skipped, and a corner on row zero keeps the stone.

The arch pass includes draw_hook_beacons_world, its closures and all
hook_signposting symbols. Plain link cycles per displayed frame fell
from 55,341 to 40,530 on plunge and 83,196 to 58,935 on crown. The
whole scene gained one flip on each short replay. This measures the
guest in the reference emulator. Both projects use the same four
stones, texture, lighting, oscillation and targeting rules.

Gallery release with the arch stack and a fresh four-window placement,
14 December 2026. All 471 profiled functions bound. The linked arch path
uses 928 bytes. Plunge ticks 2101–2330 went from 89 to 90 flips, crown
ticks 2101–2331 from 99 to 100. The release arch costs per frame fell
from 51,660 to 39,526 and 76,503 to 57,218 cycles respectively.

For the longer approach use the route.csv rows with port1_polls from
965 through 2172 inclusive. Divide the sum of display_start_changed by
the sum of bus_cycle_delta and multiply by 33,868,800. Plunge went from
20.94 to 21.25 FPS and crown from 21.42 to 21.71. Both still had a
five-refresh frame gap. Single emulator runs, no hardware timing.
Intake.bin SHA-256 is 906cf76a3ea2fa7641774e0ced89af4a958b562094ab5db5b504d985fe290566.

### Decoder footprint and matched replays

On 14 December the original release map showed joint_pose and joint_pose
(.55), each 0x9bc bytes. Keeping the function out of line leaves one copy.
After retraining the release, __heap_start moved from 0x801e3cf8 to
0x801e2998, freeing 4,960 bytes in total. This includes other changes in
generated code and placement. Short plunge and crown stayed at 90 and 100
flips. Starting at poll 965 through poll 2172, plunge still displayed 433 frames in
one more refresh, and crown through poll 2171 stayed at 442 over 1,207 refreshes.
Intake.bin SHA-256 is 14b1835e0f2bd571a7c95f4a537ba5a16eb3ef36b3495232e446595f12ce448c.

Keep the descriptor reads unchanged. Testing four aligned loads showed
that reducing RAM stalls could cost more in instruction fetch. On the
unplaced plunge replay, the single decoder's RAM stalls per displayed
frame fell from 14,536 to 13,111 but instruction-cache stalls rose from
10,732 to 12,457. That experiment is excluded from the release.

For an A/B test call route_cadence with run_dir for the candidate,
reference_dir for the baseline, first_poll 965 and end_poll 2173 for plunge or 2172 for crown. Both
directories need route.csv and identical tape.csv files. Both must
record the first and last included poll. If either boundary was skipped,
choose a nearby poll recorded in both logs. Check the emulator hash in
inputs.sha256 separately and review gameplay when changes can affect
the path taken. Matching inputs alone cannot guarantee matching scenes.

### Gallery north seal and bridge cost

The 14 December Gallery release inherits the Cleft pressure door design.
Gallery and Cleft now share the assembly in
`editor/crates/psxed-mcp/examples/cleft/north.rs`. Gallery adds it at the
end of generation and Cleft preserves all three nodes on import. The
trigger, moving solid and door logic remain editable. Changing the panel
to glass or punching a hole through it invalidates opaque shutter culling.

To keep all three rooms resident with the extra panel, the Gallery
launcher, MCP configuration and disc cook enable joined tiles, 70 percent
of the replacement table, repeated tiles and face bands 0,11,19. The
room pool occupies 102 pages (204 KiB). The streaming radius is unchanged.
Reload the editor and restart the Gallery MCP server after updating its
environment. The shipping build uses the fast scratchpad arch pass.
Camera logging uses the ordinary stack because the size profile needed
1,016 bytes of a 1,004-byte stack.

Paired release runs from route_cadence, using recorded endpoints common
to both discs, a fresh four-window placement per disc and matching input
tapes. These measure the combined room cook, door and code placement on
the emulator. The earlier disc has SHA-256 beginning 14b1835e.

| Route | Polls inclusive | Previous FPS | Seal FPS | Longest gap, refreshes |
|---|---|---:|---:|---:|
| Exchange bridge | 952–1165 | 17.92 | 20.68 | 5 → 4 |
| Plunge | 967–2172 | 21.22 | 23.48 | 5 → 4 |
| Crown | 967–2171 | 21.70 | 23.96 | 5 → 4 |

For either grapple tape the traversal check reads committed room lists
after retries. It rejects room 2 on the closed approach and requires a
draw of that room before the player crosses Z 320. Keep the two grapple
landing checks, the charged drop and the Crosscut return in the test set.

Size-profile camera logging on the final source hid room 2 for 169
committed approach draws on both tapes. The first court draw occurred
on tick 1527 at Z 495. Plunge landed on tick 2153 and hit on 2159.
Crown landed on the upper walk on 2157. Both stayed grounded for the
required 30 ticks. Release Intake.bin SHA-256 is
9923537abfa0838ec66dfe3dab6d7bc9d10ecadf361187d81894120471a8dbf3.

### Gallery bridge visibility cache

The bridge has 36 wall runs. Each of three resident cache slots now
holds 48 instead of 32, using 96 extra bytes total. Overflow still
falls back to scanning the grid. Keep the matching Gallery link order
when cooking this revision. It binds all 472 profiled functions.

Paired emulator results against the Seal release above, using common
recorded endpoints on each tape. Both builds have independent code
placement. The comparison includes its effect on instruction stalls.

| Route | Polls inclusive | Seal FPS | Cache FPS | Gaps ≥4 refreshes | Longest gap |
|---|---|---:|---:|---:|---:|
| Exchange bridge | 952–1167 | 20.59 | 20.94 | 7 → 6 | 4 → 4 |
| Plunge | 966–2167 | 23.46 | 23.63 | 34 → 28 | 4 → 5 |
| Crown | 966–2171 | 23.94 | 24.14 | 29 → 25 | 4 → 4 |

Investigate Plunge polls 1949–1954 for the five-refresh interval.
The diagnostic builds matched poses, packet counts and projected vertex
counts for 1,771 paired room draws across all four tapes. Both grapple
routes hid the court for 174 committed approach draws and first showed
it at Z 489 on tick 1529. Landings and the charged drop retained their
previous ticks. Gallery Intake.bin SHA-256 is
8fa7e3f25287508fec19cd5b848f1f3020617f2506738af894d199be1953b3ac.

### Sloped ceilings and grapple pacing

Tree collision scans can reuse flat floor samples when the body's highest
swept point stays at least three units below every ceiling corner. Split
levels and sloped floors retain per-sample checks. Extra spans, walls and
planes keep their existing tests. The editor and disc overlay include
`collision/scan.rs`. The independent grapple memo experiment was discarded.

Use the pressure and stance windows above with `CORTEX_DEEP_SEARCH=1`
for the eight-pass placement search. All 475 profiled functions bound.
The disc SHA-256 is b6683b020d68a9ba652cbb1e7d94b70436f12bfe191e307bb5286ad30ad04565.
Paired emulator results against the 48-run cache release include code
placement. The longer windows below include the approach and recovery.

| Route | Polls inclusive | Previous FPS | New FPS | Frames before → after |
|---|---|---:|---:|---:|
| Exchange | 693–2509 | 25.76 | 25.86 | 790 → 793 |
| Plunge | 693–2339 | 24.57 | 24.75 | 683 → 688 |
| Crown | 693–2338 | 24.90 | 25.06 | 692 → 696 |
| Exchange bridge alone | 952–1167 | 20.94 | 20.94 | 77 → 77 |

The five-refresh Plunge gap at polls 1949–1954 disappeared. All three
routes still have a five-refresh gap at 936–943. To profile the entry
use `CORTEX_ROUTE=exchange CORTEX_CYCLES_FROM=1096 CORTEX_CYCLES_STOP=943 bash scripts/cortex/profile.sh`.
The capture ends before the next flip. The four diagnostic tapes passed
with matching poses and equal packet and vertex counts across 2,258
paired room draws. The door hid the court for 173 draws and first showed
it at Z 492 on tick 1528. Both landings and the charged hit retained
their simulation ticks.

### Bridge buttress visibility

The renderer skips a transverse shadow caster when the full run is
surrounded on both sides by solid cells. A partial opening breaks the
test. The longitudinal strips still cast individually. This only removes
casters, so it can expose additional cells but cannot newly hide a cell.
An earlier rectangular projection changed the side-route command stream
and was discarded.

The SDK replay with the same test material, three rooms and 2,547
Crosscut poses per room matched all 8,644,600 GPU words. Use chunks
002 through 004 in the generated Gallery directory for room IDs 0–2.
The compare-packets script now reports the first differing tick, sample
and zero-based word offset, even when a length change realigns later
frames. In diagnostic replays 2,157 paired draws matched packet and
vertex counts. Crosscut, Exchange and both grapple checks passed.

On the plain builds, bridge shadow work fell from 35,871 to 26,601
cycles per flip. The release uses the eight-pass placement with all
474 profiled functions bound. Matching emulator tapes compared with
the sloped-ceiling release gave the following results.

| Route | Polls inclusive | Previous FPS | Current FPS | Intervals over two refreshes |
|---|---|---:|---:|---:|
| Exchange | 693–2509 | 25.86 | 25.96 | 210 → 206 |
| Plunge | 693–2339 | 24.75 | 24.86 | 245 → 242 |
| Crown | 693–2338 | 25.06 | 25.11 | 232 → 228 |
| Exchange bridge | 954–1167 | 20.96 | 21.06 | 56 → 55 |

The shared entry gap still spans five refreshes between polls 938
and 945. Use CORTEX_CYCLES_FROM=1098 CORTEX_CYCLES_STOP=945 for the
lead-up on Exchange. Disc SHA-256 is
baa9d6725ac3b4460af90be371c0a65fa0164522d7f8d2ed413c67bdebfcf28d.

### Arch material preload

The disc now requests the arch basalt after loading runtime models in
levels with hook points. It leaves authored IDs alone and retains lazy
loading if the queue or texture space is full. The shared upload queue
and the input schedule are unchanged.

The release build with retrained code placement removes the five-refresh
pause at the entrance. The maximum on all three matching tapes fell to
four refreshes. Each tape had one additional interval over two refreshes.
All 9,695 diagnostic camera samples matched across four routes, as did
packet counts for 2,109 paired room draws.

| Replay | Controller polls | Previous emulator FPS | Preload FPS |
|---|---|---:|---:|
| Exchange | 693–2509 | 25.96 | 25.96 |
| Plunge | 693–2339 | 24.86 | 24.86 |
| Crown | 693–2338 | 25.11 | 25.13 |
| Exchange bridge | 951–1167 | 21.12 | 21.04 |

Profile the next four-refresh gap on Exchange with
CORTEX_CYCLES_FROM=1166 CORTEX_CYCLES_STOP=1013.
Disc SHA-256 is
e4a27fad1bffae96b7ff1dabb7aca3e7aecc47d325039efd013ac65d0671e391.

### Floor marker visibility

Test the upper face of a world object's bounds before its centre. The dash
pickup's bounds run from Y 225 to 241 across the floor at 240. From the
actor's feet, four blocked samples used to precede the first clear one.
The same seven points are available to the camera and the interaction
prompt. No change to interaction range or geometry.

The offline CPU report now emits entries.tsv and a sortable Entry hits
column in costs.html. These count executions of the first mapped instruction
per symbol, including jumps back to it. A trace starting within a function
can show costs with no hits. At ticks 1163–1173 in the initial experiment
line_of_sight went from 73 entries to 17. Placement changes frame timing,
so compare the final disc using shared controller polls.

| Replay | Controller polls | Previous emulator FPS | Upper face first |
|---|---|---:|---:|
| Exchange | 693–2509 | 25.96 | 26.29 |
| Plunge | 693–2339 | 24.86 | 25.26 |
| Crown | 693–2339 | 25.11 | 25.54 |
| Exchange bridge | 951–1165 | 21.14 | 21.96 |

The bridge peaked at three refreshes per frame, previously four. Across
four diagnostic routes, 9,695 camera records matched and 2,219 paired
room draws agreed on packet and projected vertex counts. The next shared
four-refresh gap ends at poll 1540. Start a few ticks before 1694.
Disc SHA-256 is
fcf80567b30c7acbf6ded39f81f3d9f948bd56b7a248e3e8fb066cef8b0c0251.

### Gallery rising door check

Keep rising-shutters opt-in for now. On the Gallery grapple replays
the first court submission used 36 selected quads and rose to 336.
The ordinary build selected 329 immediately. All four diagnostic pose
logs matched. In the release Exchange replay the display interval at
the opening fell from four refreshes to three but the full run had
one fewer flip between route ticks 851 and 2667. The shipped Gallery
layout still targets opaque-shutters.

To check a rising-shutters diagnostic disc, set CORTEX_RISING_SHUTTERS=1
for both the build and the plunge and crown runs of scripts/cortex/crosscut.sh.
The traversal checker requires a partial reveal before crossing and compares
the first committed court draw with the open view. The ordinary disc fails
this extra check by design.
