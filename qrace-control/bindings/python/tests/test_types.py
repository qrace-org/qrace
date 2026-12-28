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

"""What every type has: equality and hashing that agree, pickling, copying, and stubs that match."""

import ast
import copy
import enum
import inspect
import math
import pickle
from pathlib import Path

import pytest

import rfqontrol
from rfqontrol import DeviceConfig, ErrorKind, OutputResult, OutputType, RfqontrolError, SchedulingStrategy, _native
from rfqontrol.qblox import (
    Acquisition,
    AcquisitionData,
    AcquisitionProtocol,
    AcquisitionResult,
    AcquisitionSpec,
    BinMode,
    Bins,
    CompiledInstructions,
    Distribution,
    HardwareConfig,
    Identity,
    Integration,
    Module,
    Scope,
    ScopePath,
    ScpiVersion,
    Sequence,
    SequencerState,
    SequencerStatus,
    SequencerStatuses,
    TimedSchedule,
    Waveform,
)
from rfqontrol.spirack import Ramp, Span
from rfqontrol.twin import Chip, Connector, ModuleType, Wiring

ROOT = Path(__file__).resolve().parents[3]
DATA = ROOT / "crates/interface/rust/examples/data"
TWIN = ROOT / "crates/twin/twin/tests/data"
STUB = Path(rfqontrol.__file__).with_name("_native.pyi")
PATH = ScopePath(data=[0.5, math.nan], is_out_of_range=False, avg_cnt=2)


def get_records() -> list[object]:
    integration = Integration(path0=[1.0, math.nan], path1=[-0.0, 2.0])
    return [
        Waveform(data=[0.5, -1.0], index=3),
        AcquisitionSpec(num_bins=4),
        Sequence(program="stop", waveforms={"a": Waveform(data=[0.25])}),
        Identity(manufacturer="Qblox", model="Cluster MM", serial=None, firmware_version="1", scpi_version=ScpiVersion(major=1, minor=2)),
        Module(slot=2, model="cluster_qcm", is_rf=False),
        SequencerStatus(status=SequencerStatuses.OKAY, state=SequencerState.IDLE, exit_code=0, info_flags=[], warn_flags=["a"], err_flags=[], log=""),
        Acquisition(index=0, acquisition=AcquisitionData(scope=Scope(path0=PATH, path1=PATH), bins=Bins(integration=integration, threshold=[1.0, math.nan], avg_cnt=[1, 0]))),
        AcquisitionResult(protocol=AcquisitionProtocol.TRIGGER_COUNT, bin_mode=BinMode.DISTRIBUTION, repetitions=10, values=Distribution(counts=[1, 2], occurrences=[3, 7])),
        AcquisitionResult(protocol=AcquisitionProtocol.SSB_INTEGRATION_COMPLEX, bin_mode=BinMode.APPEND, repetitions=2, values=[1 + 2j, complex(math.nan, math.nan)]),
        AcquisitionResult(protocol=AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, bin_mode=BinMode.AVERAGE, repetitions=1, values=[0.5]),
        AcquisitionResult(protocol=AcquisitionProtocol.TIMETAG_TRACE, bin_mode=BinMode.APPEND, repetitions=1, values=[[1.0, 2.0], []]),
        Ramp(rate=10.0, max_step=1e-3),
        OutputResult(kind=OutputType.FLOAT, width=None, shape=[2], values=[0.5, math.nan]),
        Chip.from_file(TWIN / "pair_chip.toml"),
        Wiring.from_file(TWIN / "pair_wiring.toml"),
    ]


def get_documents() -> list[object]:
    device = DeviceConfig.from_file(DATA / "device_config.yaml")
    hardware = HardwareConfig.from_file(DATA / "hardware_config.json")
    schedule = rfqontrol.convert_to_schedule((DATA / "program.qasm").read_text())
    timed = rfqontrol.compile_to_device(schedule, device)
    compiled = rfqontrol.compile((DATA / "program.qasm").read_text(), device, hardware, 4)
    return [device, hardware, schedule, timed, *timed.operations, compiled, *compiled.clusters.values()]


@pytest.mark.parametrize("value", get_records() + get_documents(), ids=lambda value: type(value).__name__)
def test_a_value_is_equal_to_its_copies_and_hashes_as_they_do(value):
    for again in (
        copy.copy(value),
        copy.deepcopy(value),
        pickle.loads(pickle.dumps(value)),
        type(value).from_dict(value.to_dict()),
    ):
        assert type(again) is type(value)
        assert again == value
        assert not again != value
        assert hash(again) == hash(value)
    assert value != object()


@pytest.mark.parametrize("value", get_records(), ids=lambda value: type(value).__name__)
def test_a_record_has_a_repr_of_its_fields_and_is_replaced_in_part(value):
    # The fields are those the stub lists, which this checks against the class.
    init = next(item for item in get_stub()[type(value).__name__].body if getattr(item, "name", "") == "__init__")
    fields = [argument.arg for argument in init.args.kwonlyargs]

    assert repr(value) == f"{type(value).__name__}(" + ", ".join(f"{name}={getattr(value, name)!r}" for name in fields) + ")"
    assert list(value.to_dict()) == fields
    assert value.replace() == value
    assert value.replace(**{fields[0]: getattr(value, fields[0])}) == value
    with pytest.raises(AttributeError):
        setattr(value, fields[0], getattr(value, fields[0]))


