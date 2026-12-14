# Service gallery model study

Aletha has a swept crystal crown, raised chin, sloping shoulders, inset waist, asymmetrical hem and tapered toes. Her scarf, grip sockets and reflection material stay on the existing rig. Artigli has a high folded mantle, a wider optical opening and a graphite finish with a red lens. The index image stays intact. All four 16-colour banks use the same tonal ramp so that mirrored parts keep the same finish. Aletha uses a brighter shadow ramp in aletha.psxt with the original reflection map indices.

| Variant in assets/models/cortex-characters | Vertices moved | Triangles | Mesh bytes |
| --- | ---: | ---: | ---: |
| aletha.psxmdl | 100 of 235 | 458 | 7932 |
| artigli.psxmdl | 40 of 410 | 457 | 9355 |

In the gallery, model 27 uses `../../assets/models/cortex-characters/aletha.psxmdl` with character material 25 referencing `../../assets/models/cortex-characters/aletha.psxt`. Model 26 uses `../../assets/models/cortex-characters/artigli.psxmdl` with `../../assets/models/cortex-characters/finishes/graphite.psxt` (32924 bytes). The separate clawless model 111 keeps the original look.

## Rebuild and inspect

The edits use vertex indices of the exact originals. Run from the editor root with its existing debug dependencies, using the editor Rust toolchain. Check the hashes before running the generator. It writes the variants and two temporary PPM previews.

```sh
set -e
shasum -a 256 -c docs/cortex/model-study/inputs.sha256
rustc --edition=2021 -L dependency=target/debug/deps \
    --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" \
    docs/cortex/model-study/retouch.rs -o /tmp/cortex-retouch
/tmp/cortex-retouch
```

Read each preview left to right as original front, revised front, original three-quarter and revised three-quarter. Both use the first idle frame. These are offline orthographic studies with illustrative lighting. The crystal reflection shader and scarf need the runtime.

The generator preserves the joint and part tables, blend weights, UVs and face indices. It checks the mesh reader, texture reader, bind-pose triangle normals, joint counts and posed vertex displacements for every frame of idle, walk forward and run forward. Review the wrist sockets, scarf contact and fast combat motion separately in gameplay.

## Leap and landing

The gallery uses an eight-frame leap at 10 Hz and a thirteen-frame settle at 30 Hz. The original landing provides the lower body compression. Both arms rotate about their posed joints, with the hands aligned to the forearms. The mesh has wider wrists and closed fists. Root movement comes from the motor. Keep the original landing clip available as a bake input.

```sh
rustc --edition=2021 -L dependency=target/debug/deps \
    --extern psx_asset="$(ls -t target/debug/deps/libpsx_asset-*.rlib | head -1)" \
    docs/cortex/model-study/leap.rs -o /tmp/cortex-leap
/tmp/cortex-leap
rustc --edition=2021 docs/cortex/model-study/finishes.rs -o /tmp/cortex-finishes
/tmp/cortex-finishes
```
