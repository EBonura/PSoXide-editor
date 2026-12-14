"""Check the linked reflection loop's mean depth on the PS1 SZ domain.

Pass the disc directory containing Intake.exe and Intake.map. This checks
the scheduled depth arithmetic and HI/LO ownership for both divisions.
The guest verifier checks the UVs and load order.
"""

from pathlib import Path
import struct
import sys
import numpy as np


def writes_hilo(w):
    return w >> 26 == 0 and (w & 63) in (17, 19, 24, 25, 26, 27)


def quotient_read(words, start):
    """A multiply or divide before MFLO destroys the pending coordinate."""
    for i in range(start + 1, len(words)):
        w = words[i]
        if writes_hilo(w):
            raise ValueError(f"HI/LO overwritten at word {i} after DIVU at {start}")
        if w >> 26 == 0 and w & 63 == 18:
            if i + 2 >= len(words) or any(map(writes_hilo, words[i + 1 : i + 3])):
                raise ValueError(f"Missing two-instruction gap after MFLO at {i}")
            return i
    raise ValueError(f"No MFLO for DIVU at word {start}")


def check_dividers(words, first):
    u = quotient_read(words, first)
    second = next((i for i in range(u + 3, len(words)) if writes_hilo(words[i])), None)
    if second is None or words[second] & 63 != 27:
        raise ValueError("Expected V division after U quotient")
    v = quotient_read(words, second)
    print(
        "Instructions between DIVU and MFLO for U and V", u - first - 1, v - second - 1
    )
    return u


def schedule(disc):
    data = (disc / "Intake.exe").read_bytes()
    start = struct.unpack_from("<I", data, 24)[0]
    symbol = "::submit_facet_reflection_extent_safe"
    address, _, size, *_ = next(
        line.split()
        for line in (disc / "Intake.map").read_text().splitlines()
        if symbol in line and "/" not in line
    )
    words = struct.unpack_from(
        f"<{int(size,16)//4}I", data, 2048 + int(address, 16) - start
    )
    for i, w in enumerate(words):
        if w >> 26 or w & 63 != 27:  # DIVU
            continue
        if [x >> 26 for x in words[i + 1 : i + 4]] != [35] * 3:
            continue
        # Two ADDUs sum the three SZ loads. Start with that sum.
        assert all(x >> 26 == 0 and x & 63 == 33 for x in words[i + 4 : i + 6])
        reg = words[i + 5] >> 11 & 31
        j = check_dividers(words, i)
        return reg, words[i + 6 : j]
    raise ValueError("No scheduled facet depth calculation found")


def execute(reg, words, values):
    registers = {reg: values.view(np.uint32), 0: np.uint32(0)}
    for w in words:
        rs, rt, rd, shift = [w >> k & 31 for k in (21, 16, 11, 6)]
        assert not w >> 26 and rd != 0
        b = registers[rt]
        op = w & 63
        if op == 0:
            out = b << shift
        elif op == 2:
            out = b >> shift
        elif op == 3:
            out = (b.view(np.int32) >> shift).view(np.uint32)
        elif op == 33:
            out = registers[rs] + b
        elif op == 35:
            out = registers[rs] - b
        elif op == 38:
            out = registers[rs] ^ b
        else:
            raise ValueError(f"Unexpected word {w:08x}")
        registers[rd] = out
    return registers[reg].view(np.int32)


if __name__ == "__main__":
    default = Path(__file__).resolve().parents[2] / "build/cortex-stride"
    reg, words = schedule(Path(sys.argv[1]) if len(sys.argv) > 1 else default)
    zmax = 3 * 65535
    for values in [
        np.arange(-zmax, zmax + 1, dtype=np.int32),
        np.arange(-(2**31), -(2**31) + 4096, dtype=np.int32),
        np.arange(2**31 - 4096, 2**31, dtype=np.int32),
    ]:
        actual = execute(reg, words, values)
        expected = np.trunc(values.astype(np.float64) / 3).astype(np.int32)
        np.testing.assert_array_equal(actual, expected)
    print(
        "Linked facet depths match signed division across the full SZ range and signed extremes"
    )
