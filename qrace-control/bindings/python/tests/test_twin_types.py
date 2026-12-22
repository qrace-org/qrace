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

"""The typed chip and wiring: what they refuse when they are made, and that they are Rust's."""

import dataclasses
import json
from pathlib import Path

import pytest

from rfqontrol import ErrorKind, RfqontrolError, _native
from rfqontrol.twin import (
    BiasLine,
    Chip,
    Connector,
    Coupler,
    Feedline,
    FluxLine,
    PhaseDirection,
    Resonator,
    TextFormat,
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


def test_a_class_that_is_made_has_the_attributes_it_was_given():
    transmon = Transmon(**TRANSMON)

    assert transmon.t1 == 60e-6
    assert transmon.phase_direction is PhaseDirection.BEHIND
    assert get_chip(flux_phase_bins=64).flux_phase_bins == 64


def test_a_number_is_a_float_and_a_class_is_not_changed_after_it_is_made():
    transmon = Transmon(**{**TRANSMON, "t1": 1})
    assert isinstance(transmon.t1, float)
    with pytest.raises(dataclasses.FrozenInstanceError):
        transmon.t1 = 2.0  # type: ignore[misc]
    chip = get_chip()
    with pytest.raises(TypeError):
        chip.transmons["q2"] = Transmon(**TRANSMON)  # type: ignore[index]


@pytest.mark.parametrize(
    "make, expected",
    [
        (lambda: Transmon(**{**TRANSMON, "frequncy": 1.0}), "unexpected keyword argument 'frequncy'"),
        (lambda: Transmon(**{**TRANSMON, "t1": "60e-6"}), "Transmon.t1 must be a number, not str"),
        (lambda: Transmon(**{**TRANSMON, "t1": True}), "Transmon.t1 must be a number, not bool"),
        (lambda: Transmon(**{**TRANSMON, "t1": None}), "Transmon.t1 must be a number, not NoneType"),
        (lambda: Transmon(**{**TRANSMON, "phase_direction": "ahead"}), "must be PhaseDirection, not str"),
        (lambda: Transmon(**{k: v for k, v in TRANSMON.items() if k != "t2"}), "missing 1 required"),
        (lambda: Coupler(**{**COUPLER, "transmons": ("q0",)}), "must hold 2 values, not 1"),
        (lambda: Coupler(**{**COUPLER, "transmons": "q0q1"}), "must be tuple"),
        (lambda: Coupler(**{**COUPLER, "couplings": (1.0, "2")}), r"couplings\[1\] must be a number"),
        (lambda: Coupler(**{**COUPLER, "t1": "1"}), "Coupler.t1 must be"),
        (lambda: get_chip(transmons={"q0": TRANSMON}), r"Chip.transmons\['q0'\] must be Transmon, not dict"),
        (lambda: get_chip(transmons=[Transmon(**TRANSMON)]), "Chip.transmons must be"),
        (lambda: get_chip(transmons={0: Transmon(**TRANSMON)}), "a key of Chip.transmons must be"),
        (lambda: get_chip(static_zz=1), "Chip.static_zz must be bool, not int"),
        (lambda: get_chip(noise_seed=-1), "Chip.noise_seed is -1, and must be from 0 to"),
        (lambda: get_chip(noise_seed=1.5), "Chip.noise_seed must be a whole number"),
        (lambda: get_chip(flux_phase_bins=2**32), "Chip.flux_phase_bins is"),
        (lambda: Connector(component="cluster", slot=-1, index=0), "Connector.slot is -1"),
        (lambda: Connector(component="cluster", slot=1.0, index=0), "Connector.slot must be a whole"),
        (lambda: Connector(component="clu\0ster", slot=1, index=0), "holds a zero byte"),
        (lambda: BiasLine(component="spi", module=256, dac=0), "BiasLine.module is 256"),
        (lambda: Wiring(drives={}, feedlines=[{}]), r"Wiring.feedlines\[0\] must be Feedline, not dict"),
        (lambda: Wiring(drives={}, feedlines="none"), "Wiring.feedlines must be"),
    ],
)
def test_a_class_with_the_wrong_type_or_name_is_never_made(make, expected):
    with pytest.raises(TypeError, match=expected):
        make()


@pytest.mark.parametrize(
    "make, expected",
    [
        (lambda: Transmon(**{**TRANSMON, "t2": 150e-6}), "twice its t1"),
        (lambda: Transmon(**{**TRANSMON, "anharmonicity": 230e6}), "anharmonicity of this transmon"),
        (lambda: Transmon(**{**TRANSMON, "t1": 0.0}), "t1 of this transmon"),
        (lambda: Transmon(**{**TRANSMON, "frequency": float("nan")}), "frequency of this transmon"),
        (lambda: Resonator(**{**RESONATOR, "internal_quality": -1.0}), "internal_quality of this resonator"),
        (lambda: Coupler(**{**COUPLER, "asymmetry": 2.0}), "asymmetry of this coupler"),
        (lambda: Coupler(**{**COUPLER, "transmons": ("q0", "q0")}), "to itself"),
        (lambda: Coupler(**{**COUPLER, "t1": 1e-6}), "t1 and t2 together"),
        (lambda: Feedline(transmons=(), source=get_connector(), sink=get_connector()), "at least one transmon"),
        (lambda: Feedline(transmons=("q0",), source=get_connector(), sink=get_connector(), delay=-1), "delay below 0"),
        (lambda: FluxLine(port=get_connector(), mixer_frequency=-1.0), "mixer_frequency of this flux line"),
        (lambda: BiasLine(component="spi", module=0, dac=0), "modules are at 1 to 15"),
        (lambda: BiasLine(component="spi", module=1, dac=0, resistance=0.0), "finite resistance above 0"),
        (lambda: get_chip(resonators={}), "must be the same names"),
        (lambda: get_chip(flux_phase_bins=3), "flux_phase_bins of the chip is 3"),
        (lambda: get_chip(couplers={"c": Coupler(**{**COUPLER, "transmons": ("q0", "q2")})}), "lacks"),
        (lambda: Wiring(drives={"q0": Connector(component="c", slot=1, index=0, gain=float("inf"))}, feedlines=()), "gain of the drive line of q0"),
    ],
)
def test_a_class_with_a_value_out_of_its_range_is_never_made(make, expected):
    with pytest.raises(RfqontrolError, match=expected) as raised:
        make()
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def get_connector() -> Connector:
    return Connector(component="cluster", slot=1, index=0)


@pytest.mark.parametrize("name", ["pair", "deep"])
def test_a_chip_and_a_wiring_are_read_from_a_file_of_each_format(name, tmp_path):
    folder = DATA if name == "pair" else DATA / "deep"
    chip = Chip.from_file(folder / ("pair_chip.toml" if name == "pair" else "chip.toml"))
    wiring = Wiring.from_file(folder / ("pair_wiring.toml" if name == "pair" else "wiring.toml"))
    for text_format, suffix in ((TextFormat.JSON, ".json"), (TextFormat.JSON, ".JSON")):
        (tmp_path / f"chip{suffix}").write_text(json.dumps(chip.to_dict()))
        (tmp_path / f"wiring{suffix}").write_text(json.dumps(wiring.to_dict()))
        assert Chip.from_file(tmp_path / f"chip{suffix}") == chip
        assert Wiring.from_file(tmp_path / f"wiring{suffix}") == wiring
    assert Chip.from_json(json.dumps(chip.to_dict())) == chip
    assert Wiring.from_json(json.dumps(wiring.to_dict())) == wiring


def test_a_file_that_is_wrong_is_never_made_into_a_class(tmp_path):
    for text, expected in (
        ("noise_seed = -1\n", "invalid value"),
        ("[transmons.q0]\nfrequency = 'x'\n", "invalid type"),
        ("tone = 1\n", "unknown field"),
        ((DATA / "pair_chip.toml").read_text().replace("[", "flux_phase_bins = 1\n[", 1), "flux_phase_bins of the chip is 1"),
    ):
        with pytest.raises(RfqontrolError, match=expected):
            Chip.from_toml(text)
    for text, expected in (
        ("drives = {}\nfeedlines = []\nbogus = 1\n", "unknown field"),
        ("drives = {}\nfeedlines = [{transmons = [], source = {component = 'c', slot = 1, index = 0}, sink = {component = 'c', slot = 1, index = 0}}]\n", "at least one transmon"),
    ):
        with pytest.raises(RfqontrolError, match=expected):
            Wiring.from_toml(text)
    unknown = tmp_path / "chip.ini"
    unknown.write_text("")
    with pytest.raises(RfqontrolError, match="none of .json"):
        Chip.from_file(unknown)
    with pytest.raises(TypeError, match="must be a str"):
        Chip.from_toml(b"")  # type: ignore[arg-type]


def test_from_dict_refuses_what_the_classes_do_not_have_or_what_is_of_the_wrong_type():
    chip = get_chip().to_dict()
    assert Chip.from_dict(chip) == get_chip()
    with pytest.raises(TypeError, match="has no tone"):
        Chip.from_dict({**chip, "tone": 1})
    with pytest.raises(TypeError, match=r"Chip.transmons\['q0'\].phase_direction is 'sideways'"):
        Chip.from_dict({**chip, "transmons": {"q0": {**TRANSMON, "phase_direction": "sideways"}}})
    with pytest.raises(TypeError, match="must be a mapping"):
        Chip.from_dict([])  # type: ignore[arg-type]


@pytest.mark.parametrize(
    "folder, chip_name, wiring_name",
    [(DATA, "pair_chip.toml", "pair_wiring.toml"), (DATA / "deep", "chip.toml", "wiring.toml")],
)
def test_the_classes_have_the_attributes_of_the_rust_ones_and_no_more(folder, chip_name, wiring_name):
    """Rust writes every attribute of what it reads, and refuses one that it does not have."""
    for reader, cls, name in (
        (_native.read_chip, Chip, chip_name),
        (_native.read_wiring, Wiring, wiring_name),
    ):
        rust = reader((folder / name).read_text(), "toml")
        # as JSON has it, which has lists for the tuples that Python makes of Rust's pairs
        assert cls.from_dict(rust).to_dict() == json.loads(json.dumps(rust))


def test_every_optional_attribute_is_set_where_rust_has_it_too():
    chip = get_chip(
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
    )
    _native.check_chip(chip.to_dict())
    _native.check_wiring(wiring.to_dict())
    assert {field.name for field in dataclasses.fields(Chip)} == set(chip.to_dict())
    assert {field.name for field in dataclasses.fields(Wiring)} == set(wiring.to_dict())
    assert Chip.from_dict(chip.to_dict()) == chip
    assert Wiring.from_dict(wiring.to_dict()) == wiring
