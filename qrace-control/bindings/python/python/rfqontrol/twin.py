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

"""The twin: a chip behind an emulated cluster and SPI racks, for tests.

A chip and its wiring are typed classes, made of the attributes that Rust reads. A class that
exists has been checked, in its types and in its ranges, and cannot change, so a twin that is
started from them is refused for what is between them, and not for a misspelled name::

    chip = Chip(
        transmons={"q0": Transmon(frequency=4.8e9, anharmonicity=-230e6, rabi_frequency=25e6,
                                  t1=60e-6, t2=50e-6)},
        resonators={"q0": Resonator(frequency=6.5e9, dispersive_shift=-1e6, bare_frequency=6.502e9,
                                    critical_amplitude=0.5, internal_quality=1e6,
                                    coupling_quality=2e4)},
    )
    wiring = Wiring(
        drives={"q0": Connector(component="cluster", slot=2, index=1)},
        feedlines=(Feedline(transmons=("q0",), source=Connector(component="cluster", slot=4, index=0),
                            sink=Connector(component="cluster", slot=4, index=0)),),
    )
    with Twin.start(chip, wiring) as twin:
        ...

A chip or a wiring that is in a file is read by `Chip.from_file` and `Wiring.from_file`, or from text
by `from_toml`, `from_json` and `from_yaml`, which check it as they read it.
"""

import os
from collections.abc import Mapping
from dataclasses import dataclass, field
from enum import Enum
from types import TracebackType
from typing import Annotated, Any, TypeVar

from rfqontrol import _native
from rfqontrol._native import ErrorKind, RfqontrolError
from rfqontrol._typed import Model, Range

__all__ = [
    "BiasLine",
    "Chip",
    "Connector",
    "Coupler",
    "Feedline",
    "FluxLine",
    "ModuleType",
    "PhaseDirection",
    "Resonator",
    "TextFormat",
    "Transmon",
    "Twin",
    "Wiring",
]

U8 = Annotated[int, Range(0, 2**8 - 1)]
U16 = Annotated[int, Range(0, 2**16 - 1)]
U32 = Annotated[int, Range(0, 2**32 - 1)]
U64 = Annotated[int, Range(0, 2**64 - 1)]

DocumentT = TypeVar("DocumentT", "Chip", "Wiring")


class TextFormat(Enum):
    """How the text of a chip or a wiring is written."""

    JSON = "json"
    YAML = "yaml"
    TOML = "toml"


_EXTENSIONS = {
    ".json": TextFormat.JSON,
    ".yaml": TextFormat.YAML,
    ".yml": TextFormat.YAML,
    ".toml": TextFormat.TOML,
}


class PhaseDirection(Enum):
    """Where a drive's carrier goes by a positive phase shift."""

    AHEAD = "ahead"
    """Ahead, as Qblox documents."""
    BEHIND = "behind"
    """Behind, as the `Rz` of `qblox-scheduler` needs."""


class ModuleType(Enum):
    """The type of a module of a cluster."""

    QCM = "qcm"
    QCM_RF = "qcm-rf"
    QRM = "qrm"
    QRM_RF = "qrm-rf"
    QTM = "qtm"