def test_numbers_that_are_equal_hash_equally():
    assert Ramp(rate=1, max_step=0.5) == Ramp(rate=1.0, max_step=0.5)
    assert hash(Ramp(rate=1, max_step=0.5)) == hash(Ramp(rate=1.0, max_step=0.5))
    integration = Integration(path0=[0.0, math.nan], path1=[])
    same = Integration(path0=[-0.0, math.nan], path1=[])
    assert integration == same and hash(integration) == hash(same)
    assert Waveform(data=[0.5]) != Waveform(data=[0.5], index=0)
    values = [0.5, 1.0]
    thresholded = AcquisitionResult(protocol=AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, bin_mode=BinMode.AVERAGE, repetitions=1, values=values)
    assert thresholded.values == (0.5, 1.0)


def test_a_distribution_goes_through_its_plain_values_and_back():
    result = get_records()[7]
    plain = result.to_dict()

    assert plain["values"] == {"counts": [1, 2], "occurrences": [3, 7]}
    assert AcquisitionResult.from_dict(plain) == result
    assert result.values == Distribution(counts=(1, 2), occurrences=(3, 7))
    with pytest.raises(RfqontrolError, match="2 counts and 1 occurrences") as raised:
        Distribution(counts=[1, 2], occurrences=[3])
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_the_values_of_a_result_are_read_as_rust_reads_them_from_json():
    def get_values(protocol, bin_mode, values):
        return AcquisitionResult(protocol=protocol, bin_mode=bin_mode, repetitions=1, values=values).values

    # A count of triggers is floats, and a pair of numbers of an integration a point [I, Q].
    assert get_values(AcquisitionProtocol.TRIGGER_COUNT, BinMode.APPEND, [1, 2]) == (1.0, 2.0)
    points = get_values(AcquisitionProtocol.SSB_INTEGRATION_COMPLEX, BinMode.AVERAGE, [[0.5, 1.0]])
    assert points == (0.5 + 1j,) and isinstance(points[0], complex)
    assert get_values(AcquisitionProtocol.SSB_INTEGRATION_COMPLEX, BinMode.AVERAGE, [0.5j]) == (0.5j,)
    assert get_values(AcquisitionProtocol.TIMETAG_TRACE, BinMode.APPEND, []) == ()
    with pytest.raises(RfqontrolError, match="do not fit its protocol") as raised:
        get_values(AcquisitionProtocol.SSB_INTEGRATION_COMPLEX, BinMode.AVERAGE, [[0.5, 1.0, 2.0]])
    assert raised.value.kind == ErrorKind.INVALID_INPUT
    with pytest.raises(TypeError, match="AcquisitionResult.values must be"):
        get_values(AcquisitionProtocol.TRACE, BinMode.AVERAGE, ["a"])


def test_a_device_config_is_made_by_keyword_and_reads_back_as_it_was():
    device = DeviceConfig(name="chip")
    plain = device.to_dict()

    assert (device.name, device.scheduling_strategy, device.elements) == ("chip", SchedulingStrategy.ASAP, [])
    assert DeviceConfig.from_dict(plain) == device
    assert DeviceConfig(scheduling_strategy=SchedulingStrategy.ALAP).scheduling_strategy is SchedulingStrategy.ALAP
    # A device read from YAML whose `hardware_config` is empty equals one without it.
    yaml = (DATA / "device_config.yaml").read_text()
    assert "\nhardware_config:\n" in yaml
    read = DeviceConfig.from_yaml(yaml)
    assert read == DeviceConfig.from_yaml(yaml.replace("\nhardware_config:\n", "\n"))
    assert DeviceConfig.from_dict(read.to_dict()) == read
    with pytest.raises(TypeError, match="'name' must be a str"):
        DeviceConfig(name=1)
    with pytest.raises(TypeError, match="must be SchedulingStrategy, not str"):
        DeviceConfig(scheduling_strategy="asap")


def test_a_schedule_is_given_its_repetitions_without_changing_it():
    schedule = rfqontrol.convert_to_schedule("qubit q; x q;", repetitions=5)
    device = DeviceConfig.from_file(DATA / "device_config.yaml")
    timed = rfqontrol.compile_to_device(schedule.with_repetitions(7), device)

    assert schedule.repetitions == 5
    assert schedule.with_repetitions(7).repetitions == 7
    assert timed.repetitions == 7
    assert timed.with_repetitions(3).repetitions == 3
    for value in (schedule, timed):
        with pytest.raises(RfqontrolError, match="'repetitions' is 0") as raised:
            value.with_repetitions(0)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        with pytest.raises(TypeError, match="'repetitions' must be an int"):
            value.with_repetitions(2.0)


