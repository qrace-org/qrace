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

"""The chip and the wiring: what they refuse when they are made or read."""

import json
from pathlib import Path

import pytest

from rfqontrol import ErrorKind, RfqontrolError
from rfqontrol.twin import (
    BiasLine,
    Crosstalk,
    Chip,
    Connector,
    Coupler,
    Feedline,
    FluxLine,
    PhaseDirection,
    Resonator,
    Transmon,
    Wiring,
)

DATA = Path(__file__).resolve().parents[3] / "crates/rfqontrol-twin/tests/data"
TRANSMON = {
    "frequency": 4.8e9,
    "anharmonicity": -230e6,
    "rabi_frequency": 25e6,
    "t1": 60e-6,
    "t2": 50e-6,
}
RESONATOR = {
    "frequency": 6.5e9,
    "dispersive_shift": -1e6,
    "bare_frequency": 6.502e9,
    "critical_amplitude": 0.5,
    "internal_quality": 1e6,
    "coupling_quality": 2e4,
}
COUPLER = {
    "transmons": ("q0", "q1"),
    "max_frequency": 7.3e9,
    "anharmonicity": -75e6,
    "couplings": (77e6, 80e6),
    "flux_per_amplitude": 0.25,
}


def get_chip(**changes) -> Chip:
    return Chip(
        **{
            "transmons": {"q0": Transmon(**TRANSMON), "q1": Transmon(**TRANSMON)},
            "resonators": {"q0": Resonator(**RESONATOR), "q1": Resonator(**RESONATOR)},
            **changes,
        }
    )


def get_connector() -> Connector:
    return Connector(component="cluster", slot=1, index=0)


def test_a_class_that_is_made_has_the_attributes_it_was_given():
    transmon = Transmon(**{**TRANSMON, "t1": 1})
    chip = get_chip(flux_phase_bins=64)

    assert transmon.t1 == 1.0 and isinstance(transmon.t1, float)
    assert transmon.phase_direction is PhaseDirection.BEHIND
    assert chip.flux_phase_bins == 64
    assert chip.transmons["q0"] == Transmon(**TRANSMON)
    assert Coupler(**COUPLER).transmons == ("q0", "q1")


def test_a_class_cannot_be_changed_after_it_is_made():
    transmon = Transmon(**TRANSMON)
    chip = get_chip()

    with pytest.raises(AttributeError):
        transmon.t1 = 2.0  # type: ignore[misc]
    # What an attribute returns is a copy: changing it leaves the chip as it is.
    chip.transmons["q2"] = Transmon(**TRANSMON)
    assert sorted(chip.transmons) == ["q0", "q1"]


def test_defaults_are_those_rust_reads_a_file_with():
    text = (
        "[transmons.q0]\n"
        + "".join(f"{key} = {value!r}\n" for key, value in TRANSMON.items())
        + "[resonators.q0]\n"
        + "".join(f"{key} = {value!r}\n" for key, value in RESONATOR.items())
        + "[couplers.c]\ntransmons = ['q0', 'q1']\nmax_frequency = 7.3e9\nanharmonicity = -75e6\n"
        + "couplings = [77e6, 80e6]\nflux_per_amplitude = 0.25\n"
        + "[transmons.q1]\n"
        + "".join(f"{key} = {value!r}\n" for key, value in TRANSMON.items())
        + "[resonators.q1]\n"
        + "".join(f"{key} = {value!r}\n" for key, value in RESONATOR.items())
    )
    wiring = "drives = {}\n[[feedlines]]\ntransmons = ['q0']\n"
    wiring += "source = {component = 'cluster', slot = 1, index = 0}\n"
    wiring += "sink = {component = 'cluster', slot = 1, index = 0}\n"

    assert Chip.from_toml(text) == get_chip(couplers={"c": Coupler(**COUPLER)})
    assert Wiring.from_toml(wiring) == Wiring(
        drives={},
        feedlines=[Feedline(transmons=["q0"], source=get_connector(), sink=get_connector())],
    )


