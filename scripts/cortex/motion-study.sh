# Source from cortex-disc.sh to keep the saved level and its progression intact.
study="$stage/motion-study"
mkdir -p "$study/projects"
ln -s "$root/assets" "$study/assets"
for other in default graybox-reach cortex-link; do
    ln -s "$root/projects/$other" "$study/projects/$other"
done
cp -R "$project" "$study/projects/cortex-gallery"
project="$study/projects/cortex-gallery"
sed -e 's/start_abilities: (sprint: false, dash: false)/start_abilities: (sprint: true, dash: true)/' \
    -e '/spawn_role: Player,/,/combat: Some/ {
        s/roll_active_frames: 60,/roll_active_frames: 16,/
        s/roll_recovery_frames: 13,/roll_recovery_frames: 5,/
        s/roll_invulnerable_frames: 10,/roll_invulnerable_frames: 7,/
    }' \
    "$root/projects/cortex-gallery/project.ron" > "$project/project.ron"
grep -q 'sprint: true, dash: true' "$project/project.ron"
# Keep the animation study separate from the controls build.
if [[ ${CORTEX_STEP_STUDY:-0} == 1 ]]; then
    python3 "$root/scripts/cortex/step-clips.py" "$project/project.ron"
else
    # The original 8-sample, 12 Hz phase burst now spans 20 ticks.
    sed -i.bak '/action: Roll, clip: (36)/s/speed_q8: 123,/speed_q8: 512,/' "$project/project.ron"
fi
if [[ ${CORTEX_STRIDE:-0} == 1 ]]; then
    python3 "$root/scripts/cortex/bind-stride.py" "$project/project.ron"
fi
