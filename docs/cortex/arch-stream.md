# First arch streaming study

Editor 46855ebd, vendored SDK f05e13c6. Run from the editor root.

```sh
cargo test -p psxed-mcp --example arch-stream
for size in 0 6 8 10 12 16 20; do
    cargo run -p psxed-mcp --example arch-stream -- "$size"
done
```

The example reads projects/arch-mesh-study in memory. It keeps the rib hall as a separate island. Size 0 enables the same 12-sector draw and 13-sector resident flood radii on the unsplit arch as on every candidate. The original project with its original settings also passed cook_check, with a 332 KiB room pool. Use the flood baseline for comparing splits.

| Bin width (sectors) | Arch rooms | Pool KiB | Largest room KiB | Mean quads | P90 | Worst |
|---|---:|---:|---:|---:|---:|---:|
| Whole | 1 | 298 | 298 | 1658 | 2638 | 4099 |
| 6 | 46 | 356 | 220 | 2172 | 2864 | 3123 |
| 8 | 24 | 340 | 222 | 1955 | 2840 | 3129 |
| 10 | 24 | 334 | 222 | 2012 | 2934 | 3185 |
| 12 | 12 | 322 | 224 | 1990 | 2937 | 3161 |
| 16 | 8 | 332 | 230 | 1170 | 2954 | 3144 |
| 20 | 9 | 314 | 228 | 2104 | 3125 | 3355 |

The bin width assigns groups of sectors together. It does not cap their final extent. A derived wall depends on the cells on both sides, and the UV frame depends on the whole wall run. The experiment keeps them together, protects ceilings and stacked spans and keeps detached scenery in the main group so it cannot silently disappear into another streaming island.

Every variant passed the in-memory cook. The checks compare all 1,368 sectors and 4,096 pre-lighting faces, including texture coordinates, wall records, 446 edge overrides and 32 band sets. Every arch room reaches every other through the portal graph. This cannot establish visibility, actual walkability, baked lighting parity or timing. The arch study has missing animation warnings. Use the combat project for movement and combat tests.

Keep the original. None of these partitions saves pool memory at these radii. The new layouts also change where the cooker samples cameras, so quad counts cannot establish a performance win. The old 596 KiB failed merge was for a different project and older pool code. This test neither merges the toolkit nor reproduces that failure.

Next measure the same gameplay cameras in a connected route, starting with the intact arch. Track room residency and CD reads on the approach and immediate retreat. If the peak is too large, test a cut along the tunnel and sand boundary before subdividing the rock again. Compare matching native frames and presentation intervals in the emulator and on console.
