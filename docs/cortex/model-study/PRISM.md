# Aletha / Prism

The gallery generator selects the Prism body, its 128×128 four-strip mirror map and its motion set together. It removes the unused Aletha takes from this gallery only. Keep the shared source assets listed in motion.inputs for other projects and reproducible baking. The body input is the 235-vertex retouch with SHA-256 42f7514db944f04dd03d66dbfcfaaad033de69e1248538de056735dd3906894e. The vertex and face assignments depend on that particular mesh.

## Rebuild

Run in the editor root after building psx-asset. The gallery example requires the traversal-enabled editor and SDK workspace with the Ladder and Lift scene types.

```sh
for tool in motion prism cleft graphite; do
  rustc --edition=2021 -L dependency=target/debug/deps --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" "docs/cortex/model-study/$tool.rs" -o "/tmp/cortex-$tool" || exit 1
  "/tmp/cortex-$tool" || exit 1
done
cargo run -p psxed-mcp --features traversal --example gallery
```

The motion baker outputs 29 action clips and Wake under assets/models/cortex-characters/motion. Idle and the forward walk and run families use a single standing sample and new foot targets with two-bone leg posing. Other clips layer pose changes onto existing motions. HookLaunch uses eight launch keys derived from RangedAim and the resting ArchPerch grip, then six more for the swing under the planted hand. Pass --grapple-only to rebuild HookLaunch and ArchPerch together. The baker takes the original perch from motion.inputs and the baked RangedAim. All 50 aiming and recoil poses keep their upper-body transforms. The suspended leg extends under the hip while the other knee stays bent. Both legs reverse through the catch, and the free arm lowers before returning to aim. The unwindowed Stun and Knockdown responses sample every other frame at half the source rate. HitReact retains its original frame numbering for the dodge and movement windows.

Prism outputs aletha-prism.psxmdl, aletha-prism.psxt and /tmp/Aletha.html. The folded skirt and hand facets are rigid on their respective joints. The viewer compares old and new poses at source speed. Idle starts at the gallery's frame 84. The viewer omits gameplay speed modifiers, scarf, attachments, compression and the PS1 reflection renderer.

The rear fold slopes over the hips. Its width in bind units fell from 12,890 to 11,490, keeping the body at 249 vertices, 486 faces and 8,380 bytes. The generator rejects pelvis edges piercing other pelvis triangles in the bind pose and checks nonzero face areas for every pose in the viewer. Check the moving model separately for clipping, foot slide and weapon alignment.

## Cleft gameplay mesh

Run this from the editor root after baking Prism and its motion clips. The full Prism input with the diagonal rear fold has SHA-256 `04a52f361b61d955d1be182564d6ec7a16832f7281cfac638a8b51df008261b2`.

```sh
rustc -O --edition=2021 -L dependency=target/debug/deps --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" docs/cortex/model-study/cleft.rs -o /tmp/cortex-cleft-mesh &&
  /tmp/cortex-cleft-mesh
```

The Cleft example selects `aletha-cleft.psxmdl` when the source gallery uses Prism. Gallery also uses this reduced mesh. The Prism bake keeps the full source mesh. The Cleft body has 198 vertices and 384 triangles. The 51 contractions stay on their original joint and retain the destination vertex weights. The bake recomputes normals on changed faces, checks that every edge has exactly one opposite partner, and compares the reduced mesh against the full mesh across 1,122 animation frames before writing. This checks that surviving vertices follow the source motion and that surviving faces stay oriented. It cannot detect self-intersection or verify the compressed in-game animation by itself.

## Cleft Graphite mesh

The Cleft generator also selects a smaller Artigli body for Graphite. The texture resource, stance eye socket and attack clips are shared with the gallery. The full body remains in assets/models/cortex-characters for rebaking. Run this from the editor root with the original `artigli.psxmdl` (SHA-256 `a55b88ba268a5beee83b41d8003509e47e06d2a6ec3c29838523c61ced5b7f78`) and the Cleft animation assets in place.

```sh
rustc -O --edition=2021 -L dependency=target/debug/deps --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" docs/cortex/model-study/graphite.rs -o /tmp/cortex-graphite &&
  /tmp/cortex-graphite
```

The bake builds a four-sided optical housing around the existing iris center, caps both square hinges, and removes the internal actuator and secondary wrist hardware. The outer mantle, hood and three claw tips retain their original vertices. It checks the boundary of the new optical housing and both hinges, validates the packed per-face palette banks and UVs after reloading, and compares surviving vertex positions with the source on all 724 poses of 17 animation clips. The checks cover the source clips before compression. The replacement surfaces need visual review at gameplay distance.

The output `assets/models/cortex-characters/artigli-cleft.psxmdl` has 372 vertices and 401 faces in 8,365 bytes. The source has 410 vertices and 457 faces in 9,355 bytes.

## Gallery consistency

After changing Prism, regenerate the lighter mesh too. Run `/tmp/cortex-cleft --check` after the rebuild above to detect an obsolete gameplay mesh. The baker compares the pelvis vertices and every triangle contained within that rigid part, including reflection data. Triangles crossing into the simplified waist ring can change.

The scout uses the same texture atlas. See [Sifter](SIFTER.md) for the separate model and motion study.
