"""Install the planted gait study in a disposable copy of Gallery."""

from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
text = path.read_text()
for original, study in (("WalkWindup", "poise"), ("Walk", "flow"), ("Run", "drive")):
    old = f"cortex-characters/motion/{original}.psxanim"
    assert text.count(old) == 1, old
    text = text.replace(old, f"cortex-characters/{study}.psxanim")

# Stride bypasses the stock windup state. Give its unused slot to the
# pressure-sensitive walking loop only in the disposable Gallery project.
i = text.index('name: "Aletha / WalkWindup"')
j = text.index("            )),", i)
text = (
    text[:i]
    + text[i:j]
    .replace("WalkWindup", "Poise")
    .replace("looping: false", "looping: true")
    + text[j:]
)
start = text.index('name: "Aletha Delivered Animation Set"')
end = text.index("            )),", start)
clips = text[start:end]
# Distance now drives all three cycles. Switching is phase-continuous.
clips, dropped = re.subn(
    r"\(action: (?:RunWindup|(?:Walk|Run)Winddown(?:Alt)?), clip: \(\d+\)(?:, options: Some\(\([^)]*\)\))?\), ",
    "",
    clips,
)
assert dropped == 5
clips, changed = re.subn(
    r"(action: WalkWindup, clip: \(74\), options: Some\(\(looping: )false",
    r"\g<1>true",
    clips,
)
assert changed == 1
for name, clip in (("WalkWindup", 74), ("Walk", 73), ("Run", 77)):
    pattern = rf"(action: {name}, clip: \({clip}\), options: Some\(\(looping: true, )in_place: \w+, speed_q8: \d+,"
    clips, changed = re.subn(pattern, r"\g<1>in_place: false, speed_q8: 256,", clips)
    assert changed == 1
path.write_text(text[:start] + clips + text[end:])
