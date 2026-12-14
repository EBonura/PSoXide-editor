# Shared guest sources and host tools for the editor and disc targets.
guest=engine/examples/editor-playtest
for source in tools/build_guest_staged.sh sdk/profile.toml sdk/crates/psx-gte/src/scene.rs sdk/crates/psx-math/src/sincos.rs sdk/crates/psx-mc/src/job.rs \
    sdk/crates/psx-asset/src/tracks.rs \
    engine/crates/psx-engine/Cargo.toml \
    engine/crates/psx-engine/src/{lib,articulation,masked_pose,cd_drive,character_motor,music,projection,render3d,third_person_camera,ui}.rs \
    engine/crates/psx-engine/src/render3d/{world_pass_model,tests}.rs \
    engine/crates/psx-game-runtime/src/{actor_pose,model_rendering,model_rendering/instances,entities,hook_points,box_props,vram,model_rendering/dash_assembly,model_rendering/phase_assembly,model_rendering/scarf}.rs \
    engine/crates/psx-grid/src/{activity,flood_tests,walk}.rs \
    engine/crates/psx-grid/src/collision/{planes,leaf,ray,scan,plane_tests}.rs \
    "$guest"/src/arch-basalt.psxt "$guest"/Cargo.toml "$guest"/src/{box_props,cockpit,debug_runtime,grid_runtime,hook_runtime,hook_signposting,lock_ring,main,motion,marker_runtime,overlay,traversal,vram_runtime}.rs \
    "$guest"/src/{game_logic_runtime,model_rendering,player_ranged,playtest_runtime,playtest_scene,playtest_update,stance_hud,stance_hud_ready,stance_hud_packets,stance_hud_sprites}.rs
do
    cp "$sdk/$source" "$stage/$source"
done
# mkisopsx embeds its manifest directory to locate sdk/profile.toml. Keep
# host tools tied to the persistent checkout after the overlay goes away.
cargo build --locked -p psoxide-pgo -p psoxide-hazard -p mkisopsx \
    --bin psoxide-rustc --bin hazard-patch --bin hazard-scan --bin stack-guard --bin heap-guard --bin psx-gate --bin mkisopsx
