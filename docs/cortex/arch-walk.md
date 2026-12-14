# Arch foot and sorting station replay, 13 December 2026

The shipped editor configuration at 46855ebd pins SDK f05e13c6 and emulator 2e795ddd. The guest used the default release feature `cd-stream-bench`. Both test discs passed the link heap guard and the SDK shipping gate. Each ran in the editor's headless emulator with a poll-bound controller tape. This measures emulator output only.

## Results

| Scene | Flips over 300 VBlanks | Nominal fps at 60 Hz | Longest observed interval |
|---|---:|---:|---:|
| Rib hall control | 150 | 30.0 | 3 VBlanks |
| Arch foot | 118 | 23.6 | 4 VBlanks |
| Sorting station, project 30fedced | 88 | 17.6 | 5 VBlanks |

The tape taps Cross during the first 450 controller polls, then holds the left stick forward for 300 polls. The measurement starts at the first route tick with 450 polls and counts display-start changes over the remaining 300 VBlanks. The first interval in the summary can be partial. The arch and sorting replays each produced byte-identical route logs on repeat runs. Moving the sorting CUE and BIN together and updating the CUE filename reference also reproduced the final image.

* The checked-in arch study spawns in the disconnected rib hall. Measuring it unchanged gives the control figure. For the arch test, a private copy restores the November spawn at [68480, 64, 58500]. The starting view looks down at the sand. Aletha walks up against the rock, which fills the view. The first vista needs a different approach or camera framing. No distant-to-near handoff was exercised.
* The sorting station starts with Aletha facing the camera. She turns and the scarf comes into view as she walks down the channel. A TAKE prompt appears by the yellow stripe. The walk ends at the closed back of the cradle. No pickup input, stair climb, enemies or return path are tested. The measurement includes standing against the wall.
* Subsystem timing is unavailable on the stock guest. The optional `emulator-telemetry` build at this pin failed to compile at `game_logic_runtime.rs:1628` because the diagnostic references a removed `PlayerDefence.pose` field. No guest patch was used to obtain these numbers.

## Replay an existing disc

From the editor root, use a new directory for the output. The example uses the existing MCP route, capture and cadence tools. Its output includes the tape, the raw route log, five native PNGs closest to the requested polls, the final display, and a text summary.

```sh
cargo build --locked -p psoxide-emulator --features editor
cargo run --locked -p psxed-mcp --example arch-walk -- \
  target/debug/psoxide-emulator /path/to/sorting.cue /tmp/sorting-walk-new
```

## Rebuild the arch guest

In a clean editor checkout with bootstrapped dependencies, prepare a sibling project to preserve relative asset links. The normal disc builder rewrites the checkout's generated guest files and build products. Do not run two disc builds in the same checkout at once.

```sh
set -eu
study=$(mktemp -d projects/arch-walk.XXXXXX)
ln -s ../graybox-reach/assets "$study/assets"
sed '/name: "Aletha (Player)"/s/3840.0, 64.0, 14200.0/68480.0, 64.0, 58500.0/' \
  projects/arch-mesh-study/project.ron > "$study/project.ron"
grep -q 'name: "Aletha (Player)".*68480.0, 64.0, 58500.0' "$study/project.ron"
EDITOR_PLAYTEST_FEATURES=cd-stream-bench target/debug/psoxide-emulator \
  build-project-disc --project "$study"
cargo run --locked -p psxed-mcp --example arch-walk -- \
  target/debug/psoxide-emulator "$study"/baked/*.cue "$study/replay"
```

The recorded run used an isolated copy of the pinned tools and generated directory, the staged guest build and mkisopsx with volume PSOXIDE. The standard editor builder may give a different image hash because it derives the volume ID from the project. Check route and display output before comparing timing.

## SHA-256 receipts

