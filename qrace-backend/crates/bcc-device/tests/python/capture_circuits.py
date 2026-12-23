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
"""A pytest plugin that keeps every circuit the tests read or convert, in the file
BCC_CAPTURE names"""

import json
import os

import rfqontrol

from libs.quantum_executor.rfqontrol import circuits

_CAPTURED = {}


def _keep(name, qasm, num_clbits):
    _CAPTURED.setdefault((qasm, num_clbits), name)


_get_summary = circuits._get_summary


def _summary(circuit):
    _keep(circuit.name, circuit.qasm, circuit.num_clbits)
    return _get_summary(circuit)


circuits._get_summary = _summary
_convert = rfqontrol.convert_to_schedule


def _converted(program, *args, **kwargs):
    if isinstance(program, str):
        _keep("converted", program, None)
    return _convert(program, *args, **kwargs)


rfqontrol.convert_to_schedule = _converted


def pytest_sessionfinish(session):
    captured = [
        {"name": name, "qasm": qasm, "num_clbits": num_clbits}
        for (qasm, num_clbits), name in _CAPTURED.items()
    ]
    with open(os.environ["BCC_CAPTURE"], "w") as file:
        json.dump(captured, file)