@pytest.mark.parametrize(
    "make, expected",
    [
        (lambda: Transmon(**{**TRANSMON, "frequncy": 1.0}), "unexpected keyword argument 'frequncy'"),
        (lambda: Transmon(**{**TRANSMON, "t1": "60e-6"}), "Transmon.t1 must be a number, not str"),
        (lambda: Transmon(**{**TRANSMON, "t1": True}), "Transmon.t1 must be a number, not bool"),
        (lambda: Transmon(**{**TRANSMON, "t1": None}), "Transmon.t1 must be a number, not NoneType"),
        (lambda: Transmon(**{**TRANSMON, "phase_direction": "ahead"}), "must be PhaseDirection, not str"),
        (lambda: Transmon(**{k: v for k, v in TRANSMON.items() if k != "t2"}), "missing required keyword argument 't2'"),
        (lambda: Transmon(1.0), "positional"),
        (lambda: Coupler(**{**COUPLER, "transmons": "q0q1"}), "Coupler.transmons must be a sequence, not str"),
        (lambda: Coupler(**{**COUPLER, "couplings": (1.0, "2")}), r"Coupler.couplings\[1\] must be a number"),
        (lambda: Coupler(**{**COUPLER, "t1": "1"}), "Coupler.t1 must be"),
        (lambda: get_chip(transmons={"q0": TRANSMON}), r"Chip.transmons\['q0'\] must be Transmon, not dict"),
        (lambda: get_chip(transmons=[Transmon(**TRANSMON)]), "Chip.transmons must be a mapping"),
        (lambda: get_chip(transmons={0: Transmon(**TRANSMON)}), "a key of Chip.transmons must be a str"),
        (lambda: get_chip(static_zz=1), "Chip.static_zz must be a bool, not int"),
        (lambda: get_chip(noise_seed=1.5), "Chip.noise_seed must be an int"),
        (lambda: Connector(component="cluster", slot=1.0, index=0), "Connector.slot must be an int"),
        (lambda: Wiring(drives={}, feedlines=[{}]), r"Wiring.feedlines\[0\] must be Feedline, not dict"),
        (lambda: Wiring(drives={}, feedlines="none"), "Wiring.feedlines must be a sequence"),
        (lambda: get_chip().replace(tone=1), "unexpected keyword argument 'tone'"),
        (lambda: get_chip().replace(static_zz="yes"), "Chip.static_zz must be a bool"),
    ],
)
def test_a_class_with_the_wrong_type_or_name_is_never_made(make, expected):
    with pytest.raises(TypeError, match=expected):
        make()


@pytest.mark.parametrize(
    "make, expected",
    [
        (lambda: Transmon(**{**TRANSMON, "t2": 150e-6}), "twice its t1"),
        (lambda: Transmon(**{**TRANSMON, "anharmonicity": 230e6}), "anharmonicity of the transmon"),
        (lambda: Transmon(**{**TRANSMON, "t1": 0.0}), "t1 of the transmon"),
        (lambda: Transmon(**{**TRANSMON, "frequency": float("nan")}), "frequency of the transmon"),
        (lambda: Resonator(**{**RESONATOR, "internal_quality": -1.0}), "internal_quality of the resonator"),
        (lambda: Coupler(**{**COUPLER, "transmons": ("q0",)}), "Coupler.transmons has 1 values, and must have 2"),
        (lambda: Coupler(**{**COUPLER, "asymmetry": 2.0}), "asymmetry of the coupler"),
        (lambda: Coupler(**{**COUPLER, "transmons": ("q0", "q0")}), "to itself"),
        (lambda: Coupler(**{**COUPLER, "t1": 1e-6}), "t1 and t2 together"),
        (lambda: Connector(component="", slot=1, index=0), "the connector names no cluster"),
        (lambda: Connector(component="cluster", slot=0, index=0), "slot 0"),
        (lambda: Connector(component="cluster", slot=-1, index=0), "Connector.slot is -1"),
        (lambda: Connector(component="cluster", slot=1, index=0, gain=float("nan")), "gain of the connector is NaN"),
        (lambda: Feedline(transmons=(), source=get_connector(), sink=get_connector()), "at least one transmon"),
        (lambda: Feedline(transmons=("q0",), source=get_connector(), sink=get_connector(), delay=-1), "delay below 0"),
        (lambda: FluxLine(port=get_connector(), mixer_frequency=-1.0), "mixer_frequency of the flux line"),
        (lambda: BiasLine(component="spi", module=0, dac=0), "modules are at 1 to 15"),
        (lambda: BiasLine(component="spi", module=256, dac=0), "BiasLine.module is 256"),
        (lambda: BiasLine(component="spi", module=1, dac=0, resistance=0.0), "finite resistance above 0"),
        (lambda: Crosstalk(line="q0", transmon="q1", gain=-0.1), "gain below 0"),
        (lambda: Crosstalk(line="q0", transmon="q0", gain=0.1), "a line's to its own transmon"),
        (lambda: Transmon(**TRANSMON, residual_population=0.5), "residual_population of the transmon is 0.5"),
        (lambda: Transmon(**TRANSMON, frequency_drift=-1.0), "frequency_drift of the transmon is -1"),
        (lambda: get_chip(resonators={}), "must be the same names"),
        (lambda: get_chip(noise_seed=-1), "Chip.noise_seed is -1, and must be from 0 to"),
        (lambda: get_chip(flux_phase_bins=2**32), "Chip.flux_phase_bins is 4294967296"),
        (lambda: get_chip(flux_phase_bins=3), "flux_phase_bins of the chip is 3"),
        (lambda: get_chip(couplers={"c": Coupler(**{**COUPLER, "transmons": ("q0", "q2")})}), "lacks"),
        (lambda: get_chip().replace(flux_phase_bins=3), "flux_phase_bins of the chip is 3"),
    ],
)
def test_a_class_with_a_value_out_of_its_range_is_never_made(make, expected):
    with pytest.raises(RfqontrolError, match=expected) as raised:
        make()
    assert raised.value.kind == ErrorKind.INVALID_INPUT


