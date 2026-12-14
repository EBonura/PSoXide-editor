"""Bind directional steps in the disposable Gallery project only."""

from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
text = path.read_text()
for source, dest in (("Walk", "stride"), ("Run", "sprint"), ("Roll", "step")):
    text = text.replace(
        "cortex-characters/motion/" + source + ".psxanim",
        "cortex-characters/" + dest + ".psxanim",
    )
counter = re.search(r"next_resource_id: (\d+),", text)
first = int(counter[1])
resources = []
actions = []
windows = []
steps = ("Roll", "DashLeft", "DashRight", "Backstep")
# Keep a shared timing contract across all four directions. The motor can
# hand off to a strike on frame 4 and continuous movement on frame 6.
for action in steps:
    for kind, start in (
        ("AttackBuffer", 0),
        ("Attack", 4),
        ("Movement", 6),
        ("DodgeBuffer", 3),
        ("Dodge", 5),
    ):
        windows.append(f"(action: {action}, kind: {kind}, start: {start}, end: 7)")
for id_, (action, suffix) in enumerate(
    zip(steps[1:], ("left", "right", "back")), first
):
    resources.append(f"""        (
            id: ({id_}),
            name: "Aletha / {action}",
            data: AnimationClip((
                psxanim_path: "../../assets/models/cortex-characters/step-{suffix}.psxanim",
                skeleton: Some((23)),
                source: None,
                bake: LegacyShared,
                role: Generic,
                looping: false,
                tags: [],
            )),
        ),
""")
    actions.append(f"(action: {action}, clip: ({id_}))")
end = text.rindex("    ],", 0, counter.start())
text = (
    text[:end]
    + "".join(resources)
    + text[end:].replace(counter[0], f"next_resource_id: {first+len(resources)},")
)
begin = text.index('name: "Aletha Delivered Animation Set"')
end = text.index("            )),", begin)
s = (
    text[begin:end]
    .replace("speed_q8: 123,", "speed_q8: 256,")
    .replace("speed_q8: 533,", "speed_q8: 256,")
)
# The distance-driven gait bypasses the old start/stop state machine.
# Leave those six clips out of resident memory on this disc only.
s = re.sub(
    r"\(action: (?:Walk|Run)Wind(?:up|down|downAlt), clip: \(\d+\)(?:, options: Some\(\([^)]*\)\))?\), ",
    "",
    s,
)
assert "Winddown" not in s and "Windup" not in s
marker = "(action: Roll, clip: (36),"
assert s.count(marker) == 1 and "(action: DashLeft, clip:" not in s
s = s.replace(marker, ", ".join(actions) + ", " + marker)
s = re.sub(
    r"\(action: (?:Roll|DashLeft|DashRight|Backstep), kind: \w+, start: \d+, end: \d+\), ",
    "",
    s,
)
assert "combat_windows: [" in s
s = s.replace("combat_windows: [", "combat_windows: [" + ", ".join(windows) + ", ")
path.write_text(text[:begin] + s + text[end:])
