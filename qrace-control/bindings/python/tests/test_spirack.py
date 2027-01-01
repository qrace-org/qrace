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

"""A Qblox SPI rack, emulated on a pseudo-terminal and on a socket."""

import signal
import threading
import time

import pytest
from qrace.control import ErrorKind, ControlError
from qrace.control.spirack import Ramp, Span, SpiModuleType, SpiRack

S4G = 2
D5A = 4


@pytest.fixture
def rack(port: str):
    with SpiRack.connect(port, timeout=5.0) as connected:
        connected.add_spi_module(S4G, SpiModuleType.S4G)
        connected.add_spi_module(D5A, SpiModuleType.D5A)
        yield connected


def test_a_current_and_a_voltage_are_set_and_read_back(rack: SpiRack) -> None:
    rack.set_current(S4G, 1, 12.5e-3)
    rack.set_voltage(D5A, 9, -1.0)

    assert rack.get_current(S4G, 1) == pytest.approx(12.5e-3, abs=1e-12)
    assert rack.get_voltage(D5A, 9) == -1.0
    assert rack.get_current(S4G, 0) == 0.0
    assert rack.get_modules() == {S4G: SpiModuleType.S4G, D5A: SpiModuleType.D5A}


SPI_CONFIG = """
[q0_q1]
spi_module_number = 2
dac_name = "dac1"
ramp_rate = 1.0
ramp_max_step = 1e-3
"""


def test_a_couplers_current_is_set_by_its_name(rack: SpiRack) -> None:
    rack.add_couplers(SPI_CONFIG)

    rack.set_coupler_current("q0_q1", 1.5e-3)

    assert rack.get_coupler_current("q0_q1") == pytest.approx(1.5e-3, abs=1e-6)
    assert rack.get_current(S4G, 1) == rack.get_coupler_current("q0_q1")
    with pytest.raises(ControlError, match="beyond the max_current of q0_q1"):
        rack.set_coupler_current("q0_q1", 4e-3)


def test_the_controller_reports_its_version_temperature_and_batteries(rack: SpiRack) -> None:
    positive, negative = rack.get_battery_voltages()

    assert rack.get_firmware_version() == "v1.0"
    assert rack.get_temperature() == 25.0
    assert positive == pytest.approx(6.0, abs=2e-3)
    assert negative == pytest.approx(-6.0, abs=2e-3)


def test_a_span_changes_and_keeps_the_value(rack: SpiRack) -> None:
    rack.set_voltage(D5A, 0, 1.5)

    rack.set_span(D5A, 0, Span.RANGE_2V_BI)

    assert rack.get_span(D5A, 0) == Span.RANGE_2V_BI
    assert rack.get_voltage(D5A, 0) == 1.5
    assert rack.get_stepsize(D5A, 0) == 4.0 / 2**18
    assert rack.get_span(S4G, 0) == Span.RANGE_MAX_BI
    assert rack.get_stepsize(S4G, 0) == 0.1 / 2**18


def test_a_ramp_takes_its_time_and_does_not_hold_the_interpreter(rack: SpiRack) -> None:
    rack.set_ramp(D5A, 2, Ramp(rate=10.0, max_step=0.1))
    ticks = []
    is_done = threading.Event()

    def tick() -> None:
        while not is_done.is_set():
            ticks.append(time.monotonic())
            time.sleep(0.01)

    thread = threading.Thread(target=tick)
    thread.start()
    start = time.monotonic()
    rack.set_voltage(D5A, 2, 3.0)
    elapsed = time.monotonic() - start
    is_done.set()
    thread.join()

    # 3 V at 10 V/s.
    assert 0.3 <= elapsed < 3.0
    assert len(ticks) > 5
    assert rack.get_voltage(D5A, 2) == 3.0
    assert rack.get_ramp(D5A, 2) == Ramp(rate=10.0, max_step=0.1)
    assert rack.get_ramp(D5A, 3) is None
    rack.clear_ramp(D5A, 2)
    assert rack.get_ramp(D5A, 2) is None


def stop_when_ramping(rack: SpiRack, stop) -> threading.Thread:
    """Calls `stop` from another thread, a little into the next ramp of the rack."""

    def wait_and_stop() -> None:
        deadline = time.monotonic() + 5.0
        while not rack.is_ramping() and time.monotonic() < deadline:
            time.sleep(0.001)
        time.sleep(0.06)
        stop()

    thread = threading.Thread(target=wait_and_stop)
    thread.start()
    return thread


