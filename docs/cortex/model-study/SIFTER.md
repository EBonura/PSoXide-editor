# Sifter

A scrap inspector from the Weigh House. It looks for pieces the sorter missed. Its pincers are too small to carry the stock now passing under it, so it calls for help.

Artigli donated the lamp and chipped hood. The heavy machine supplied a section of its spine and two mirrored hinge blocks. Bent ventilation panels make up the wings. One panel ends early and one feeler is snapped. Keep the red lens as the only large hot light. The player should spot it against cold ribs and distinguish it from a grapple point.

## Encounter intent

Introduce one Sifter above a low conveyor on the way into the first arena. Keep it below the arch and offset from the Sorter in the lock camera. It watches Aletha cross the light, then stops sweeping and raises both wings. Give the player one second to interrupt the signal. If the signal completes, alert the existing Sorter. Never spawn a second wave here.

A Zenith hit during the raised-wing pose knocks out one drive. The machine banks, falls to the conveyor and exposes its lens for a close strike. Let a player who stays in melee bait the same opening by sidestepping its low inspection pass. The perch gives a third option for approaching from above. Test this in a separate encounter before adding it to the introductory route.

## Assets and timing

The alternate project runs the model, pose clips, landing, combat and alarm. The original Gallery remains available for comparison.

| File under assets/models/cortex-characters | Content |
| --- | --- |
| sifter.psxmdl | PSMD v5, 182 vertices, 273 triangles, five rigid parts, 4,937 bytes |
| finishes/graphite.psxt | Shared indexed enemy atlas with four palettes |
| sifter-hover.psxanim | 48 frames at 16 Hz, repeating search sweep |
| sifter-signal.psxanim | 24 frames at 16 Hz, raise and hold, proposed alert at frame 16 |
| sifter-stall.psxanim | 16 frames at 16 Hz, uneven loss of lift |

## Rebuild

From the editor checkout after building psx-asset and the two enemy studies, run the following commands. The bake reopens each clip and checks each posed triangle. The preview uses CPU skinning and orthographic projection. Its light and scale are for art review. It does not simulate PS1 depth sorting, clipping or frame time.

```sh
set -e
for tool in sifter sifter-preview; do
  rustc -O --edition=2021 -L dependency=target/debug/deps --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" "docs/cortex/model-study/$tool.rs" -o "/tmp/$tool"
done
/tmp/sifter
/tmp/sifter-preview lineup | ffmpeg -y -f rawvideo -pix_fmt rgb24 -s 1100x408 -i - -frames:v 1 /tmp/lineup.png
for shot in orbit cycle; do
  /tmp/sifter-preview "$shot" | ffmpeg -y -f rawvideo -pix_fmt rgb24 -s 640x408 -framerate 16 -i - -c:v libx264 -crf 14 -pix_fmt yuv420p "/tmp/$shot.mp4"
done
```

## Play the alternate encounter

Open [cortex-sifter](../../../projects/cortex-sifter/project.ron) in the traversal editor. Run `make cortex-editor` to rebuild this editor and `CORTEX_SIFTER=1 make cortex-gallery-disc` to export the saved encounter to `build/cortex-sifter`. Run `make cortex-sifter` only to regenerate the alternate project. That command replaces its saved scene with a fresh variant of the current Gallery.

Sifter hovers just left of the approach. Leave the stick forward to slip past its right wing. If you stay in sight until its wings rise for 60 ticks, the other guard in this room starts pursuing. Sifter dips to inspect the belt and rises again. It has no direct attack. A hit interrupts the signal and starts a two-second recovery, including its fall. In the reference run, switch to Zenith with Triangle, lock with R3, shoot with R2 as the wings rise, then switch back and close with R1. The first hit takes 35 of 45 HP. The close strike finishes the machine before it can signal. The Sorter can still see or hear Aletha independently.

The east walk retains the fragment near the lift. This version removes the grapple directly over the fight. Watch where the landing disappears behind the arch during flight. The next grapple trial should have an open span and a ledge the player can see throughout the approach. Keep the route on foot for players who choose to fight through.

### Authoring

Use **Flying scout · signal allies** in the enemy inspector. Place the base at floor height on a flat pad with at least three body heights of clear space overhead. The motor owns vertical movement. Set the radius of awareness and reaction time in the inspector. Idle plays the sweep, Intro raises the wings and the stun clip folds the drive. The scout only signals loaded, idle or patrolling teammates in the same room. Its alert does not reserve the melee attack slot.

This project shares Gallery's textures, graphite atlas and room streaming distances. The Sorter reuses its stun recovery for knockdown to save 6,472 resident bytes. The three scout clips occupy 1,872 bytes after track compression.
