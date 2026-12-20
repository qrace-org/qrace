# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Writes what tergite-twin's Q1 processor does with a set of programs.

The emulator's processor is ported from it, and a test compares the two on these programs:
every calculation and every jump on numbers at the edges of 32 bits, and the parameters of
the real-time pipeline.

Run with the path of a checkout of tergite-twin:

    python q1_timelines.py ../../../tergite-twin
"""

import json
import math
import sys
from pathlib import Path

FIXTURE = Path(__file__).parents[2] / "crates/rfqontrol-emulator/tests/fixtures/q1_timelines.json"
CALCULATIONS = (
    "add", "sub", "and", "or", "xor", "asl", "asr", "lsr", "mulu16", "muls16",
    "mulu32l", "muls32l", "mulu32h", "muls32h",
)
JUMPS = (
    "jz", "jnz", "jo", "jno", "js", "jns", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
)
EDGES = (0, 1, 2, 31, 32, 33, 65535, 2147483647, -2147483648, -1)
FIRST_JUMP_REGISTER = 10
PARAMETERS = {
    "parameters": (
        0.0,
        """
              set_awg_gain 16384,-32768
              set_awg_offs -1,8192
              set_mrk 5
              play 0,1,20
              wait 80
              set_freq 400000000
              upd_param 4
              set_ph_delta 125000000
              wait 7
              play 1,0,13
              set_ph 900000000
              set_awg_gain 0,32767
              acquire 0,1,100
              reset_ph
              set_ph_delta 1
              upd_param 8
              stop
        """,
    ),
    "a frequency and a phase that registers count": (
        123456789.25,
        """
              move 5,R0
              move -200000000,R1
              move 0,R2
              move 0,R3
        shot: set_freq R1
              set_ph_delta R2
              set_awg_gain R2,R1
              play 0,0,16
              acquire_weighed 1,R3,R0,R3,1000
              add R1,100000001,R1
              add R2,111111111,R2
              add R3,1,R3
              wait 65535
              loop R0,@shot
              stop
        """,
    ),
    "numbers compared with a number": (
        0.0,
        """
              move 0,R0
        next: jlt R0,3,@low
              jge R0,6,@high
              play 1,1,4
              jmp @more
        low:  play 0,0,4
              jmp @more
        high: play 2,2,4
        more: add R0,1,R0
              sub 9,R0,R1
              cmp R0,9
              jb @next
              sub R0,9,R1
              wait R0
              nop
              not R1,R2
              js @end
              play 3,3,4
        end:  test R2,-1
              jz @done
              play 4,4,4
        done: stop
        """,
    ),
}


def get_calculation_program(name: str) -> str:
    """A program that plays, for each pair of numbers, what the calculation gives of them and
    the jumps that are taken after it, as one bit for each.

    The test of the emulator writes the same program from the name, the edges and the jumps:
    it is too long to keep in the fixture.
    """
    lines = []
    for a in EDGES:
        for b in EDGES:
            case = len(lines)
            lines += [f"move {a},R0", f"move {b},R1"]
            lines += [f"move 0,R{FIRST_JUMP_REGISTER + index}" for index in range(len(JUMPS))]
            lines.append(f"{name} R0,R1,R2")
            for index, jump in enumerate(JUMPS):
                lines += [
                    f"{jump} @skip_{case}_{index}",
                    f"move 1,R{FIRST_JUMP_REGISTER + index}",
                    f"skip_{case}_{index}: nop",
                ]
            lines.append("move 0,R3")
            for index in range(len(JUMPS)):
                lines += [f"asl R{FIRST_JUMP_REGISTER + index},{index},R4", "or R3,R4,R3"]
            lines.append("play R2,R3,4")
    return "\n".join([*lines, "stop", ""])


def get_fixture(q1, name: str, frequency: float, program: str) -> dict:
    timeline = q1.run_program(q1.parse_program(program), frequency)
    is_calculation = name in CALCULATIONS
    return {
        "name": name,
        "program": None if is_calculation else program,
        "edges": EDGES if is_calculation else [],
        "jumps": JUMPS if is_calculation else [],
        "nco_frequency": frequency,
        "duration": timeline.duration,
        "updates": [
            {
                "time": update.time,
                "gains": update.gains,
                "offsets": update.offsets,
                "nco_frequency": update.nco_frequency,
                "nco_phase": update.nco_phase / (2 * math.pi) % 1,
                "nco_offset": update.nco_offset / (2 * math.pi) % 1,
                "markers": update.markers,
            }
            for update in timeline.updates
        ],
        "plays": [[play.time, *play.waveforms] for play in timeline.plays],
        "acquisitions": [
            [acquired.time, acquired.acquisition, acquired.bin, *(acquired.weights or ())]
            for acquired in timeline.acquisitions
        ],
    }


def main() -> None:
    sys.path.insert(0, str(Path(sys.argv[1]).resolve()))
    from tergite_twin.sequencer import q1

    programs = {name: (0.0, get_calculation_program(name)) for name in CALCULATIONS}
    programs.update(PARAMETERS)
    fixtures = [
        get_fixture(q1, name, frequency, program)
        for name, (frequency, program) in programs.items()
    ]
    FIXTURE.write_text(json.dumps(fixtures, separators=(",", ":")) + "\n")
    print(f"{len(fixtures)} programs written to {FIXTURE}")


if __name__ == "__main__":
    main()