@pytest.mark.parametrize("name", ["pair", "deep"])
def test_a_chip_and_a_wiring_are_read_from_a_file_of_each_format(name, tmp_path):
    folder = DATA if name == "pair" else DATA / "deep"
    chip = Chip.from_file(folder / ("pair_chip.toml" if name == "pair" else "chip.toml"))
    wiring = Wiring.from_file(folder / ("pair_wiring.toml" if name == "pair" else "wiring.toml"))

    for suffix in (".json", ".yaml"):
        # JSON is YAML too.
        (tmp_path / f"chip{suffix}").write_text(json.dumps(chip.to_dict()))
        (tmp_path / f"wiring{suffix}").write_text(json.dumps(wiring.to_dict()))
        assert Chip.from_file(tmp_path / f"chip{suffix}") == chip
        assert Wiring.from_file(tmp_path / f"wiring{suffix}") == wiring
    assert Chip.from_json(json.dumps(chip.to_dict())) == chip
    assert Wiring.from_json(json.dumps(wiring.to_dict())) == wiring
    assert Chip.from_dict(chip.to_dict()) == chip
    assert Wiring.from_dict(wiring.to_dict()) == wiring


def test_a_file_that_is_wrong_is_never_made_into_a_class(tmp_path):
    for text, expected in (
        ("noise_seed = -1\n", "invalid value"),
        ("[transmons.q0]\nfrequency = 'x'\n", "invalid type"),
        ("tone = 1\n", "unknown field"),
        ((DATA / "pair_chip.toml").read_text().replace("[", "flux_phase_bins = 1\n[", 1), "flux_phase_bins of the chip is 1"),
    ):
        with pytest.raises(RfqontrolError, match=expected) as raised:
            Chip.from_toml(text)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
    for text, expected in (
        ("drives = {}\nfeedlines = []\nbogus = 1\n", "unknown field"),
        ("drives = {}\nfeedlines = [{transmons = [], source = {component = 'c', slot = 1, index = 0}, sink = {component = 'c', slot = 1, index = 0}}]\n", "at least one transmon"),
        ("drives = {q0 = {component = 'c', slot = 1, index = 0, gain = nan}}\nfeedlines = []\n", "gain of the drive line of q0"),
    ):
        with pytest.raises(RfqontrolError, match=expected) as raised:
            Wiring.from_toml(text)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
    unknown = tmp_path / "chip.ini"
    unknown.write_text("")
    with pytest.raises(RfqontrolError, match="is none of json, yaml, yml and toml"):
        Chip.from_file(unknown)
    with pytest.raises(TypeError):
        Chip.from_toml(b"")  # type: ignore[arg-type]


def test_from_dict_refuses_anything_wrong_as_invalid_input():
    chip = get_chip().to_dict()

    for data, expected in (
        ({**chip, "tone": 1}, "Chip has no 'tone'"),
        ({"resonators": chip["resonators"]}, "Chip lacks 'transmons'"),
        ({**chip, "static_zz": "yes"}, "Chip.static_zz must be a bool, not str"),
        ({**chip, "transmons": {"q0": {**TRANSMON, "phase_direction": "sideways"}}}, r"Chip.transmons\['q0'\].phase_direction"),
        ({**chip, "noise_seed": -1}, "Chip.noise_seed is -1"),
        ({**chip, "flux_phase_bins": 3}, "flux_phase_bins of the chip is 3"),
    ):
        with pytest.raises(RfqontrolError, match=expected) as raised:
            Chip.from_dict(data)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
    with pytest.raises(TypeError, match="Chip.from_dict takes a mapping, not list"):
        Chip.from_dict([])  # type: ignore[arg-type]


def test_every_attribute_goes_through_its_plain_values_and_back():
    chip = get_chip(
        transmons={"q0": Transmon(**TRANSMON, residual_population=0.02, frequency_drift=1e3), "q1": Transmon(**TRANSMON)},
        couplers={"c": Coupler(**{**COUPLER, "t1": 1e-6, "t2": 1e-6, "asymmetry": 0.1, "direct_coupling": 1e6, "flux_offset": 0.25, "flux_per_current": 2.0})},
        noise_seed=3,
        flux_phase_bins=64,
        static_zz=False,
    )
    wiring = Wiring(
        drives={"q0": Connector(component="c", slot=1, index=0, gain=-3.0)},
        feedlines=(Feedline(transmons=("q0",), source=get_connector(), sink=get_connector(), noise=0.01, delay=5),),
        fluxes={"c": FluxLine(port=get_connector(), mixer_frequency=4.4e9)},
        biases={"c": BiasLine(component="spi", module=2, dac=3, resistance=100.0)},
        crosstalk=(Crosstalk(line="q0", transmon="q1", gain=0.05, phase=30.0),),
    )

    for value in (chip, wiring):
        plain = value.to_dict()
        assert json.loads(json.dumps(plain)) == plain
        assert type(value).from_dict(plain) == value
        assert type(value).from_json(json.dumps(plain)) == value
    assert chip.to_dict()["couplers"]["c"]["transmons"] == ["q0", "q1"]
    assert chip.to_dict()["transmons"]["q0"]["phase_direction"] == "behind"
