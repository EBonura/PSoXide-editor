# The Weigh House

An encounter study for the opening of Cortex Ignition. The current game has two
independent scenes. [Counterflow](../../projects/cortex-intake/project.ron) teaches
Sprint and Dash on a fresh save. [The Weigh House](../../projects/cortex-exchange/project.ron)
starts with both grants and a relay, followed by one live Light opponent.
The planned link is the north landing. Neither project contains the full arch route.

## What to try

Walk through the gallery. The frame at the back of the court is the actual gauge
captured from the intake. Its horizontal light sits just beyond the opponent.
The first push forward gives time to recognise the silhouette. Press R3 to lock
on, use R1 for a quick contact or R2 for a heavy. Triangle switches to Zenith.
A successful swap parry buys a critical. Back away and use R2 to fire.
The tested tape uses normal controller inputs, with no training chord.

The opening court leaves the centre level. Each side folds up to a gallery
outside the walkable strip. This keeps the opponent in the player's sightline
during a retreat. The Light uses an existing model and rig with 120 health,
a 96-tick initial reaction and an 80-tick attack cooldown. Those values are
first-pass tuning. Test how often a new player recognises the swap opportunity
and whether the five-second cooldown strands them in a stance.

## Build record

Editor SDK pin 837413dee8cee2bf13c52cf2b54a908ccc17bef3. The emulator pin
remains 2e795ddd7afd456d05d663db35733e6644e4fed6. Development changes
are in the sibling SDK. All measurements below are emulator observations.

- `make cortex-mcp` installs the local server. The [capture check](../grid/mcp-guide.md)
  preserves the pressure gauge across file serialization and a change of floor height.
- `make cortex-exchange` regenerates the editable court from the authored
  style and the built-in rib bay. It overwrites the exchange project. The
  generator checks 36 paths, including the opposite sides of the fight.
- To reproduce the experimental guest, use a scratch copy of a hydrated
  editor and overlay the sibling SDK's changes in psxed-project/src/playtest,
  engine/crates/psx-grid/src/render and engine/examples/editor-playtest/src.
  The ordinary locked tree alone does not include these changes. Cook
  projects/cortex-exchange/project.ron and build editor-playtest with
  cd-stream-bench. The shipping gate and heap guard passed with 280,262
  bytes of estimated spare heap. The court uses 56 KiB of room storage.
- Project SHA-256 `080f45c4579fb8facbc6ca83c22617c452ab7295f0388f631eaae447395f7bb4`.
  Guest executable SHA-256 `7366f17826247b9168b2efb10ccfd8dcb121193b023acffb7ae11f70b91fa33d`.

## Reproduction

Use the extracted Weigh-house.cue and its matching BIN.

```sh
target/debug/psoxide-emulator launch --path Weigh-house.cue --embedded-playtest \
  --input-tape docs/cortex/replays/weigh-house.csv --stop-at-poll=1720 \
  --steps=3440000000 --route-log route.csv --dump-audio spu.wav \
  --route-screenshot-dir frames --route-screenshot-interval 10
```

The [replay](replays/weigh-house.csv) produced matching route logs and identical
frames at ticks 660, 1020, 1250, 1670 and 1780 after repackaging. The approach
measured 107 presentations in 300 VBlanks, the exchange 281 in 781 (21.6 fps
using a nominal 60 Hz). At 30 fps the budget is two VBlanks per presentation.

[Counterflow](replays/counterflow.csv) measured 51 presentations in 299 VBlanks.
Sizing the packet arena to 3,200 slots restored the near walls and floor on
both buffers. The linked heap margin is now 65,569 bytes. Don't combine both
rooms into one permanent resident set without a fresh memory check. Test a
streamed connection in both directions, keep Aletha and the sorter in a common
combat space, and compare the first doorway against the saved route.
