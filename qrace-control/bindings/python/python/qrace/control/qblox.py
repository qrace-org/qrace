# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Qblox clusters: compiling a timed schedule for them, and running what it compiles to.

`Cluster.connect` opens a connection. What a cluster is given and answers are qrace-control's own
types, frozen, made by keyword or read with `from_dict`. The settings of a sequencer, a scope
and an IO channel stay dicts: they are the instrument's own, and it refuses what it lacks.
"""

from qrace.control._native import (
    Acquisition,
    AcquisitionData,
    AcquisitionProtocol,
    AcquisitionResult,
    AcquisitionSpec,
    BinMode,
    Bins,
    Cluster,
    ClusterInstructions,
    CompiledInstructions,
    Distribution,
    HardwareConfig,
    Identity,
    Integration,
    Module,
    ModuleParameter,
    Scope,
    ScopePath,
    ScpiVersion,
    Sequence,
    SequencerState,
    SequencerStatus,
    SequencerStatuses,
    TimedOperation,
    TimedSchedule,
    Waveform,
    compile,
    join_bits,
)

__all__ = [
    "Acquisition",
    "AcquisitionData",
    "AcquisitionProtocol",
    "AcquisitionResult",
    "AcquisitionSpec",
    "BinMode",
    "Bins",
    "Cluster",
    "ClusterInstructions",
    "CompiledInstructions",
    "Distribution",
    "HardwareConfig",
    "Identity",
    "Integration",
    "Module",
    "ModuleParameter",
    "Scope",
    "ScopePath",
    "ScpiVersion",
    "Sequence",
    "SequencerState",
    "SequencerStatus",
    "SequencerStatuses",
    "TimedOperation",
    "TimedSchedule",
    "Waveform",
    "compile",
    "join_bits",
]
