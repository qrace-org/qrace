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
"""The samples of the gates' pulses, a nanosecond apart, as qblox-scheduler samples the
quantify executor's: the programs play them, and the published defcals give them"""

import math
from typing import List

from .device import DRAG_NR_SIGMA, Coupler, Qubit

# rfqontrol plays a waveform of samples at one a nanosecond
SAMPLE_TIME = 1e-9


def get_drag_samples(qubit: Qubit) -> List[complex]:
    """Gets the samples of the qubit's pi pulse: qblox-scheduler's DRAG pulse of its
    amplitude, duration and beta, its Gaussian cut off DRAG_NR_SIGMA standard deviations
    each side and lowered by the average of its ends, as each of its parts is

    Args:
        qubit: the qubit

    Returns:
        the samples
    """
    count = int(round(qubit.duration / SAMPLE_TIME))
    sigma = qubit.duration / (2 * DRAG_NR_SIGMA)
    middle = qubit.duration / 2
    times = [k * SAMPLE_TIME - middle for k in range(count)]
    gauss = [qubit.amp180 * math.exp(-0.5 * (t**2) / sigma**2) for t in times]
    derivative = [-qubit.beta * t / sigma**2 * g for t, g in zip(times, gauss)]
    if count:
        gauss_offset = (gauss[0] + gauss[-1]) / 2.0
        derivative_offset = (derivative[0] + derivative[-1]) / 2.0
        gauss = [g - gauss_offset for g in gauss]
        derivative = [d - derivative_offset for d in derivative]
    return [complex(g, d) for g, d in zip(gauss, derivative)]


def get_soft_square_samples(coupler: Coupler) -> List[float]:
    """Gets the samples of the coupler's CZ pulse: qblox-scheduler's soft square pulse, a
    square convolved with a symmetric Hann window of half its samples

    Args:
        coupler: the coupler

    Returns:
        the samples
    """
    count = int(round(coupler.duration / SAMPLE_TIME))
    samples = [coupler.amplitude] * count
    if count <= 1:
        return samples
    width = count // 2
    window = (
        [0.5 - 0.5 * math.cos(2 * math.pi * k / (width - 1)) for k in range(width)]
        if width > 1
        else [1.0]
    )
    total = sum(window)
    full = [0.0] * (count + width - 1)
    for i, sample in enumerate(samples):
        for k, weight in enumerate(window):
            full[i + k] += sample * weight
    start = (width - 1) // 2
    return [value / total for value in full[start : start + count]]


def format_samples(samples: List[complex]) -> str:
    """Formats samples as an OpenQASM array literal, each exactly as it is"""
    return "{" + ", ".join(format_number(sample) for sample in samples) + "}"


def format_number(value: complex) -> str:
    """Formats a number exactly, as Python writes a float, its imaginary part with im"""
    value = complex(value)
    if value.imag == 0:
        return repr(float(value.real))
    sign = "-" if math.copysign(1.0, value.imag) < 0 else "+"
    return f"{float(value.real)!r} {sign} {abs(float(value.imag))!r}im"
