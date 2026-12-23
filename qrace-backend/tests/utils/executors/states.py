# This code is part of Tergite
#
# (C) Chalmers Next Labs 2025, 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
"""The states a test says the transmons are acquired in, in place of those of the chip"""

from typing import Collection

import numpy as np
import toml
from pytest_mock import MockerFixture

from libs.quantum_executor.rfqontrol.executor import RfqontrolExecutor
from tests.utils.env import TEST_SYSTEM_SEED_FILE


def use_excited_transmons(mocker: MockerFixture, excited: Collection[str]) -> None:
    """Makes the executor's runs acquire the given transmons in state 1 and the others in
    state 0, each channel by the transmon its circuit measures on it

    Args:
        mocker: the mocker that patches the executor
        excited: the names of the transmons acquired in state 1, e.g. q12
    """
    run_native = RfqontrolExecutor.run_native

    def run_native_with_states(self, experiment, *, native_config, logger):
        dataset = run_native(
            self, experiment, native_config=native_config, logger=logger
        )
        for channel, measurement in enumerate(experiment.readout.measurements):
            name = f"q{measurement.qubit_id:02d}"
            point = get_iq_point(name, state=int(name in excited))
            dataset[channel] = dataset[channel].copy(
                data=np.full_like(dataset[channel], point)
            )
        return dataset

    mocker.patch.object(RfqontrolExecutor, "run_native", run_native_with_states)


def get_iq_point(transmon: str, state: int) -> complex:
    """Gets an IQ point on the real axis that the test seed's linear discriminator of the
    transmon classifies as the state

    Args:
        transmon: the name of the transmon, e.g. q12
        state: 0 or 1

    Returns:
        the IQ point
    """
    seed = toml.load(TEST_SYSTEM_SEED_FILE)
    lda = seed["calibration_config"]["discriminators"]["lda"][transmon]
    margin = 1.0 if state else -1.0
    return complex((margin - lda["intercept"]) / lda["coef_0"], 0.0)