@dataclass(frozen=True, kw_only=True, slots=True)
class Transmon(Model):
    """A fixed-frequency transmon, as it is, not as its calibration finds it.

    Attributes:
        frequency: Of the transition from |0> to |1>, in Hz.
        anharmonicity: The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
        rabi_frequency: The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
        t1: The relaxation time, in seconds.
        t2: The dephasing time, in seconds: at most twice `t1`.
        phase_direction: Where its drive's carrier goes by a positive phase shift.
    """

    frequency: float
    anharmonicity: float
    rabi_frequency: float
    t1: float
    t2: float
    phase_direction: PhaseDirection = PhaseDirection.BEHIND

    def _check_values(self) -> None:
        _native.check_transmon("this transmon", self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class Resonator(Model):
    """A transmon's readout resonator, a hanger on its feedline.

    Its dip moves with its transmon's level, and towards its bare frequency as the readout grows
    stronger.

    Attributes:
        frequency: Of its dip with its transmon in |0>, at a weak readout, in Hz.
        dispersive_shift: The shift of its dip, in Hz, with its transmon in |1>; twice that in |2>.
        bare_frequency: Of its dip at a readout too strong for the transmon to shift it, in Hz.
        critical_amplitude: The amplitude at the chip at which its dip is half way to its bare frequency.
        internal_quality: Its internal quality factor.
        coupling_quality: Its coupling quality factor.
    """

    frequency: float
    dispersive_shift: float
    bare_frequency: float
    critical_amplitude: float
    internal_quality: float
    coupling_quality: float

    def _check_values(self) -> None:
        _native.check_resonator("this resonator", self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class Coupler(Model):
    """A flux-tunable coupler: a transmon of a SQUID between two transmons.

    Attributes:
        transmons: The names of the two transmons it couples.
        max_frequency: Of its transition from |0> to |1> at zero flux, in Hz.
        anharmonicity: In Hz; negative for a transmon.
        couplings: Its exchange coupling to each of its transmons, in their order, in Hz.
        flux_per_amplitude: The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip.
        asymmetry: Of its SQUID's junctions: the part of its Josephson energy left at half a flux
            quantum, from 0 to 1; 0 for a symmetric SQUID.
        direct_coupling: The exchange coupling between its transmons themselves, in Hz. A chip sets
            it to cancel the ZZ the coupler gives them where it idles.
        t1: Its relaxation time, in seconds; None if it does not decay.
        t2: Its dephasing time, in seconds; given with its `t1`, and at most twice it.
        flux_offset: Its flux, in flux quanta, without a current or a pulse.
        flux_per_current: The flux, in flux quanta, of an ampere of DC current.
    """

    transmons: tuple[str, str]
    max_frequency: float
    anharmonicity: float
    couplings: tuple[float, float]
    flux_per_amplitude: float
    asymmetry: float = 0.0
    direct_coupling: float = 0.0
    t1: float | None = None
    t2: float | None = None
    flux_offset: float = 0.0
    flux_per_current: float = 0.0

    def _check_values(self) -> None:
        _native.check_coupler("this coupler", self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class Connector(Model):
    """An RF output or input of a module of a cluster, and the gain of the cable on it.

    Attributes:
        component: The name of the cluster.
        slot: The slot of the module.
        index: The index of the output or the input on the module.
        gain: The gain of the cable in dB, attenuators and amplifiers together.
    """

    component: str
    slot: U32
    index: U32
    gain: float = 0.0


@dataclass(frozen=True, kw_only=True, slots=True)
class Feedline(Model):
    """A readout feedline: the resonators hanging on it, and where it meets the cluster.

    Attributes:
        transmons: The names of the transmons whose resonators hang on it; at least one.
        source: The output that drives it, with its gain to the chip.
        sink: The input it reaches, with its gain from the chip.
        noise: The standard deviation of the I, and of the Q, that the input averages over a
            microsecond, in full-scale units, before the module's attenuation; 0 or more.
        delay: The time of flight from its output to its input, in ns; 0 or more.
    """

    transmons: tuple[str, ...]
    source: Connector
    sink: Connector
    noise: float = 0.0
    delay: int = 0

    def _check_values(self) -> None:
        _native.check_feedline(self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class FluxLine(Model):
    """A coupler's flux line: the output that drives it, through a mixer if the output is RF.

    Attributes:
        port: The output, with its gain to the chip.
        mixer_frequency: The frequency of the local oscillator that mixes an RF output down, in
            Hz; None for a baseband output.
    """

    port: Connector
    mixer_frequency: float | None = None

    def _check_values(self) -> None:
        _native.check_flux_line("this flux line", self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class BiasLine(Model):
    """A coupler's DC bias: an output of a module of an SPI rack, whose current it takes.

    Attributes:
        component: The name of the rack.
        module: The module's address in the rack, from 1 to 15.
        dac: The output's index on the module.
        resistance: The resistance, in ohms, that turns the voltage of a D5a into a current; None on
            an S4g, which drives a current.
    """

    component: str
    module: U8
    dac: U8
    resistance: float | None = None

    def _check_values(self) -> None:
        _native.check_bias_line("this bias", self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class Chip(Model):
    """A chip: its transmons and their resonators, by transmon name, and its couplers.

    Attributes:
        transmons: Each transmon, by name.
        resonators: The resonator of each transmon, by the transmon's name.
        couplers: Each coupler, by name, between two of the transmons; one to a pair.
        static_zz: Whether two driven transmons pick up the static ZZ of the parked coupler between
            them, which plays them together.
        noise_seed: Seeds which level each reading finds and the noise on it, so that a run reads
            the same each time; fresh for each twin if None.
        flux_phase_bins: How many bins a turn of a flux pulse's carrier phase is rounded to, from 4
            to 2**20, so that the pulses of shots whose phases run on share what they play; None
            leaves them exact. At 64 a population is off by about 1e-3 on a CZ benchmark.
    """

    transmons: Mapping[str, Transmon]
    resonators: Mapping[str, Resonator]
    couplers: Mapping[str, Coupler] = field(default_factory=dict)
    static_zz: bool = True
    noise_seed: U64 | None = None
    flux_phase_bins: U32 | None = None

    def _check_values(self) -> None:
        _native.check_chip(self.to_dict())

    @classmethod
    def from_toml(cls, text: str) -> "Chip":
        """Reads a chip from TOML, checking it as it reads."""
        return _read(cls, _native.read_chip, text, TextFormat.TOML)

    @classmethod
    def from_json(cls, text: str) -> "Chip":
        """Reads a chip from JSON, checking it as it reads."""
        return _read(cls, _native.read_chip, text, TextFormat.JSON)

    @classmethod
    def from_yaml(cls, text: str) -> "Chip":
        """Reads a chip from YAML, checking it as it reads."""
        return _read(cls, _native.read_chip, text, TextFormat.YAML)

    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Chip":
        """Reads a chip from a file of JSON, YAML or TOML, by its extension, checking it as it reads."""
        return _read(cls, _native.read_chip, *_read_file(path))


@dataclass(frozen=True, kw_only=True, slots=True)
class Wiring(Model):
    """How the instruments are wired to the chip.

    Attributes:
        drives: The output that drives each transmon's drive line, by transmon name.
        feedlines: Each readout feedline.
        fluxes: The flux line of each coupler, by coupler name.
        biases: The DC bias of each coupler, by coupler name.
    """

    drives: Mapping[str, Connector]
    feedlines: tuple[Feedline, ...]
    fluxes: Mapping[str, FluxLine] = field(default_factory=dict)
    biases: Mapping[str, BiasLine] = field(default_factory=dict)

    def _check_values(self) -> None:
        _native.check_wiring(self.to_dict())

    @classmethod
    def from_toml(cls, text: str) -> "Wiring":
        """Reads a wiring from TOML, checking it as it reads."""
        return _read(cls, _native.read_wiring, text, TextFormat.TOML)

    @classmethod
    def from_json(cls, text: str) -> "Wiring":
        """Reads a wiring from JSON, checking it as it reads."""
        return _read(cls, _native.read_wiring, text, TextFormat.JSON)

    @classmethod
    def from_yaml(cls, text: str) -> "Wiring":
        """Reads a wiring from YAML, checking it as it reads."""
        return _read(cls, _native.read_wiring, text, TextFormat.YAML)

    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Wiring":
        """Reads a wiring from a file of JSON, YAML or TOML, by its extension, checking it as it reads."""
        return _read(cls, _native.read_wiring, *_read_file(path))


def _read(cls: type[DocumentT], reader: Any, text: str, text_format: TextFormat) -> DocumentT:
    if not isinstance(text, str):
        raise TypeError(f"the text must be a str, not {type(text).__name__}")
    return cls.from_dict(reader(text, text_format.value))


def _read_file(path: str | os.PathLike[str]) -> tuple[str, TextFormat]:
    extension = os.path.splitext(os.fspath(path))[1].lower()
    if extension not in _EXTENSIONS:
        raise _invalid_input(f"{os.fspath(path)}: {extension!r} is none of .json, .yaml, .yml and .toml")
    with open(path, encoding="utf-8") as file:
        return file.read(), _EXTENSIONS[extension]


def _invalid_input(message: str) -> RfqontrolError:
    error = RfqontrolError(f"invalid input: {message}")
    error.kind = ErrorKind.INVALID_INPUT
    error.line = None
    error.column = None
    return error


class Twin:
    """A chip behind an emulated cluster and SPI racks, which a test connects to as to real ones.

    Its instruments listen until it is stopped.
    """

    __slots__ = ("_twin",)

    def __init__(self, twin: "_native._Twin") -> None:
        self._twin = twin

    @staticmethod
    def start(
        chip: Chip,
        wiring: Wiring,
        *,
        cluster: str = "cluster",
        port: U16 | None = None,
        seed: U64 | None = None,
        modules: Mapping[int, ModuleType] | None = None,
        idn: str | None = None,
    ) -> "Twin":
        """Starts a twin of a chip and the wiring of the instruments to it.

        `cluster` is the name the wiring gives the cluster, and `port` its local port; 0 or None
        picks a free one. `seed` is what the noise starts from, in place of the chip's `noise_seed`.
        `modules` gives a type by slot; each other slot the wiring names gets the module it needs.
        `idn` is the answer to `*IDN?`.

        Raises TypeError for an argument of the wrong type, and RfqontrolError of the kind
        'invalid_input' if the chip and the wiring do not fit or an option is refused, and of the
        kind 'connection' if an instrument cannot listen, as on a port in use.
        """
        _expect(chip, Chip, "chip")
        _expect(wiring, Wiring, "wiring")
        _expect(cluster, str, "cluster")
        if idn is not None:
            _expect(idn, str, "idn")
        kinds: dict[int, str] = {}
        for slot, kind in (modules or {}).items():
            _expect(slot, int, "a slot of modules")
            _expect(kind, ModuleType, f"modules[{slot}]")
            kinds[slot] = kind.value
        for name, value, bound in (("port", port, 2**16 - 1), ("seed", seed, 2**64 - 1)):
            if value is not None:
                _expect(value, int, name)
                if not 0 <= value <= bound:
                    raise TypeError(f"{name} is {value}, and must be from 0 to {bound}")
        return Twin(
            _native._Twin.start(
                chip.to_dict(),
                wiring.to_dict(),
                cluster=cluster,
                port=port,
                seed=seed,
                modules=kinds,
                idn=idn,
            )
        )

    @property
    def cluster_address(self) -> str:
        """The cluster's address, `HOST:PORT`, which `Cluster.connect` takes."""
        return self._twin.cluster_address

    @property
    def rack_addresses(self) -> dict[str, str]:
        """Each SPI rack's port by name, `socket://HOST:PORT`, which `SpiRack.connect` takes."""
        return self._twin.rack_addresses

    def stop(self) -> None:
        """Stops its instruments. Stopping twice does nothing."""
        self._twin.stop()

    def __enter__(self) -> "Twin":
        return self

    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        self.stop()


def _expect(value: Any, kind: type, name: str) -> None:
    if isinstance(value, bool) or not isinstance(value, kind):
        raise TypeError(f"{name} must be a {kind.__name__}, not {type(value).__name__}")