def test_a_timed_schedule_has_its_operations_and_its_duration():
    device = DeviceConfig.from_file(DATA / "device_config.yaml")
    timed = rfqontrol.compile_to_device(rfqontrol.convert_to_schedule((DATA / "program.qasm").read_text()), device)
    operations = timed.operations

    assert len(operations) == len(timed.to_dict()["operations"])
    assert [operation.to_dict() for operation in operations] == timed.to_dict()["operations"]
    assert [operation.time for operation in operations] == [item["time"] for item in timed.to_dict()["operations"]]
    assert timed.duration == max(operation.time + operation.duration for operation in operations)
    assert timed.duration > 0
    assert TimedSchedule.from_dict({"operations": []}).duration == 0.0


def test_compiled_instructions_give_the_same_clusters_each_time():
    device = DeviceConfig.from_file(DATA / "device_config.yaml")
    hardware = HardwareConfig.from_file(DATA / "hardware_config.json")
    compiled = rfqontrol.compile((DATA / "program.qasm").read_text(), device, hardware, 4)

    assert compiled.clusters["cluster0"] is compiled.clusters["cluster0"]
    assert compiled.clusters["cluster0"].repetitions == 4
    assert set(compiled.to_dict()) == set(compiled.clusters) | ({"generic"} if compiled.generic else set())
    assert CompiledInstructions.from_json(compiled.to_json()) == compiled


@pytest.mark.parametrize(
    "kind",
    [member for member in vars(_native).values() if isinstance(member, type) and issubclass(member, enum.Enum)],
    ids=lambda kind: kind.__name__,
)
def test_an_enum_is_a_python_enum_that_pickles_to_itself(kind):
    members = list(kind)

    assert members
    for member in members:
        assert pickle.loads(pickle.dumps(member)) is member
        assert copy.deepcopy(member) is member
        assert kind[member.name] is member
        assert kind(member.value) is member
    module = kind.__module__
    assert getattr(__import__(module, fromlist=[kind.__name__]), kind.__name__) is kind


def test_an_error_pickles_with_its_kind_and_place():
    with pytest.raises(RfqontrolError) as raised:
        rfqontrol.convert_to_schedule("qubit q;\nfoo q;")

    again = pickle.loads(pickle.dumps(raised.value))

    assert type(again) is RfqontrolError
    assert (again.kind, again.line, again.column) == (raised.value.kind, raised.value.line, raised.value.column)
    assert again.line == 2
    assert str(again) == str(raised.value)


def test_an_enum_value_is_taken_where_it_is_read_and_a_member_where_it_is_made():
    assert Connector.from_dict({"component": "c", "slot": 1, "index": 0}) == Connector(component="c", slot=1, index=0)
    assert AcquisitionResult.from_dict({"protocol": "Trace", "bin_mode": "average", "repetitions": 1, "values": []}).protocol is AcquisitionProtocol.TRACE
    with pytest.raises(RfqontrolError, match="AcquisitionResult.protocol is 'trace'") as raised:
        AcquisitionResult.from_dict({"protocol": "trace", "bin_mode": "average", "repetitions": 1, "values": []})
    assert raised.value.kind == ErrorKind.INVALID_INPUT
    with pytest.raises(TypeError, match="must be BinMode, not Span"):
        AcquisitionResult(protocol=AcquisitionProtocol.TRACE, bin_mode=Span.RANGE_MAX_BI, repetitions=1, values=[])


def get_stub() -> dict[str, ast.ClassDef]:
    tree = ast.parse(STUB.read_text())
    return {node.name: node for node in tree.body if isinstance(node, ast.ClassDef)}


def test_the_stub_lists_each_enum_with_the_members_it_has():
    for name, node in get_stub().items():
        if not any(isinstance(base, ast.Attribute) and base.attr == "Enum" for base in node.bases):
            continue
        members = [
            (item.targets[0].id, ast.literal_eval(item.value))
            for item in node.body
            if isinstance(item, ast.Assign)
        ]
        assert members == [(member.name, member.value) for member in getattr(_native, name)], name


def test_the_stub_lists_each_class_with_the_attributes_and_methods_it_has():
    stub = get_stub()

    for name, node in stub.items():
        runtime = getattr(_native, name)
        if issubclass(runtime, (enum.Enum, BaseException)):
            continue
        listed = {item.name for item in node.body if isinstance(item, ast.FunctionDef)}
        public = {key for key in dir(runtime) if not key.startswith("_")}
        assert public == listed - {"__init__"} - {key for key in listed if key.startswith("__")}, name
    classes = {
        key for key, value in vars(_native).items()
        if isinstance(value, type) and not issubclass(value, enum.Enum) and not key.startswith("_")
    }
    assert classes == {key for key in stub if not issubclass(getattr(_native, key), enum.Enum)}


def test_each_module_type_of_the_twin_is_one_it_takes():
    chip = Chip.from_file(TWIN / "pair_chip.toml")
    wiring = Wiring.from_file(TWIN / "pair_wiring.toml")

    for kind in ModuleType:
        with rfqontrol.twin.Twin.start(chip, wiring, modules={12: kind}) as twin:
            assert twin.cluster_address
