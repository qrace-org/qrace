# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""What a circuit's cal blocks and defcals do on the device's frames, as much of it as the
device's limits are on"""

from dataclasses import dataclass
from typing import Tuple, Union


@dataclass(frozen=True)
class Play:
    """A waveform played on a frame

    Attributes:
        frame: the frame's name
        num_samples: the waveform's samples, one each sample time
        peak: the largest magnitude of its samples
        energy: the sum of its samples' squared magnitudes times the sample time
    """

    frame: str
    num_samples: int
    peak: float
    energy: float


@dataclass(frozen=True)
class FrequencySetting:
    """The frequency, in hertz, a frame is moved to"""

    frame: str
    frequency: float


@dataclass(frozen=True)
class Capture:
    """An acquisition on a readout frame, for the duration in seconds"""

    frame: str
    duration: float


@dataclass(frozen=True)
class FrameUse:
    """Another use of a frame, as a shift of its phase"""

    frame: str


PulseOperation = Union[Play, FrequencySetting, Capture, FrameUse]


@dataclass(frozen=True)
class PulseUse:
    """What a circuit's cal blocks and defcals do on the device's frames

    Attributes:
        operations: what they do, in the order the circuit does it
        duration: the seconds they take in a shot: each block its longest frame
    """

    operations: Tuple[PulseOperation, ...]
    duration: float
