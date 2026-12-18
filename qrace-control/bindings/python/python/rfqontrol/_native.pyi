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

from types import TracebackType
from typing import Any, Literal

class RfqontrolError(Exception):
    """Raised by every failing call."""

    kind: Literal[
        "connection", "timeout", "protocol", "instrument", "unsupported", "invalid_input", "internal"
    ]

class Cluster:
    """An open connection to a Qblox cluster."""

    @staticmethod
    def connect(address: str, timeout: float = 10.0) -> "Cluster": ...
    def close(self) -> None: ...
    def __enter__(self) -> "Cluster": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
    def get_identity(self) -> dict[str, Any]: ...
    def get_modules(self) -> dict[int, dict[str, Any]]: ...
    def check_error_queue(self) -> None: ...
    def upload_sequence(self, slot: int, sequencer: int, sequence: dict[str, Any]) -> None: ...
    def arm_sequencer(self, slot: int, sequencer: int) -> None: ...
    def start_sequencer(self, slot: int, sequencer: int) -> None: ...
    def stop_sequencer(self, slot: int, sequencer: int) -> None: ...
    def get_sequencer_status(self, slot: int, sequencer: int) -> dict[str, Any]: ...
    def wait_for_sequencer(
        self, slot: int, sequencer: int, timeout: float = 10.0
    ) -> dict[str, Any]: ...
    def get_acquisitions(self, slot: int, sequencer: int) -> dict[str, dict[str, Any]]: ...
