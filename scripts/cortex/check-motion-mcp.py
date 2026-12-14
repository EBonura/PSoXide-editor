"""Exercise the installed editor MCP server against real Gallery animation assets."""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOL = "animation_joint_motion"
cases = [
    (74, True),
    (77, True),
    (77, False),
    (73, True),
    (141, False),
    (34, False),
    (34, True),
]
requests = [
    (
        "initialize",
        dict(
            protocolVersion="2025-06-18",
            capabilities={},
            clientInfo=dict(name="gallery-motion", version="1"),
        ),
    ),
    ("notifications/initialized", {}),
    ("tools/list", {}),
    *(
        (
            "tools/call",
            dict(name=TOOL, arguments=dict(clip=clip, stride_preview=stride)),
        )
        for clip, stride in cases
    ),
]
lines = []
for i, (method, params) in enumerate(requests):
    message = dict(jsonrpc="2.0", method=method, params=params)
    if method != "notifications/initialized":
        message["id"] = i
    lines.append(json.dumps(message))
# Use a single process to check that preview requests never replace saved clips.
run = subprocess.run(
    [".tools/cortex/psxed-mcp", "--project", "projects/cortex-gallery"],
    cwd=ROOT,
    text=True,
    input="\n".join(lines) + "\n",
    stdout=subprocess.PIPE,
    timeout=30,
    check=True,
)
responses = {r["id"]: r for r in map(json.loads, run.stdout.splitlines()) if "id" in r}
assert TOOL in {t["name"] for t in responses[2]["result"]["tools"]}
for i, (clip, stride) in enumerate(cases, 3):
    reply = responses[i]
    if stride and clip == 34:
        assert "Stride only replaces" in reply["error"]["message"], reply
        continue
    report = json.loads(reply["result"]["content"][0]["text"])
    joints = report["joints"]
    assert report["clip"] == clip and len(joints) == (
        26 if clip in (77, 73, 74) else 22
    )
    if stride:
        assert (
            report["asset"]
            == {74: "poise.psxanim", 73: "flow.psxanim", 77: "drive.psxanim"}[clip]
        )
        assert all(j["endpoint_gap_deg"] < 1 for j in joints)
        for side in ("Left", "Right"):
            # Limit heel-strike and recovery spikes, including the final
            # sample back to the duplicated first pose. Values are degrees
            # per sample in the 24 Hz source, before motor retiming.
            for part, limit in (("UpperLeg", 23), ("LowerLeg", 26), ("Foot", 28)):
                leg = next(j for j in joints if j["name"] == side + part)
                assert leg["max_step_deg"] < limit, leg
            arm = [
                next(j for j in joints if j["name"] == side + part)
                for part in ("UpperArm", "LowerArm", "Hand")
            ]
            assert (
                arm[1]["travel_deg"] > (30 if clip == 74 else 60)
                and arm[2]["travel_deg"] > 30
            ), arm
            assert len({j["step_ends_at"] for j in arm}) > 1, arm
    elif clip == 77:
        assert report["asset"] == "Run.psxanim"
    print(report["asset"], len(joints), "joints", report["frames"], "samples")
