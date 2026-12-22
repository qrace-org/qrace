# This code is part of Tergite
#
# (C) Axel Andersson (2022)
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Refactored by Martin Ahindura (2024)
# Refactored by Chalmers Next Labs 2025, 2026

"""The quantify executor's experiment logger, which also logs its schedules' timing
tables and Q1ASM programs"""

from pathlib import Path
from typing import Any, Dict, Optional, Union

import pandas as pd
import tabulate
from qblox_scheduler.operations.control_flow_library import LoopOperation
from qblox_scheduler.schedules import CompiledSchedule, TimeableSchedule

from libs.quantum_executor.utils.general import load_config, search_nested
from libs.quantum_executor.utils.logger import ExperimentLogger


class Line:
    """A numbered line of a Q1ASM program, printed with its parts tab-aligned"""

    __slots__ = "idx", "raw"

    def __init__(self: object, idx: int, raw: str):
        self.idx = idx
        self.raw = raw

    def __str__(self: "Line") -> str:
        s = self.raw.replace(" " * 2, "\t")
        return f"{self.idx}:\t{s}".expandtabs(16)


class QuantifyExperimentLogger(ExperimentLogger):
    """Logs an experiment's messages, schedules and Q1ASM programs to its folder"""

    def __init__(self, tuid: str, /, **kwargs: Any) -> None:
        """Initialize the logger for the ongoing experiment; see ExperimentLogger"""
        super().__init__(tuid, **kwargs)
        self.last_timing_table = pd.DataFrame()
        self.last_programs = dict()

    @staticmethod
    def clean_Q1ASM_program(program_lines: list, /) -> set:
        """Clean a single Q1ASM program given as lines of code in string format.

        Args:
            program_lines: the lines of the program

        Returns:
            a set of (line number, line) pairs, the empty lines left out, where argument,
            function & comment are separated by exactly two whitespaces
        """
        # remove empty lines
        program_lines = list(filter(lambda l: l.replace(" ", "") != "", program_lines))
        # replace tabs with spaces
        program_lines = list(map(lambda l: l.replace("\t", " " * 3), program_lines))
        # removing both the leading and the trailing whitespace
        program_lines = list(map(lambda l: str.strip(l), program_lines))

        program_set = set()
        # add line enumeration
        for line_idx, line in enumerate(program_lines):
            # reduce whitespace
            while line != (line := line.replace(" " * 3, " " * 2)):
                continue

            program_set.add((line_idx, line))

        return program_set

    def log_schedule(
        self, schedule: Union["TimeableSchedule", "CompiledSchedule"], /
    ) -> None:
        """Log the timing table for a Quantify schedule.
        When the current schedule has changed operations since the last one logged, the entire
        current timing table is logged. If they are identical, it is not logged again.
        Either way, it is written to compiled_schedule_expected.csv in the experiment's folder.
        The table is of one repetition of the schedule.

        Args:
            schedule: the schedule whose timing table is to be logged
        """
        # catch deprecation warnings, let Quantify fix those
        # with warnings.catch_warnings(record=True) as _:
        df = _get_repetition(schedule).timing_table.data

        df.sort_values("abs_time", inplace=True)
        df.drop(["waveform_op_id"], axis=1, inplace=True)
        # df["operation"] = df["operation_hash"].map(lambda op: schedule.operations[op].name)

        delta = pd.concat([self.last_timing_table, df]).drop_duplicates(keep=False)
        self.last_timing_table = df

        if not delta.empty:
            tt = tabulate.tabulate(df.values, df.columns, tablefmt="simple")
            tt = "\n" + str(tt)
            self.info(f"Timing table: {tt}")

        out_dir = Path(self.folder)
        out_dir.mkdir(parents=True, exist_ok=True)
        csv_path = out_dir / "compiled_schedule_expected.csv"

        # Keep only stable columns
        cols = [
            c
            for c in [
                "port",
                "clock",
                "abs_time",
                "duration",
                "is_acquisition",
                "operation",
            ]
            if c in df.columns
        ]

        df[cols].to_csv(csv_path, index=False)
        self.info(f"Wrote timing table CSV to {csv_path}")

    @staticmethod
    def format_Q1ASM(path: tuple, code: set) -> str:
        """Takes a clean program set for a specific sequencer and formats it nicely
        to make the logfiles more human-readable.

        Args:
            path: the path to the sequencer in the compiled instructions, ending in "seq_fn"
            code: the (line number, line) pairs got from clean_Q1ASM_program

        Returns:
            the sequencer's path as a tree, followed by its numbered program lines
        """
        fstr = ""
        path = path[:-1]  # suppress "seq_fn" to save some space when logging
        for i, k in enumerate(path):
            fstr += k
            if i < (len(path) - 1):
                fstr += ("\n" + "\t" * i + "┗━━━━ ").expandtabs()
            else:
                fstr += ":\n"
        loc = list(code)
        loc = sorted(loc, key=lambda item: item[0])
        loc = [Line(idx, line) for idx, line in loc]
        fstr += "\n".join(map(str, loc))
        fstr += "\n"
        return fstr

    def log_Q1ASM_programs(self, compiled_schedule: "CompiledSchedule", /) -> None:
        """Log the Q1ASM programs of all sequencers of all instruments of all instruments
        as specified by a given compiled Quantify schedule.
        A delta is computed with the last compiled schedule and only the changed sequencing
        is saved in the log. When a sequencer has updated programming, both the previous and
        the current Q1ASM programming for that sequencer is printed (symmetric difference).

        Args:
            compiled_schedule: the compiled schedule whose programs are to be logged
        """

        programs = self._get_sequencer_programs(compiled_schedule)
        for sequencer, program in programs.items():
            self._log_program_delta(
                sequencer, program, last_program=self.last_programs.get(sequencer)
            )
        self.last_programs = programs

    def _get_sequencer_programs(
        self, compiled_schedule: "CompiledSchedule"
    ) -> Dict[tuple, set]:
        """Gets each sequencer's cleaned Q1ASM program, from its seq_fn file or else its
        embedded sequence, logging the sequencers it cannot read one from"""
        programs = {}
        for path in search_nested(compiled_schedule.compiled_instructions, "seq_fn"):
            # Get the parent dictionary that contains both "seq_fn" and "sequence"
            parent = compiled_schedule.compiled_instructions
            for key in path[:-1]:
                parent = parent[key]
            seq_fn_value = parent.get("seq_fn")
            if seq_fn_value is None:
                sequence_dict = parent.get("sequence")
                if not (sequence_dict and "program" in sequence_dict):
                    self.info(
                        f"Skipping path {path} because neither 'seq_fn' nor a valid 'sequence' is provided."
                    )
                    continue
                program = sequence_dict["program"]
            else:
                try:
                    config = load_config(seq_fn_value)
                except Exception as e:
                    self.error(
                        f"Error loading config from {seq_fn_value} for path {path}: {e}"
                    )
                    continue
                if "program" not in config:
                    self.warning(
                        f"Config file {seq_fn_value} for path {path} does not contain a 'program'."
                    )
                    continue
                program = config["program"]

            programs[path] = self.clean_Q1ASM_program(program.split("\n"))
        return programs

    def _log_program_delta(
        self, sequencer: tuple, program: set, last_program: Optional[set]
    ) -> None:
        """Logs the lines the sequencer's program removed since the last, and those it
        added, or all of it if it had none"""
        if last_program is None:
            self.info(
                f"+{len(program)} lines. Q1ASM:\n+++ {self.format_Q1ASM(sequencer, program)}"
            )
            return

        removed_loc = last_program - program
        added_loc = program - last_program
        if removed_loc:
            self.info(
                f"-{len(removed_loc)} lines. Q1ASM:\n--- {self.format_Q1ASM(sequencer, removed_loc)}"
            )
        if added_loc:
            self.info(
                f"+{len(added_loc)} lines. Q1ASM:\n+++ {self.format_Q1ASM(sequencer, added_loc)}"
            )


def _get_repetition(
    schedule: Union["TimeableSchedule", "CompiledSchedule"],
) -> Union["TimeableSchedule", "CompiledSchedule"]:
    """Gets the schedule of one repetition of the compiled schedule, which qblox-scheduler
    compiles to a loop of its repetitions, whose timing table would list each of them"""
    operations = list(schedule.operations.values())
    if len(operations) == 1 and isinstance(operations[0], LoopOperation):
        return operations[0].body
    return schedule
