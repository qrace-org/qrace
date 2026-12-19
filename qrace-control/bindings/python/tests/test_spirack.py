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

"""A Qblox SPI rack, emulated on a pseudo-terminal."""

import sys
import threading
import time

import pytest
from rfqontrol import RfqontrolError
from rfqontrol.spirack import SpiRack

pytestmark = pytest.mark.skipif(sys.platform == "win32", reason="the emulated rack needs Unix")

S4G = 2
D5A = 4


@pytest.fixture
def rack(port: str):
    with SpiRack.connect(port, timeout=5.0) as connected:
        connected.add_spi_module(S4G, "S4g")
        connected.add_spi_module(D5A, "D5a")
        yield connected


def test_a_current_and_a_voltage_are_set_and_read_back(rack: SpiRack) -> None:
    rack.set_current(S4G, 1, 12.5e-3)
    rack.set_voltage(D5A, 9, -1.0)

    assert rack.get_current(S4G, 1) == pytest.approx(12.5e-3, abs=1e-12)
    assert rack.get_voltage(D5A, 9) == -1.0
    assert rack.get_current(S4G, 0) == 0.0
    assert rack.get_modules() == {S4G: "S4g", D5A: "D5a"}


def test_the_controller_reports_its_version_temperature_and_batteries(rack: SpiRack) -> None:
    positive, negative = rack.get_battery_voltages()

    assert rack.get_firmware_version() == "v1.0"
    assert rack.get_temperature() == 25.0
    assert positive == pytest.approx(6.0, abs=2e-3)
    assert negative == pytest.approx(-6.0, abs=2e-3)


def test_a_span_changes_and_keeps_the_value(rack: SpiRack) -> None:
    rack.set_voltage(D5A, 0, 1.5)

    rack.set_span(D5A, 0, "range_2V_bi")

    assert rack.get_span(D5A, 0) == "range_2V_bi"
    assert rack.get_voltage(D5A, 0) == 1.5
    assert rack.get_stepsize(D5A, 0) == 4.0 / 2**18
    assert rack.get_span(S4G, 0) == "range_max_bi"
    assert rack.get_stepsize(S4G, 0) == 0.1 / 2**18


def test_a_ramp_takes_its_time_and_does_not_hold_the_interpreter(rack: SpiRack) -> None:
    rack.set_ramp(D5A, 2, rate=10.0, max_step=0.1)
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
    assert rack.get_ramp(D5A, 2) == {"rate": 10.0, "max_step": 0.1}
    assert rack.get_ramp(D5A, 3) is None
    rack.clear_ramp(D5A, 2)
    assert rack.get_ramp(D5A, 2) is None


def test_every_dac_goes_to_zero(rack: SpiRack) -> None:
    rack.set_current(S4G, 3, -20e-3)
    rack.set_voltage(D5A, 15, 3.5)

    rack.set_dacs_zero()

    assert [rack.get_current(S4G, dac) for dac in range(4)] == [0.0] * 4
    assert [rack.get_voltage(D5A, dac) for dac in range(16)] == [0.0] * 16


def test_a_rack_keeps_what_it_was_set_to_between_connections(port: str) -> None:
    with SpiRack.connect(port) as first:
        first.add_spi_module(D5A, "D5a")
        first.set_voltage(D5A, 3, 1.0)

    with SpiRack.connect(port) as second:
        second.add_spi_module(D5A, "D5a")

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
            lambda rack: rack.add_spi_module(5, "S5k"),
            "invalid input: 'S5k' is not a module type; there are S4g and D5a",
        ),
        (
            lambda rack: rack.add_spi_module(S4G, "S4g"),
            "invalid input: module 2 was already added, as an S4g",
        ),
        (
            lambda rack: rack.set_span(S4G, 0, "range_4V_bi"),
            ("invalid input: 'range_4V_bi' is a span of a D5a; module 2 is an S4g, which has "
            "range_max_uni, range_max_bi, range_min_bi"),
        ),
        (
            lambda rack: rack.set_ramp(S4G, 0, rate=0.0, max_step=1e-3),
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
    with pytest.raises(RfqontrolError) as raised:
        call(rack)

    assert raised.value.kind == "invalid_input"
    assert str(raised.value) == message


def test_a_wrong_type_is_a_type_error(rack: SpiRack) -> None:
    with pytest.raises(TypeError):
        rack.set_current(S4G, 0, "much")
    with pytest.raises(TypeError):
        rack.set_current("two", 0, 0.0)
    with pytest.raises(TypeError):
        rack.add_spi_module(5, 4)


def test_a_port_that_is_not_there_is_a_connection_error() -> None:
    with pytest.raises(RfqontrolError) as raised:
        SpiRack.connect("/dev/rfqontrol-no-such-port")

    assert raised.value.kind == "connection"
    assert "/dev/rfqontrol-no-such-port" in str(raised.value)


def test_a_rack_takes_one_connection_at_a_time(port: str) -> None:
    with SpiRack.connect(port):
        with pytest.raises(RfqontrolError, match="is in use") as raised:
            SpiRack.connect(port)

        assert raised.value.kind == "connection"
    SpiRack.connect(port).close()


def test_a_set_to_an_address_with_no_module_is_a_protocol_error(port: str) -> None:
    with SpiRack.connect(port) as rack:
        rack.add_spi_module(9, "S4g")

        with pytest.raises(RfqontrolError, match="is an S4g at address 9") as raised:
            rack.set_current(9, 0, 1e-3)

        assert raised.value.kind == "protocol"


def test_a_closed_rack_is_refused(port: str) -> None:
    rack = SpiRack.connect(port)
    rack.close()
    rack.close()

    with pytest.raises(RfqontrolError, match="the SPI rack is closed") as raised:
        rack.get_temperature()

    assert raised.value.kind == "invalid_input"
    with pytest.raises(RfqontrolError, match="not a timeout"):
        SpiRack.connect(port, timeout=-1.0)