def test_a_ramp_is_stopped_from_another_thread(rack: SpiRack) -> None:
    # 40 mA at 20 mA a second: two seconds.
    rack.set_ramp(S4G, 0, Ramp(rate=20e-3, max_step=1e-4))
    assert not rack.is_ramping()
    rack.stop_ramp()  # with no ramp under way: the next one is not stopped by it
    thread = stop_when_ramping(rack, rack.stop_ramp)

    start = time.monotonic()
    with pytest.raises(ControlError) as raised:
        rack.set_current(S4G, 0, 40e-3)
    elapsed = time.monotonic() - start
    thread.join()

    assert raised.value.kind == ErrorKind.STOPPED
    assert str(raised.value).startswith("stopped: the ramp of dac 0 of module 2 to 0.04 A was stopped")
    assert elapsed < 0.5
    assert not rack.is_ramping()
    assert 0.0 < rack.get_current(S4G, 0) < 10e-3
    # The rack is as usable as before.
    rack.clear_ramp(S4G, 0)
    rack.set_current(S4G, 0, 0.0)
    assert rack.get_current(S4G, 0) == 0.0


def test_an_interrupt_stops_a_ramp_and_is_raised(rack: SpiRack) -> None:
    rack.set_ramp(D5A, 1, Ramp(rate=1.0, max_step=0.01))
    # What Ctrl-C does: the signal reaches the main thread, which is in the ramp.
    thread = stop_when_ramping(rack, lambda: signal.raise_signal(signal.SIGINT))

    start = time.monotonic()
    with pytest.raises(KeyboardInterrupt):
        rack.set_voltage(D5A, 1, 3.0)
    elapsed = time.monotonic() - start
    thread.join()

    assert elapsed < 1.0
    assert not rack.is_ramping()
    assert 0.0 < rack.get_voltage(D5A, 1) < 1.0
    # Setting every DAC to zero is interrupted as a whole.
    rack.clear_ramp(D5A, 1)
    rack.set_voltage(D5A, 1, 3.0)
    rack.set_ramp(D5A, 1, Ramp(rate=1.0, max_step=0.01))
    rack.set_voltage(D5A, 2, 1.0)
    thread = stop_when_ramping(rack, lambda: signal.raise_signal(signal.SIGINT))
    with pytest.raises(KeyboardInterrupt):
        rack.set_dacs_zero()
    thread.join()
    assert 2.0 < rack.get_voltage(D5A, 1) < 3.0
    assert rack.get_voltage(D5A, 2) == 1.0
    rack.clear_ramp(D5A, 1)
    rack.set_dacs_zero()
    assert rack.get_voltage(D5A, 2) == 0.0


@pytest.mark.parametrize("wait", ["get_voltage", "close"])
def test_an_interrupt_of_a_call_that_waits_for_a_ramp_stops_the_ramp(rack: SpiRack, wait: str) -> None:
    rack.set_ramp(D5A, 1, Ramp(rate=1.0, max_step=0.01))
    kinds = []

    def ramp() -> None:
        try:
            rack.set_voltage(D5A, 1, 3.0)
        except ControlError as error:
            kinds.append(error.kind)

    # Ctrl-C reaches the main thread, which waits for the ramp of the other.
    interrupt = stop_when_ramping(rack, lambda: signal.raise_signal(signal.SIGINT))
    ramping = threading.Thread(target=ramp)
    ramping.start()
    while not rack.is_ramping():
        time.sleep(0.001)

    start = time.monotonic()
    with pytest.raises(KeyboardInterrupt):
        rack.get_voltage(D5A, 2) if wait == "get_voltage" else rack.close()
    elapsed = time.monotonic() - start
    ramping.join()
    interrupt.join()

    assert elapsed < 1.0
    assert kinds == [ErrorKind.STOPPED]
    # The rack was not closed, and is where the ramp left it.
    assert 0.0 < rack.get_voltage(D5A, 1) < 1.0


def test_every_dac_goes_to_zero(rack: SpiRack) -> None:
    rack.set_current(S4G, 3, -20e-3)
    rack.set_voltage(D5A, 15, 3.5)

    rack.set_dacs_zero()

    assert [rack.get_current(S4G, dac) for dac in range(4)] == [0.0] * 4
    assert [rack.get_voltage(D5A, dac) for dac in range(16)] == [0.0] * 16


def test_a_rack_keeps_what_it_was_set_to_between_connections(port: str) -> None:
    with SpiRack.connect(port) as first:
        first.add_spi_module(D5A, SpiModuleType.D5A)
        first.set_voltage(D5A, 3, 1.0)

    with SpiRack.connect(port) as second:
        second.add_spi_module(D5A, SpiModuleType.D5A)

        assert second.get_voltage(D5A, 3) == 1.0