| Item | Digest |
|---|---|
| Shared tape | `674ddd39f59a91273da5de7c00afc83baf89e038b7a422a0420f45f632d5758e` |
| Arch project with restored spawn | `3270cce77a494e127861c3c98e59b20d7380e2d560ebc5891d2b738259e2f139` |
| Arch BIN | `fa603177715b41ca4f3e9f92ee99d821f49f4338f52002e6407216db487a7106` |
| Arch route CSV | `95bae924891d7e30ff415151b0d28549fd1a2088de49675df9759ca6c9361260` |
| Sorting project | `e4c3b54933ca7a88133887581cd6bb6899d48dea2ce85b31d9152d87df6e52cd` |
| Sorting BIN | `d64461923371505e0d6369764ac1b79e7d7f79d9104ba446ade3402935c64acb` |
| Sorting route CSV | `b7180f9a977595cdd01e8bec6af249b9ac949aed4e3adbbb48e5d215b2a37b85` |

## Sorting station follow-up

The editable scene lives in `projects/cortex-sorting`. Its asset link points at the same Graybox Reach assets as the rib kit. Keep the project beside those fixtures. The player, checkpoint and Sprint and Dash interactions remain. The room contains no mesh instances or free planes. Both training enemies were removed for this architecture pass.

The saved station uses 102 pages (204 KiB) for its one cooked room. The cooker keeps all of it resident. Its route turns north and stops at an inspection slit. There is no outside view or connection to the arch yet. The grid test covers each direction between the five named stops. The guest test reaches the Sprint prompt, opens the fragment text and Sprint instruction, then dismisses them. It does not exercise sprinting, the staircase, Dash or checkpoint persistence.

From the editor root, run the following with the pinned components present. The generator checks a fresh copy in memory by default. Adding `--write` replaces the prototype RON, including any manual edits.

```sh
cargo run --locked -p psxed-mcp --example sorting-hall
cargo test --locked -p psxed-mcp --example sorting-hall --example arch-stream
cargo run --locked -p psxed-mcp --example sorting-views -- projects/cortex-sorting /tmp/station-shots --route
cargo run --locked -p psxed-mcp --example arch-walk -- target/debug/psoxide-emulator /path/to/sorting.cue /tmp/station-interaction --pickup
```

The additional pickup tape measured 77 flips in 300 VBlanks (15.4 fps) with the normal guest. Keep this separate from the forward walk. It spends longer stationary facing the detailed intake.

### Development profile

For a separate diagnostic build only, the private SDK copy replaced the removed `player.pose` lookup in `debug_log_enemy_shot` with `self.actor_pose(PoseAt::Player)`, matching the runtime hurtbox sampling path. No SDK checkout, vendored dependency or playable image was patched. The build used `cd-stream-bench emulator-telemetry` and a development disc built with `--diag`.

The forward replay gave 86 profiled presentations across 299 guest frames. Mean work per presentation was 1,869,607 cycles against 1,128,960 for two VBlanks. Rendering accounted for 1,380,260, including 913,616 in room drawing and 391,493 in player drawing. These are nested counters. The diagnostic build adds overhead. Use the standard build for cadence comparisons.

Check the visible surfaces behind the intake and the upper gallery from the fixed tape before changing room boundaries. The profile does not establish how much of the cost is removable. Compare native frame captures at matching positions and reject any change that hides visible geometry.

## Sorting Station material and lighting studies

Run from the editor checkout with the borrowed assets symlink in each project.
The default generation checks the baseline tile bytes. The two write options
replace their respective study and its generated tiles.

```sh
cargo run --locked -p psxed-mcp --example sorting-hall -- --write
cargo run --locked -p psxed-mcp --example sorting-hall -- --swatches /tmp/intake-tiles
cargo run --locked -p psxed-mcp --example sorting-hall -- --worklight
cargo run --locked -p psxed-mcp --example sorting-views -- projects/cortex-worklight /tmp/worklight --route
```

V2 project SHA1 81ed81f534a4a1e3a07c29ce8403a86f44eeb404.
Standard sorting.bin SHA1 6f7b9b222bfc6bf53160f153e830a295b34e2320.
Five local 64×64 indexed materials replace one active material. VRAM rises
from 366,784 to 375,104 bytes. The 300 VBlank walk presents 88 frames and
the Sprint interaction presents 77, matching the previous input replays.
The 204 KiB single room fits entirely in the pool. This does not exercise streaming.

The separate Worklight project changes light placement, colour and falloff
and replaces the casing with a weathered plate. The cook retains 2,660 quads,
970 triangles and 375,104 bytes of VRAM. Only editor cameras have been checked
for this variant. Compare behind Aletha on the guest before adopting it.
