# Cortex Ignition field display

Use the three-room service gallery to review combat, the underpass and the return to the bridge. The split stone and West shelf are separate level studies. Keep the player’s feet and the space immediately ahead of them visible on ramps.

## References and decisions

The [Master of Arena manual, page 3](https://media.fromsoftware.jp/fromsoftware/jp/static/pdf/008_ARMORED_CORE_MASTER_OF_ARENA.pdf#page=3) describes a variable-width sight, colored lock feedback and indicators of relative elevation. The [Armored Core 3 manual, page 4](https://media.fromsoftware.jp/fromsoftware/jp/static/pdf/020_ARMORED_CORE_3.pdf#page=4) distinguishes a lock behind cover and reports equipment availability. The [Armored Core VI targeting guide](https://www.armoredcore.net/article/230911_1.html) illustrates assist state on the target itself.

For Aletha, the sight frames the space occupied by the current action. Horizon leaves room to follow a lateral strike. Zenith narrows attention toward the bolt. The sight is teal during free aim and red on hard lock. Its dimensions are visual feedback and do not modify acquisition or collision. The diamond above the target still indicates the interrupt window.

The top left has a single 100-pixel bar. Health uses the thicker ice-teal track above the divider. Energy uses the thinner track below it. Each pixel represents one point on the 0–100 scale, with shared quarter marks. Health turns red at 25% or less. The energy track turns red when the next bolt is unaffordable. The upper right stays clear during exploration.


AIM, LOCK and LINK sit above the selected action and stance at the lower right. Bolt count is whole shots affordable at the configured energy cost, capped at 99. The short line beside the stance fills during cooldown and flashes when a return swap becomes available. The action indicator turns red at zero affordable shots. Item messages, reads and dismissals share a bottom edge at row 202 above the instruments.

## Checking a release

From the editor checkout, use the standard gallery defaults and run `PSOXIDE_GUEST_LAYOUT_REQUIRED=1 make cortex-gallery-disc`. Use `CORTEX_ROUTE=exchange bash scripts/cortex/profile.sh` for combat and `CORTEX_ROUTE=crosscut bash scripts/cortex/profile.sh` for the return path. Rebuild the persistent launcher with `make cortex-editor` when changing guest sources. Keep Cleft-only cook settings out of the gallery build.

The cockpit uses one 64×36 indexed atlas, one palette and a single DMA packet per ordering table. Removing radar freed 896 bytes of atlas storage and 1,024 bytes across the two command buffers. The gallery tests exercise the packet bounds and atlas coordinates. Target sights, tells and messages are part of the overlay pass. The older showcase sprite files remain available to the standalone viewer.

The reference emulator measured Exchange at 23.28 FPS and Crosscut at 24.28 FPS using bus time. Each route reached a five-refresh interval. The release has 32,958 bytes above the 4,096-byte heap reserve. All 514 ordered functions matched the trained placement. This pass used the three-room gallery and its own layout. The four-room experimental layout predates these HUD changes.

The return light test compares Crosscut capture 3390 at the final wall. The old recess placement left much of the wall black. Moving the light to [12960, 5312.5, 38912] with radius 4.7 reveals the wall, without adding surfaces or a light. The second recess at [10880, 5248, 31040] with radius 4.85 picks out the west wall at tick 2999. Across Crosscut the peak share of pure black fell from 60.2% to 36.1% in the teal release. The profile report identifies the worst available native 320×240 frame and its input poll for visual review. Sparse runs can miss short transitions.

The cockpit atlas bakes dark ink under each label, digit and blade hatch. Check the equipment names against the bright deck at Crosscut tick 3010. This uses the existing palette and draw list.

## Room visibility

WallCache stores the runs of solid cells in three rooms. Projection still evaluates the current eye every frame. Residency changes invalidate entries and overflow falls back to a full scan. The forward and reverse command streams matched on 1,356 recorded poses per room using the host test material. A separate comparison with the previous wall scan matched 120,000 randomized views.

Single reference emulator runs in bus-time FPS, including the effects of link placement

| Build | Exchange | Crosscut |
| --- | ---: | ---: |
| Original wall scan and radar | 23.01 | 24.17 |
| Cached walls and radar | 23.26 | 24.29 |
| Cached walls and teal bar | 23.28 | 24.28 |