@pytest.mark.parametrize(
    ("call", "message"),
    [
        (
            lambda rack: rack.set_current(S4G, 0, 0.06),
            ("invalid input: 0.06 A is outside the span of dac 0 of module 2, 'range_max_bi', "
            "which is -0.05 A to 0.05 A"),
        ),
        (
            lambda rack: rack.set_voltage(S4G, 0, 0.0),
            "invalid input: module 2 is an S4g, which outputs currents, not voltages",
        ),
        (
            lambda rack: rack.get_current(9, 0),
            "invalid input: no module was added at address 9; add it with 'add_spi_module'",
        ),
        (
            lambda rack: rack.set_voltage(D5A, 16, 0.0),
            "invalid input: a D5a has dacs 0 to 15, not 16",
        ),
        (
            lambda rack: rack.add_spi_module(S4G, SpiModuleType.S4G),
            "invalid input: module 2 was already added, as an S4g",
        ),
        (
            lambda rack: rack.set_span(S4G, 0, Span.RANGE_4V_BI),
            ("invalid input: 'range_4V_bi' is a span of a D5a; module 2 is an S4g, which has "
            "range_max_uni, range_max_bi, range_min_bi"),
        ),
        (
            lambda rack: rack.set_ramp(S4G, 0, Ramp(rate=0.0, max_step=1e-3)),
            "invalid input: the 'rate' of a ramp is above 0, not 0",
        ),
        (
            lambda rack: rack.set_current(-1, 0, 0.0),
            "invalid input: -1 is not a module address: it is a whole number from 0 to 255",
        ),
        (
            lambda rack: rack.set_current(S4G, 256, 0.0),
            "invalid input: 256 is not a dac: it is a whole number from 0 to 255",
        ),
        (
            lambda rack: rack.set_current(S4G, 0, float("nan")),
            ("invalid input: NaN A is outside the span of dac 0 of module 2, 'range_max_bi', "
            "which is -0.05 A to 0.05 A"),
        ),
    ],
)
def test_what_cannot_be_done_is_invalid_input(rack: SpiRack, call, message: str) -> None:
    with pytest.raises(ControlError) as raised:
        call(rack)

    assert raised.value.kind == ErrorKind.INVALID_INPUT
    assert str(raised.value) == message


def test_a_wrong_type_is_a_type_error(rack: SpiRack) -> None:
    with pytest.raises(TypeError):
        rack.set_current(S4G, 0, "much")
    with pytest.raises(TypeError):
        rack.set_current("two", 0, 0.0)
    with pytest.raises(TypeError):
        rack.add_spi_module(5, 4)
    with pytest.raises(TypeError):
        rack.add_spi_module(5, "S4g")
    with pytest.raises(TypeError):
        rack.set_span(S4G, 0, "range_max_bi")
    with pytest.raises(TypeError):
        rack.set_ramp(S4G, 0, {"rate": 1.0, "max_step": 0.1})


def test_a_port_that_is_not_there_is_a_connection_error() -> None:
    with pytest.raises(ControlError) as raised:
        SpiRack.connect("/dev/qrace-control-no-such-port")

    assert raised.value.kind == ErrorKind.CONNECTION
    assert "/dev/qrace-control-no-such-port" in str(raised.value)
    with pytest.raises(ControlError, match="cannot connect to 'socket://127.0.0.1'") as raised:
        SpiRack.connect("socket://127.0.0.1")
    assert raised.value.kind == ErrorKind.CONNECTION


def test_a_rack_takes_one_connection_at_a_time(port: str) -> None:
    with SpiRack.connect(port):
        with pytest.raises(ControlError, match="a rack takes one connection at a time") as raised:
            SpiRack.connect(port)

        assert raised.value.kind == ErrorKind.CONNECTION
        assert ("closed the connection" if port.startswith("socket://") else "is in use") in str(raised.value)
    SpiRack.connect(port).close()


def test_a_set_to_an_address_with_no_module_is_a_protocol_error(port: str) -> None:
    with SpiRack.connect(port) as rack:
        rack.add_spi_module(9, SpiModuleType.S4G)

        with pytest.raises(ControlError, match="is an S4g at address 9") as raised:
            rack.set_current(9, 0, 1e-3)

        assert raised.value.kind == ErrorKind.PROTOCOL


def test_a_closed_rack_is_refused(port: str) -> None:
    rack = SpiRack.connect(port)
    rack.close()
    rack.close()

    with pytest.raises(ControlError, match="the SPI rack is closed") as raised:
        rack.get_temperature()

    assert raised.value.kind == ErrorKind.INVALID_INPUT
    with pytest.raises(ControlError, match="not a timeout"):
        SpiRack.connect(port, timeout=-1.0)
