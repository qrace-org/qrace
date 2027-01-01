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
#
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

"""The functions of the C ABI, and its enums, structs and handles."""

from __future__ import annotations

import array
import ctypes
from collections.abc import Sequence
from typing import NamedTuple

from ..errors import make_library_error
from . import native, runtime, structs
from .enums import Entanglement as Entanglement
from .enums import JobStatus as JobStatus
from .enums import MeasLevel as MeasLevel
from .enums import MeasReturnType as MeasReturnType
from .enums import RequestStatus as RequestStatus
from .enums import Status as Status
from .enums import Theme as Theme
from .handles import Backend as Backend
from .handles import Backends as Backends
from .handles import Bookings as Bookings
from .handles import Circuits as Circuits
from .handles import Counts as Counts
from .handles import DrawOptions as DrawOptions
from .handles import FittedCircuit as FittedCircuit
from .handles import Gradient as Gradient
from .handles import HistogramOptions as HistogramOptions
from .handles import HistogramRuns as HistogramRuns
from .handles import Instructions as Instructions
from .handles import Job as Job
from .handles import JobData as JobData
from .handles import JobResult as JobResult
from .handles import LatexOptions as LatexOptions
from .handles import MeasuredBits as MeasuredBits
from .handles import MeasuredState as MeasuredState
from .handles import NoiseModel as NoiseModel
from .handles import Projects as Projects
from .handles import Provider as Provider
from .handles import QuantumCircuit as QuantumCircuit
from .handles import Requests as Requests
from .handles import RunOptions as RunOptions
from .handles import SimulationOptions as SimulationOptions
from .handles import SimulationResult as SimulationResult
from .handles import SparsePauliOp as SparsePauliOp
from .handles import Statevector as Statevector
from .handles import SvgOptions as SvgOptions
from .handles import Target as Target
from .handles import TranspileOptions as TranspileOptions
from .structs import BackendInfo as BackendInfo
from .structs import Booking as Booking
from .structs import BookingRules as BookingRules
from .structs import Complex as Complex
from .structs import Count as Count
from .structs import Coupling as Coupling
from .structs import JobDataInfo as JobDataInfo
from .structs import Measurement as Measurement
from .structs import PauliTerm as PauliTerm
from .structs import Project as Project
from .structs import Register as Register
from .structs import Request as Request

# The version of the library this was generated from.
VERSION = "2027.1.3"


def check(status: int) -> None:
    """Raises the error of a call, if it failed."""
    if status != 0:
        raise make_library_error(
            Status(status),
            runtime.read_text(native.qrace_last_error_message()) or "",
            native.qrace_last_error_line(),
            native.qrace_last_error_column(),
            None,
        )


def take_text(address: int | None) -> str:
    """Reads a text the library gave away, and frees it."""
    if address is None:
        raise RuntimeError("the library gave no text")
    try:
        return ctypes.string_at(address).decode()
    finally:
        native.qrace_free_string(address)


def adder(num_state_qubits: int) -> QuantumCircuit:
    """Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
    inverse subtracts.

    The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
    `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
    qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
    `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    num_state_qubits_native = runtime.check_integer(num_state_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_state_qubits")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_adder(num_state_qubits_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def backend_cancel_booking(backend: Backend | None, booking_id: str | None) -> None:
    """Cancels a booking of the backend that has not started."""
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        booking_id_native = runtime.encode_text(booking_id, "booking_id")
        check(native.qrace_backend_cancel_booking(backend_native, booking_id_native))


def backend_change_booking(backend: Backend | None, booking_id: str | None, starts_at: float, ends_at: float) -> None:
    """Moves a booking of the backend that has not started to other times, in seconds since 1970, in
    UTC. One that cannot be moved there stays as it is.
    """
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        booking_id_native = runtime.encode_text(booking_id, "booking_id")
        starts_at_native = runtime.check_number(starts_at, "starts_at")
        ends_at_native = runtime.check_number(ends_at, "ends_at")
        check(native.qrace_backend_change_booking(backend_native, booking_id_native, starts_at_native, ends_at_native))


def backend_create_booking(backend: Backend | None, starts_at: float, ends_at: float) -> str:
    """Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
    only the jobs of the token's user. The token must be for no project.

    On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
    failure it is null.
    """
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        starts_at_native = runtime.check_number(starts_at, "starts_at")
        ends_at_native = runtime.check_number(ends_at, "ends_at")
        booking_id_native = ctypes.c_void_p()
        check(native.qrace_backend_create_booking(backend_native, starts_at_native, ends_at_native, ctypes.byref(booking_id_native)))
        return take_text(booking_id_native.value)


def backend_get_booking_rules(backend: Backend | None) -> BookingRules:
    """Asks the cloud what the backend allows in a booking, and writes it to `*rules`."""
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        rules_native = native.QraceBookingRules()
        check(native.qrace_backend_get_booking_rules(backend_native, ctypes.byref(rules_native)))
        return structs.read_booking_rules(rules_native)


def backend_get_bookings(backend: Backend | None) -> Bookings:
    """Asks the cloud for the bookings of the backend that have not ended, by when they start.

    On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
    """
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        bookings_native = ctypes.c_void_p()
        check(native.qrace_backend_get_bookings(backend_native, ctypes.byref(bookings_native)))
        return Bookings(bookings_native.value)


def backend_get_info(backend: Backend | None) -> BackendInfo:
    """Writes to `*info` what the server said of the backend when it was asked for it."""
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        info_native = native.QraceBackendInfo()
        check(native.qrace_backend_get_info(backend_native, ctypes.byref(info_native)))
        return structs.read_backend_info(info_native)


def backend_get_my_bookings(backend: Backend | None) -> Bookings:
    """Asks the cloud for those bookings of the backend that are the token's user's own and have not
    ended, by when they start.

    On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
    """
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        bookings_native = ctypes.c_void_p()
        check(native.qrace_backend_get_my_bookings(backend_native, ctypes.byref(bookings_native)))
        return Bookings(bookings_native.value)


def backend_get_target(backend: Backend | None) -> Target:
    """Asks the server for the gates of the backend and the qubits it couples, as its latest
    calibration has them: what to transpile a circuit to before it is run.

    On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
    """
    with runtime.use_handles((backend, Backend)) as (backend_native,):
        target_native = ctypes.c_void_p()
        check(native.qrace_backend_get_target(backend_native, ctypes.byref(target_native)))
        return Target(target_native.value)


def backend_run(backend: Backend | None, circuits: Circuits | None, options: RunOptions | None) -> Job:
    """Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
    default ones.

    Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
    not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.

    On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
    """
    with runtime.use_handles((backend, Backend), (circuits, Circuits), (options, RunOptions)) as (backend_native, circuits_native, options_native,):
        job_native = ctypes.c_void_p()
        check(native.qrace_backend_run(backend_native, circuits_native, options_native, ctypes.byref(job_native)))
        return Job(job_native.value)


def backends_get_backend(backends: Backends | None, index: int) -> Backend:
    """Gives the backend at `index`, from 0, as a handle of its own.

    On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
    """
    with runtime.use_handles((backends, Backends)) as (backends_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        backend_native = ctypes.c_void_p()
        check(native.qrace_backends_get_backend(backends_native, index_native, ctypes.byref(backend_native)))
        return Backend(backend_native.value)


def backends_get_count(backends: Backends | None) -> int:
    """Writes to `*count` how many backends there are."""
    with runtime.use_handles((backends, Backends)) as (backends_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_backends_get_count(backends_native, ctypes.byref(count_native)))
        return count_native.value


def bookings_get_booking(bookings: Bookings | None, index: int) -> Booking:
    """Writes to `*booking` the booking at `index`, from 0."""
    with runtime.use_handles((bookings, Bookings)) as (bookings_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        booking_native = native.QraceBooking()
        check(native.qrace_bookings_get_booking(bookings_native, index_native, ctypes.byref(booking_native)))
        return structs.read_booking(booking_native)


def bookings_get_count(bookings: Bookings | None) -> int:
    """Writes to `*count` how many bookings there are."""
    with runtime.use_handles((bookings, Bookings)) as (bookings_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_bookings_get_count(bookings_native, ctypes.byref(count_native)))
        return count_native.value


def circuits_add(circuits: Circuits | None, circuit: QuantumCircuit | None) -> None:
    """Adds a copy of a circuit to the end of the list."""
    with runtime.use_handles((circuits, Circuits), (circuit, QuantumCircuit)) as (circuits_native, circuit_native,):
        check(native.qrace_circuits_add(circuits_native, circuit_native))


def circuits_new() -> Circuits:
    """Makes a list of circuits, empty, to be sent as one job.

    On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
    """
    circuits_native = ctypes.c_void_p()
    check(native.qrace_circuits_new(ctypes.byref(circuits_native)))
    return Circuits(circuits_native.value)


def convert_qasm2(qasm: str | None) -> str:
    """Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
    becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
    lacks and the program uses.

    On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
    program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
    gate `QRACE_UNSUPPORTED`.
    """
    qasm_native = runtime.encode_text(qasm, "qasm")
    converted_native = ctypes.c_void_p()
    check(native.qrace_convert_qasm2(qasm_native, ctypes.byref(converted_native)))
    return take_text(converted_native.value)


def counts_from_list(keys: Sequence[str | None], values: Sequence[int]) -> Counts:
    """Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
    `keys[i]`. They are drawn and asked of an observable as those of a simulation are.

    On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
    and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
    """
    keys_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "keys") for value in runtime.check_array(keys, "keys")])
    key_count_native = runtime.get_length("key_count", keys)
    values_native = runtime.copy_array(ctypes.c_uint64, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "values") for value in runtime.check_array(values, "values")])
    value_count_native = runtime.get_length("value_count", values)
    counts_native = ctypes.c_void_p()
    check(native.qrace_counts_from_list(keys_native, key_count_native, values_native, value_count_native, ctypes.byref(counts_native)))
    return Counts(counts_native.value)


def counts_get(counts: Counts | None, index: int) -> Count:
    """Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
    as text: `00` before `01`.
    """
    with runtime.use_handles((counts, Counts)) as (counts_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        entry_native = native.QraceCount()
        check(native.qrace_counts_get(counts_native, index_native, ctypes.byref(entry_native)))
        return structs.read_count(entry_native)


def counts_get_count(counts: Counts | None) -> int:
    """Writes to `*count` how many keys the counts have: how many values of the bits were
    measured, or how many operations of different names a circuit has.
    """
    with runtime.use_handles((counts, Counts)) as (counts_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_counts_get_count(counts_native, ctypes.byref(count_native)))
        return count_native.value


def draw(circuit: QuantumCircuit | None, options: DrawOptions | None) -> str:
    """Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
    a register of bits. Each line ends with a line break.

    `options` is null, or how to draw it. On success `*drawing` is text to free with
    `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
    with both its sides.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (options, DrawOptions)) as (circuit_native, options_native,):
        drawing_native = ctypes.c_void_p()
        check(native.qrace_draw(circuit_native, options_native, ctypes.byref(drawing_native)))
        return take_text(drawing_native.value)


def draw_histogram_of_runs_svg(runs: HistogramRuns | None, options: HistogramOptions | None) -> str:
    """Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
    run side by side, in the colour that the name of the run has above the chart.

    `options` is null, or how to draw it. On success `*svg` is text to free with
    `qrace_free_string`; on failure it is null.
    """
    with runtime.use_handles((runs, HistogramRuns), (options, HistogramOptions)) as (runs_native, options_native,):
        svg_native = ctypes.c_void_p()
        check(native.qrace_draw_histogram_of_runs_svg(runs_native, options_native, ctypes.byref(svg_native)))
        return take_text(svg_native.value)


def draw_histogram_svg(counts: Counts | None, options: HistogramOptions | None) -> str:
    """Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
    high as its count. It is one `<svg>` element that needs no other file.

    `options` is null, or how to draw it. On success `*svg` is text to free with
    `qrace_free_string`; on failure it is null.
    """
    with runtime.use_handles((counts, Counts), (options, HistogramOptions)) as (counts_native, options_native,):
        svg_native = ctypes.c_void_p()
        check(native.qrace_draw_histogram_svg(counts_native, options_native, ctypes.byref(svg_native)))
        return take_text(svg_native.value)


def draw_latex(circuit: QuantumCircuit | None, options: LatexOptions | None) -> str:
    """Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
    has in it. It uses the package quantikz, of version 1 or later.

    `options` is null, or how to draw it. On success `*latex` is text to free with
    `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
    sides.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (options, LatexOptions)) as (circuit_native, options_native,):
        latex_native = ctypes.c_void_p()
        check(native.qrace_draw_latex(circuit_native, options_native, ctypes.byref(latex_native)))
        return take_text(latex_native.value)


def draw_options_new() -> DrawOptions:
    """Makes the options a drawing has unless told otherwise: lines of at most 80 characters.

    On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
    null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_draw_options_new(ctypes.byref(options_native)))
    return DrawOptions(options_native.value)


def draw_options_set_fold(options: DrawOptions | None, fold: int) -> None:
    """Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
    `«`. A `fold` of -1 is for lines as long as the circuit.
    """
    with runtime.use_handles((options, DrawOptions)) as (options_native,):
        fold_native = runtime.check_integer(fold, -0x8000_0000, 0x7FFF_FFFF, "fold")
        check(native.qrace_draw_options_set_fold(options_native, fold_native))


def draw_svg(circuit: QuantumCircuit | None, options: SvgOptions | None) -> str:
    """Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
    other file, with in each column what `qrace_draw` has in it.

    `options` is null, or how to draw it. On success `*svg` is text to free with
    `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
    with both its sides.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (options, SvgOptions)) as (circuit_native, options_native,):
        svg_native = ctypes.c_void_p()
        check(native.qrace_draw_svg(circuit_native, options_native, ctypes.byref(svg_native)))
        return take_text(svg_native.value)


def efficient_su2(num_qubits: int, entanglement: Entanglement, reps: int) -> QuantumCircuit:
    """Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
    of `ry`: `2 * (reps + 1)` parameters for each qubit.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    num_qubits_native = runtime.check_integer(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_qubits")
    entanglement_native = runtime.get_number(entanglement, Entanglement, "entanglement")
    reps_native = runtime.check_integer(reps, 0, 0xFFFF_FFFF_FFFF_FFFF, "reps")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_efficient_su2(num_qubits_native, entanglement_native, reps_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def estimate_expectation_value(circuit: QuantumCircuit | None, observable: SparsePauliOp | None, options: SimulationOptions | None) -> float:
    """Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
    noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
    they are many.

    `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
    what it leaves is then the state after that. The observable is on every qubit of the circuit.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (observable, SparsePauliOp), (options, SimulationOptions)) as (circuit_native, observable_native, options_native,):
        value_native = ctypes.c_double()
        check(native.qrace_estimate_expectation_value(circuit_native, observable_native, options_native, ctypes.byref(value_native)))
        return value_native.value


def fitted_circuit_get_circuit(fitted: FittedCircuit | None) -> QuantumCircuit:
    """Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
    is null. It may outlive the fitted circuit.
    """
    with runtime.use_handles((fitted, FittedCircuit)) as (fitted_native,):
        circuit_native = ctypes.c_void_p()
        check(native.qrace_fitted_circuit_get_circuit(fitted_native, ctypes.byref(circuit_native)))
        return QuantumCircuit(circuit_native.value)


def fitted_circuit_get_final_layout(fitted: FittedCircuit | None) -> list[int]:
    """Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
    and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
    is freed. On a failure neither is written.
    """
    with runtime.use_handles((fitted, FittedCircuit)) as (fitted_native,):
        qubits_native = ctypes.POINTER(ctypes.c_size_t)()
        qubit_count_native = ctypes.c_size_t()
        check(native.qrace_fitted_circuit_get_final_layout(fitted_native, ctypes.byref(qubits_native), ctypes.byref(qubit_count_native)))
        return runtime.read_array(qubits_native, qubit_count_native.value)


def fitted_circuit_get_initial_layout(fitted: FittedCircuit | None) -> list[int]:
    """Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
    `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
    freed. On a failure neither is written.
    """
    with runtime.use_handles((fitted, FittedCircuit)) as (fitted_native,):
        qubits_native = ctypes.POINTER(ctypes.c_size_t)()
        qubit_count_native = ctypes.c_size_t()
        check(native.qrace_fitted_circuit_get_initial_layout(fitted_native, ctypes.byref(qubits_native), ctypes.byref(qubit_count_native)))
        return runtime.read_array(qubits_native, qubit_count_native.value)


def format_qasm(qasm: str | None) -> str:
    """Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
    indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
    OpenQASM 3.

    On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
    """
    qasm_native = runtime.encode_text(qasm, "qasm")
    formatted_native = ctypes.c_void_p()
    check(native.qrace_format_qasm(qasm_native, ctypes.byref(formatted_native)))
    return take_text(formatted_native.value)


def get_counts_of_shots(circuit: QuantumCircuit | None, measured: MeasuredBits | None) -> Counts:
    """Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
    counts them under. The circuit is the one that ran: that of a fitted circuit.

    On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
    that is measured into and has no values, or not as many as the others, is
    `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
    measures is `QRACE_UNSUPPORTED`.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (measured, MeasuredBits)) as (circuit_native, measured_native,):
        counts_native = ctypes.c_void_p()
        check(native.qrace_get_counts_of_shots(circuit_native, measured_native, ctypes.byref(counts_native)))
        return Counts(counts_native.value)


def get_expectation_value(circuit: QuantumCircuit | None, observable: SparsePauliOp | None) -> float:
    """Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
    mean over many shots, exactly.

    The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
    and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (observable, SparsePauliOp)) as (circuit_native, observable_native,):
        value_native = ctypes.c_double()
        check(native.qrace_get_expectation_value(circuit_native, observable_native, ctypes.byref(value_native)))
        return value_native.value


def get_expectation_value_of_counts(counts: Counts | None, observable: SparsePauliOp | None) -> float:
    """Writes to `*value` the mean of an observable over the shots that were counted.

    The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
    its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
    the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
    """
    with runtime.use_handles((counts, Counts), (observable, SparsePauliOp)) as (counts_native, observable_native,):
        value_native = ctypes.c_double()
        check(native.qrace_get_expectation_value_of_counts(counts_native, observable_native, ctypes.byref(value_native)))
        return value_native.value


def get_gradient(circuit: QuantumCircuit | None, names: Sequence[str | None], values: Sequence[float], observable: SparsePauliOp | None) -> Gradient:
    """Works out how fast the value of an observable that a circuit is expected to measure grows with
    each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
    parameter is given one.

    The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
    parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
    the number of its parameters. On success `*gradient` is a handle to free with
    `qrace_gradient_free`; on failure it is null.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (observable, SparsePauliOp)) as (circuit_native, observable_native,):
        names_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "names") for value in runtime.check_array(names, "names")])
        name_count_native = runtime.get_length("name_count", names)
        values_native = runtime.copy_array(ctypes.c_double, [runtime.check_number(value, "values") for value in runtime.check_array(values, "values")])
        value_count_native = runtime.get_length("value_count", values)
        gradient_native = ctypes.c_void_p()
        check(native.qrace_get_gradient(circuit_native, names_native, name_count_native, values_native, value_count_native, observable_native, ctypes.byref(gradient_native)))
        return Gradient(gradient_native.value)


def get_statevector(circuit: QuantumCircuit | None) -> Statevector:
    """Gives the state a circuit leaves that neither measures nor resets a qubit it has used.

    On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
    null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
    state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        statevector_native = ctypes.c_void_p()
        check(native.qrace_get_statevector(circuit_native, ctypes.byref(statevector_native)))
        return Statevector(statevector_native.value)


def get_version() -> str:
    """The version of the library that is loaded, as `2027.1.3`. It may be another than the one a
    program was compiled with.

    On success `*version` is text to free with `qrace_free_string`; on failure it is null.
    """
    version_native = ctypes.c_void_p()
    check(native.qrace_get_version(ctypes.byref(version_native)))
    return take_text(version_native.value)


def gradient_get_values(gradient: Gradient | None) -> array.array[float]:
    """Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
    `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
    freed. On a failure neither is written.
    """
    with runtime.use_handles((gradient, Gradient)) as (gradient_native,):
        values_native = ctypes.POINTER(ctypes.c_double)()
        value_count_native = ctypes.c_size_t()
        check(native.qrace_gradient_get_values(gradient_native, ctypes.byref(values_native), ctypes.byref(value_count_native)))
        return runtime.read_numbers(values_native, value_count_native.value)


def grover_operator(oracle: QuantumCircuit | None, state_preparation: QuantumCircuit | None) -> QuantumCircuit:
    """Makes one step of a search: `oracle`, and then what turns the state about the one the search
    starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
    it is null.

    The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
    says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    with runtime.use_handles((oracle, QuantumCircuit), (state_preparation, QuantumCircuit)) as (oracle_native, state_preparation_native,):
        circuit_native = ctypes.c_void_p()
        check(native.qrace_grover_operator(oracle_native, state_preparation_native, ctypes.byref(circuit_native)))
        return QuantumCircuit(circuit_native.value)


def grover_oracle(marked_states: Sequence[str | None]) -> QuantumCircuit:
    """Makes the circuit that turns the sign of the amplitude of each marked value, and of no
    other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
    0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    marked_states_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "marked_states") for value in runtime.check_array(marked_states, "marked_states")])
    marked_state_count_native = runtime.get_length("marked_state_count", marked_states)
    circuit_native = ctypes.c_void_p()
    check(native.qrace_grover_oracle(marked_states_native, marked_state_count_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def histogram_options_new() -> HistogramOptions:
    """Makes the options a histogram has unless told otherwise: its own size, for a light page.

    On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
    is null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_histogram_options_new(ctypes.byref(options_native)))
    return HistogramOptions(options_native.value)


def histogram_options_set_scale(options: HistogramOptions | None, scale: float) -> None:
    """Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
    is not above 0, or is above 1000, is refused.
    """
    with runtime.use_handles((options, HistogramOptions)) as (options_native,):
        scale_native = runtime.check_number(scale, "scale")
        check(native.qrace_histogram_options_set_scale(options_native, scale_native))


def histogram_options_set_should_show_probabilities(options: HistogramOptions | None, should_show_probabilities: bool) -> None:
    """Sets whether a bar is as high as the part of the shots that had its key, and not as their
    count.
    """
    with runtime.use_handles((options, HistogramOptions)) as (options_native,):
        should_show_probabilities_native = runtime.check_flag(should_show_probabilities, "should_show_probabilities")
        check(native.qrace_histogram_options_set_should_show_probabilities(options_native, should_show_probabilities_native))


def histogram_options_set_theme(options: HistogramOptions | None, theme: Theme) -> None:
    """Sets whether the chart is for a light page or a dark one."""
    with runtime.use_handles((options, HistogramOptions)) as (options_native,):
        theme_native = runtime.get_number(theme, Theme, "theme")
        check(native.qrace_histogram_options_set_theme(options_native, theme_native))


def histogram_runs_add(runs: HistogramRuns | None, name: str | None, counts: Counts | None) -> None:
    """Adds a copy of what a run counted to the end of the list, with the name it has in the chart."""
    with runtime.use_handles((runs, HistogramRuns), (counts, Counts)) as (runs_native, counts_native,):
        name_native = runtime.encode_text(name, "name")
        check(native.qrace_histogram_runs_add(runs_native, name_native, counts_native))


def histogram_runs_new() -> HistogramRuns:
    """Makes a list of runs, empty, to be drawn in one chart.

    On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
    """
    runs_native = ctypes.c_void_p()
    check(native.qrace_histogram_runs_new(ctypes.byref(runs_native)))
    return HistogramRuns(runs_native.value)


def instructions_get_clbits(instructions: Instructions | None, index: int) -> list[int]:
    """Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
    many there are. Those an `if_else` reads come before them, and one may come twice.

    The array is the instructions', valid until they are freed.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        clbits_native = ctypes.POINTER(ctypes.c_size_t)()
        clbit_count_native = ctypes.c_size_t()
        check(native.qrace_instructions_get_clbits(instructions_native, index_native, ctypes.byref(clbits_native), ctypes.byref(clbit_count_native)))
        return runtime.read_array(clbits_native, clbit_count_native.value)


def instructions_get_condition_clbits(instructions: Instructions | None, index: int) -> list[int]:
    """Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
    how many there are: none for any other instruction.

    The array is the instructions', valid until they are freed.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        clbits_native = ctypes.POINTER(ctypes.c_size_t)()
        clbit_count_native = ctypes.c_size_t()
        check(native.qrace_instructions_get_condition_clbits(instructions_native, index_native, ctypes.byref(clbits_native), ctypes.byref(clbit_count_native)))
        return runtime.read_array(clbits_native, clbit_count_native.value)


def instructions_get_condition_values(instructions: Instructions | None, index: int) -> list[int]:
    """Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
    `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
    number. For any other number the `else` is done.

    The array is the instructions', valid until they are freed.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        values_native = ctypes.POINTER(ctypes.c_uint64)()
        value_count_native = ctypes.c_size_t()
        check(native.qrace_instructions_get_condition_values(instructions_native, index_native, ctypes.byref(values_native), ctypes.byref(value_count_native)))
        return runtime.read_array(values_native, value_count_native.value)


def instructions_get_count(instructions: Instructions | None) -> int:
    """Writes to `*count` how many instructions there are."""
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_instructions_get_count(instructions_native, ctypes.byref(count_native)))
        return count_native.value


def instructions_get_else_block(instructions: Instructions | None, index: int) -> Instructions:
    """Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
    without an `else`, or for one that is no `if_else`.

    On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
    is null.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        block_native = ctypes.c_void_p()
        check(native.qrace_instructions_get_else_block(instructions_native, index_native, ctypes.byref(block_native)))
        return Instructions(block_native.value)


def instructions_get_if_block(instructions: Instructions | None, index: int) -> Instructions:
    """Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
    no `if_else`.

    On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
    is null.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        block_native = ctypes.c_void_p()
        check(native.qrace_instructions_get_if_block(instructions_native, index_native, ctypes.byref(block_native)))
        return Instructions(block_native.value)


def instructions_get_name(instructions: Instructions | None, index: int) -> str | None:
    """Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
    `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.

    It is zero-terminated text the instructions own, valid until they are freed.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        name_native = ctypes.c_char_p()
        check(native.qrace_instructions_get_name(instructions_native, index_native, ctypes.byref(name_native)))
        return runtime.read_text(name_native.value)


def instructions_get_params(instructions: Instructions | None, index: int) -> array.array[float]:
    """Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
    there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
    `set_bit` gives a bit.

    The array is the instructions', valid until they are freed.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        params_native = ctypes.POINTER(ctypes.c_double)()
        param_count_native = ctypes.c_size_t()
        check(native.qrace_instructions_get_params(instructions_native, index_native, ctypes.byref(params_native), ctypes.byref(param_count_native)))
        return runtime.read_numbers(params_native, param_count_native.value)


def instructions_get_qubits(instructions: Instructions | None, index: int) -> list[int]:
    """Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
    many there are. The controls of a gate come first, and one of an `if_else` may come twice.

    The array is the instructions', valid until they are freed.
    """
    with runtime.use_handles((instructions, Instructions)) as (instructions_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        qubits_native = ctypes.POINTER(ctypes.c_size_t)()
        qubit_count_native = ctypes.c_size_t()
        check(native.qrace_instructions_get_qubits(instructions_native, index_native, ctypes.byref(qubits_native), ctypes.byref(qubit_count_native)))
        return runtime.read_array(qubits_native, qubit_count_native.value)


def job_cancel(job: Job | None) -> None:
    """Asks the backend to cancel the job."""
    with runtime.use_handles((job, Job)) as (job_native,):
        check(native.qrace_job_cancel(job_native))


def job_data_get_info(data: JobData | None) -> JobDataInfo:
    """Writes to `*info` how the job was measured."""
    with runtime.use_handles((data, JobData)) as (data_native,):
        info_native = native.QraceJobDataInfo()
        check(native.qrace_job_data_get_info(data_native, ctypes.byref(info_native)))
        return structs.read_job_data_info(info_native)


def job_data_get_measurement(data: JobData | None, index: int) -> Measurement:
    """Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
    circuit come first, in the order they were made.
    """
    with runtime.use_handles((data, JobData)) as (data_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        measurement_native = native.QraceMeasurement()
        check(native.qrace_job_data_get_measurement(data_native, index_native, ctypes.byref(measurement_native)))
        return structs.read_measurement(measurement_native)


def job_data_get_points(data: JobData | None, index: int) -> list[Complex]:
    """Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
    at `QRACE_MEAS_RAW`, the signal at each nanosecond.

    `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
    the data are freed.
    """
    with runtime.use_handles((data, JobData)) as (data_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        points_native = ctypes.POINTER(native.QraceComplex)()
        point_count_native = ctypes.c_size_t()
        check(native.qrace_job_data_get_points(data_native, index_native, ctypes.byref(points_native), ctypes.byref(point_count_native)))
        return runtime.read_array(points_native, point_count_native.value, structs.read_complex)


def job_data_read(path: str | None) -> JobData:
    """Reads a file that `qrace_job_save_data` wrote.

    On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
    """
    path_native = runtime.encode_text(path, "path")
    data_native = ctypes.c_void_p()
    check(native.qrace_job_data_read(path_native, ctypes.byref(data_native)))
    return JobData(data_native.value)


def job_get_data(job: Job | None) -> JobData:
    """Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
    the points that the bits were worked out from.

    On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
    """
    with runtime.use_handles((job, Job)) as (job_native,):
        data_native = ctypes.c_void_p()
        check(native.qrace_job_get_data(job_native, ctypes.byref(data_native)))
        return JobData(data_native.value)


def job_get_id(job: Job | None) -> str | None:
    """Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.

    It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
    """
    with runtime.use_handles((job, Job)) as (job_native,):
        job_id_native = ctypes.c_char_p()
        check(native.qrace_job_get_id(job_native, ctypes.byref(job_id_native)))
        return runtime.read_text(job_id_native.value)


def job_get_result(job: Job | None) -> JobResult:
    """Waits until the job has ended, and gives what its circuits measured. A job that failed or was
    cancelled is refused with the reason.

    On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
    """
    with runtime.use_handles((job, Job)) as (job_native,):
        result_native = ctypes.c_void_p()
        check(native.qrace_job_get_result(job_native, ctypes.byref(result_native)))
        return JobResult(result_native.value)


def job_get_status(job: Job | None) -> JobStatus:
    """Asks the server how far the job is, and writes it to `*job_status`."""
    with runtime.use_handles((job, Job)) as (job_native,):
        job_status_native = ctypes.c_int32()
        check(native.qrace_job_get_status(job_native, ctypes.byref(job_status_native)))
        return JobStatus(job_status_native.value)


def job_result_get_circuit_count(result: JobResult | None) -> int:
    """Writes to `*count` how many circuits the job had."""
    with runtime.use_handles((result, JobResult)) as (result_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_job_result_get_circuit_count(result_native, ctypes.byref(count_native)))
        return count_native.value


def job_result_get_counts(result: JobResult | None, index: int) -> Counts:
    """Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
    counts at `QRACE_MEAS_CLASSIFIED` only.

    On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
    """
    with runtime.use_handles((result, JobResult)) as (result_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        counts_native = ctypes.c_void_p()
        check(native.qrace_job_result_get_counts(result_native, index_native, ctypes.byref(counts_native)))
        return Counts(counts_native.value)


def job_result_get_meas_level(result: JobResult | None) -> MeasLevel:
    """Writes to `*meas_level` how far the backend worked out what it measured."""
    with runtime.use_handles((result, JobResult)) as (result_native,):
        meas_level_native = ctypes.c_int32()
        check(native.qrace_job_result_get_meas_level(result_native, ctypes.byref(meas_level_native)))
        return MeasLevel(meas_level_native.value)


def job_result_get_measured_bit_count(result: JobResult | None, index: int) -> int:
    """Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
    measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
    """
    with runtime.use_handles((result, JobResult)) as (result_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        count_native = ctypes.c_size_t()
        check(native.qrace_job_result_get_measured_bit_count(result_native, index_native, ctypes.byref(count_native)))
        return count_native.value


def job_result_get_memory(result: JobResult | None, index: int) -> str:
    """Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
    for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.

    On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
    """
    with runtime.use_handles((result, JobResult)) as (result_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        memory_native = ctypes.c_void_p()
        check(native.qrace_job_result_get_memory(result_native, index_native, ctypes.byref(memory_native)))
        return take_text(memory_native.value)


def job_result_get_points(result: JobResult | None, index: int, measured_bit: int) -> list[Complex]:
    """Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
    at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
    signal at each nanosecond.

    `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
    until the result is freed.
    """
    with runtime.use_handles((result, JobResult)) as (result_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        measured_bit_native = runtime.check_integer(measured_bit, 0, 0xFFFF_FFFF_FFFF_FFFF, "measured_bit")
        points_native = ctypes.POINTER(native.QraceComplex)()
        point_count_native = ctypes.c_size_t()
        check(native.qrace_job_result_get_points(result_native, index_native, measured_bit_native, ctypes.byref(points_native), ctypes.byref(point_count_native)))
        return runtime.read_array(points_native, point_count_native.value, structs.read_complex)


def job_result_get_shots(result: JobResult | None) -> int:
    """Writes to `*shots` how many times each circuit was run."""
    with runtime.use_handles((result, JobResult)) as (result_native,):
        shots_native = ctypes.c_uint64()
        check(native.qrace_job_result_get_shots(result_native, ctypes.byref(shots_native)))
        return shots_native.value


def job_save_data(job: Job | None, path: str | None) -> None:
    """Waits until the job has ended, and saves the file of all that it measured, over any file at
    `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
    """
    with runtime.use_handles((job, Job)) as (job_native,):
        path_native = runtime.encode_text(path, "path")
        check(native.qrace_job_save_data(job_native, path_native))


def job_wait(job: Job | None, timeout: float) -> JobStatus:
    """Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
    is then. A job that has not ended is no failure: it may be waited for again.
    """
    with runtime.use_handles((job, Job)) as (job_native,):
        timeout_native = runtime.check_number(timeout, "timeout")
        job_status_native = ctypes.c_int32()
        check(native.qrace_job_wait(job_native, timeout_native, ctypes.byref(job_status_native)))
        return JobStatus(job_status_native.value)


def latex_options_new() -> LatexOptions:
    """Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.

    On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
    null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_latex_options_new(ctypes.byref(options_native)))
    return LatexOptions(options_native.value)


def latex_options_set_fold(options: LatexOptions | None, fold: int) -> None:
    """Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
    marked with `…`. A `fold` of -1 is for one row as long as the circuit.
    """
    with runtime.use_handles((options, LatexOptions)) as (options_native,):
        fold_native = runtime.check_integer(fold, -0x8000_0000, 0x7FFF_FFFF, "fold")
        check(native.qrace_latex_options_set_fold(options_native, fold_native))


def measured_bits_new() -> MeasuredBits:
    """Makes measured bits with no bit in them.

    On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
    is null.
    """
    measured_native = ctypes.c_void_p()
    check(native.qrace_measured_bits_new(ctypes.byref(measured_native)))
    return MeasuredBits(measured_native.value)


def measured_bits_set(measured: MeasuredBits | None, name: str | None, values: Sequence[float]) -> None:
    """Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
    it, shot by shot, as qrace-control gives it. The bits take a copy.
    """
    with runtime.use_handles((measured, MeasuredBits)) as (measured_native,):
        name_native = runtime.encode_text(name, "name")
        values_native = runtime.copy_array(ctypes.c_double, [runtime.check_number(value, "values") for value in runtime.check_array(values, "values")])
        value_count_native = runtime.get_length("value_count", values)
        check(native.qrace_measured_bits_set(measured_native, name_native, values_native, value_count_native))


def measured_state_get_statevector(measured: MeasuredState | None) -> Statevector:
    """Gives the state after the measurement, as one of its own.

    On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
    measured state; on failure it is null.
    """
    with runtime.use_handles((measured, MeasuredState)) as (measured_native,):
        statevector_native = ctypes.c_void_p()
        check(native.qrace_measured_state_get_statevector(measured_native, ctypes.byref(statevector_native)))
        return Statevector(statevector_native.value)


def measured_state_get_value(measured: MeasuredState | None) -> str:
    """Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
    the last character. On failure `*value` is null.
    """
    with runtime.use_handles((measured, MeasuredState)) as (measured_native,):
        value_native = ctypes.c_void_p()
        check(native.qrace_measured_state_get_value(measured_native, ctypes.byref(value_native)))
        return take_text(value_native.value)


def multiplier(num_state_qubits: int) -> QuantumCircuit:
    """Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
    stay.

    The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
    `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
    is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    num_state_qubits_native = runtime.check_integer(num_state_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_state_qubits")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_multiplier(num_state_qubits_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def noise_model_add_local(noise: NoiseModel | None, gate: str | None, qubits: Sequence[int], local: NoiseModel | None) -> None:
    """Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
    the one added last counts.

    `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
    that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
    for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
    no local noise of its own.
    """
    with runtime.use_handles((noise, NoiseModel), (local, NoiseModel)) as (noise_native, local_native,):
        gate_native = runtime.encode_text(gate, "gate")
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        check(native.qrace_noise_model_add_local(noise_native, gate_native, qubits_native, qubit_count_native, local_native))


def noise_model_new() -> NoiseModel:
    """Makes a noise model without noise, to set the noise of.

    On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
    """
    noise_native = ctypes.c_void_p()
    check(native.qrace_noise_model_new(ctypes.byref(noise_native)))
    return NoiseModel(noise_native.value)


def noise_model_set_bit_flip(noise: NoiseModel | None, chance: float) -> None:
    """Sets the chance that a gate flips a qubit it is on: an X after it."""
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_bit_flip(noise_native, chance_native))


def noise_model_set_depolarizing(noise: NoiseModel | None, chance: float) -> None:
    """Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely."""
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_depolarizing(noise_native, chance_native))


def noise_model_set_depolarizing_pair(noise: NoiseModel | None, chance: float) -> None:
    """Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
    nothing on each, and not nothing on both. Each of these 15 is as likely.
    """
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_depolarizing_pair(noise_native, chance_native))


def noise_model_set_depolarizing_two_qubit(noise: NoiseModel | None, chance: float) -> None:
    """Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
    for each of its qubits.
    """
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_depolarizing_two_qubit(noise_native, chance_native))


def noise_model_set_phase_flip(noise: NoiseModel | None, chance: float) -> None:
    """Sets the chance that a gate flips the phase of a qubit it is on: a Z after it."""
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_phase_flip(noise_native, chance_native))


def noise_model_set_readout_0_as_1(noise: NoiseModel | None, chance: float) -> None:
    """Sets the chance that a qubit at 0 is read as 1."""
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_readout_0_as_1(noise_native, chance_native))


def noise_model_set_readout_1_as_0(noise: NoiseModel | None, chance: float) -> None:
    """Sets the chance that a qubit at 1 is read as 0."""
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        chance_native = runtime.check_number(chance, "chance")
        check(native.qrace_noise_model_set_readout_1_as_0(noise_native, chance_native))


def noise_model_set_relaxation(noise: NoiseModel | None, t1: float, t2: float, gate_seconds: float) -> None:
    """Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
    three times are in seconds.

    `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
    the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
    long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
    """
    with runtime.use_handles((noise, NoiseModel)) as (noise_native,):
        t1_native = runtime.check_number(t1, "t1")
        t2_native = runtime.check_number(t2, "t2")
        gate_seconds_native = runtime.check_number(gate_seconds, "gate_seconds")
        check(native.qrace_noise_model_set_relaxation(noise_native, t1_native, t2_native, gate_seconds_native))


def optimal_num_iterations(num_solutions: int, num_qubits: int) -> int:
    """Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
    measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
    search starts from every value alike. More steps than this make it less likely again.

    More than 52 qubits are `QRACE_UNSUPPORTED`.
    """
    num_solutions_native = runtime.check_integer(num_solutions, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_solutions")
    num_qubits_native = runtime.check_integer(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_qubits")
    num_iterations_native = ctypes.c_uint32()
    check(native.qrace_optimal_num_iterations(num_solutions_native, num_qubits_native, ctypes.byref(num_iterations_native)))
    return num_iterations_native.value


def phase_estimation(num_evaluation_qubits: int, unitary: QuantumCircuit | None) -> QuantumCircuit:
    """Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
    by a part `φ` of a whole turn and changes in no other way.

    The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
    divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
    The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
    and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
    `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    with runtime.use_handles((unitary, QuantumCircuit)) as (unitary_native,):
        num_evaluation_qubits_native = runtime.check_integer(num_evaluation_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_evaluation_qubits")
        circuit_native = ctypes.c_void_p()
        check(native.qrace_phase_estimation(num_evaluation_qubits_native, unitary_native, ctypes.byref(circuit_native)))
        return QuantumCircuit(circuit_native.value)


def prepare_state(amplitudes: Sequence[Complex]) -> QuantumCircuit:
    """Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
    value of the qubits, as `qrace_statevector_get_amplitudes` gives them.

    The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
    than 16 qubits is `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    amplitudes_native = runtime.copy_array(native.QraceComplex, [structs.pack_complex(value) for value in runtime.check_array(amplitudes, "amplitudes")])
    amplitude_count_native = runtime.get_length("amplitude_count", amplitudes)
    circuit_native = ctypes.c_void_p()
    check(native.qrace_prepare_state(amplitudes_native, amplitude_count_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def projects_get_count(projects: Projects | None) -> int:
    """Writes to `*count` how many projects there are."""
    with runtime.use_handles((projects, Projects)) as (projects_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_projects_get_count(projects_native, ctypes.byref(count_native)))
        return count_native.value


def projects_get_project(projects: Projects | None, index: int) -> Project:
    """Writes to `*project` the project at `index`, from 0."""
    with runtime.use_handles((projects, Projects)) as (projects_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        project_native = native.QraceProject()
        check(native.qrace_projects_get_project(projects_native, index_native, ctypes.byref(project_native)))
        return structs.read_project(project_native)


def provider_create_time_request(provider: Provider | None, project_id: str | None, qpu_seconds: float, reason: str | None) -> str:
    """Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
    read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
    for no project.

    On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
    failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        project_id_native = runtime.encode_text(project_id, "project_id")
        qpu_seconds_native = runtime.check_number(qpu_seconds, "qpu_seconds")
        reason_native = runtime.encode_text(reason, "reason")
        request_id_native = ctypes.c_void_p()
        check(native.qrace_provider_create_time_request(provider_native, project_id_native, qpu_seconds_native, reason_native, ctypes.byref(request_id_native)))
        return take_text(request_id_native.value)


def provider_get_backend(provider: Provider | None, name: str | None) -> Backend:
    """Asks the server for the quantum computer of a name.

    On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        name_native = runtime.encode_text(name, "name")
        backend_native = ctypes.c_void_p()
        check(native.qrace_provider_get_backend(provider_native, name_native, ctypes.byref(backend_native)))
        return Backend(backend_native.value)


def provider_get_backends(provider: Provider | None) -> Backends:
    """Asks the server for the quantum computers it knows, those that are offline too.

    On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        backends_native = ctypes.c_void_p()
        check(native.qrace_provider_get_backends(provider_native, ctypes.byref(backends_native)))
        return Backends(backends_native.value)


def provider_get_for_user(provider: Provider | None, user: str | None) -> Provider:
    """Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
    finds are that user's alone. It is for a program that sends jobs for others, as a server does.
    `provider` must have been made with a key.

    On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        user_native = runtime.encode_text(user, "user")
        user_provider_native = ctypes.c_void_p()
        check(native.qrace_provider_get_for_user(provider_native, user_native, ctypes.byref(user_provider_native)))
        return Provider(user_provider_native.value)


def provider_get_job(provider: Provider | None, job_id: str | None) -> Job:
    """Asks the server for a job that was sent before, by its id, from this program or another. The
    bits of its counts are in one register, as the server does not know the names of others.

    On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        job_id_native = runtime.encode_text(job_id, "job_id")
        job_native = ctypes.c_void_p()
        check(native.qrace_provider_get_job(provider_native, job_id_native, ctypes.byref(job_native)))
        return Job(job_native.value)


def provider_get_projects(provider: Provider | None) -> Projects:
    """Asks the cloud for the projects of the token's user, by name. The token must be for no project.

    On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        projects_native = ctypes.c_void_p()
        check(native.qrace_provider_get_projects(provider_native, ctypes.byref(projects_native)))
        return Projects(projects_native.value)


def provider_get_requests(provider: Provider | None) -> Requests:
    """Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
    must be for no project.

    On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
    """
    with runtime.use_handles((provider, Provider)) as (provider_native,):
        requests_native = ctypes.c_void_p()
        check(native.qrace_provider_get_requests(provider_native, ctypes.byref(requests_native)))
        return Requests(requests_native.value)


def provider_new(url: str | None, token: str | None) -> Provider:
    """Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
    that its page Tokens gave. Nothing is sent yet.

    On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
    """
    url_native = runtime.encode_text(url, "url")
    token_native = runtime.encode_text(token, "token")
    provider_native = ctypes.c_void_p()
    check(native.qrace_provider_new(url_native, token_native, ctypes.byref(provider_native)))
    return Provider(provider_native.value)


def provider_new_with_key(url: str | None, client: str | None, key_file: str | None) -> Provider:
    """Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
    between. The admin of the runner must have registered the public key of `client`; `key_file`
    is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
    that not every user of this computer can read. The key signs each request and is never sent.
    Nothing is sent yet.

    On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
    """
    url_native = runtime.encode_text(url, "url")
    client_native = runtime.encode_text(client, "client")
    key_file_native = runtime.encode_text(key_file, "key_file")
    provider_native = ctypes.c_void_p()
    check(native.qrace_provider_new_with_key(url_native, client_native, key_file_native, ctypes.byref(provider_native)))
    return Provider(provider_native.value)


def qaoa_ansatz(cost_operator: SparsePauliOp | None, reps: int) -> QuantumCircuit:
    """Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
    times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.

    Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
    cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
    is `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    with runtime.use_handles((cost_operator, SparsePauliOp)) as (cost_operator_native,):
        reps_native = runtime.check_integer(reps, 0, 0xFFFF_FFFF_FFFF_FFFF, "reps")
        circuit_native = ctypes.c_void_p()
        check(native.qrace_qaoa_ansatz(cost_operator_native, reps_native, ctypes.byref(circuit_native)))
        return QuantumCircuit(circuit_native.value)


def qft(num_qubits: int) -> QuantumCircuit:
    """Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
    `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
    `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    num_qubits_native = runtime.check_integer(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_qubits")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_qft(num_qubits_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def quantum_circuit_add_classical_register(circuit: QuantumCircuit | None, size: int, name: str | None) -> None:
    """Adds `size` bits under a name. They are numbered after the bits there are."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        size_native = runtime.check_integer(size, 0, 0xFFFF_FFFF_FFFF_FFFF, "size")
        name_native = runtime.encode_text(name, "name")
        check(native.qrace_quantum_circuit_add_classical_register(circuit_native, size_native, name_native))


def quantum_circuit_add_quantum_register(circuit: QuantumCircuit | None, size: int, name: str | None) -> None:
    """Adds `size` qubits under a name. They are numbered after the qubits there are."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        size_native = runtime.check_integer(size, 0, 0xFFFF_FFFF_FFFF_FFFF, "size")
        name_native = runtime.encode_text(name, "name")
        check(native.qrace_quantum_circuit_add_quantum_register(circuit_native, size_native, name_native))


def quantum_circuit_append(circuit: QuantumCircuit | None, name: str | None, params: Sequence[float], qubits: Sequence[int]) -> None:
    """Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
    what the `h`, `cx` and `rz` of a wrapper call.

    `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
    order: controls before targets. `rz` is `(\"rz\", &phi, 1, &qubit, 1)`.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        name_native = runtime.encode_text(name, "name")
        params_native = runtime.copy_array(ctypes.c_double, [runtime.check_number(value, "params") for value in runtime.check_array(params, "params")])
        param_count_native = runtime.get_length("param_count", params)
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        check(native.qrace_quantum_circuit_append(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native))


def quantum_circuit_append_expressions(circuit: QuantumCircuit | None, name: str | None, params: Sequence[str | None], qubits: Sequence[int]) -> None:
    """Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
    `2 * theta + pi / 2`.

    A name in `params` that the program does not have is a new parameter of the circuit, for
    `qrace_quantum_circuit_assign_parameters` to give a value.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        name_native = runtime.encode_text(name, "name")
        params_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "params") for value in runtime.check_array(params, "params")])
        param_count_native = runtime.get_length("param_count", params)
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        check(native.qrace_quantum_circuit_append_expressions(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native))


def quantum_circuit_assign_parameters(circuit: QuantumCircuit | None, names: Sequence[str | None], values: Sequence[float]) -> QuantumCircuit:
    """Makes the circuit with parameters given values: `values[i]` is for the parameter
    `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.

    An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
    `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
    name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
    that are not as many.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        names_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "names") for value in runtime.check_array(names, "names")])
        name_count_native = runtime.get_length("name_count", names)
        values_native = runtime.copy_array(ctypes.c_double, [runtime.check_number(value, "values") for value in runtime.check_array(values, "values")])
        value_count_native = runtime.get_length("value_count", values)
        assigned_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_assign_parameters(circuit_native, names_native, name_count_native, values_native, value_count_native, ctypes.byref(assigned_native)))
        return QuantumCircuit(assigned_native.value)


def quantum_circuit_barrier(circuit: QuantumCircuit | None, qubits: Sequence[int]) -> None:
    """Keeps what is before it on these qubits apart from what is after it, in a drawing and when
    gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        check(native.qrace_quantum_circuit_barrier(circuit_native, qubits_native, qubit_count_native))


def quantum_circuit_compose(circuit: QuantumCircuit | None, other: QuantumCircuit | None, qubits: Sequence[int], clbits: Sequence[int]) -> QuantumCircuit:
    """Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
    bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
    bits.

    `circuit` keeps its program and its parameters. `other` is written as the instructions it
    comes to, so its parameters need values. On success `*composed` is a handle to free with
    `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
    `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (other, QuantumCircuit)) as (circuit_native, other_native,):
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        clbits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "clbits") for value in runtime.check_array(clbits, "clbits")])
        clbit_count_native = runtime.get_length("clbit_count", clbits)
        composed_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_compose(circuit_native, other_native, qubits_native, qubit_count_native, clbits_native, clbit_count_native, ctypes.byref(composed_native)))
        return QuantumCircuit(composed_native.value)


def quantum_circuit_control(circuit: QuantumCircuit | None, num_ctrl_qubits: int) -> QuantumCircuit:
    """Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
    They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
    bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.

    On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
    is null.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        num_ctrl_qubits_native = runtime.check_integer(num_ctrl_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_ctrl_qubits")
        controlled_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_control(circuit_native, num_ctrl_qubits_native, ctypes.byref(controlled_native)))
        return QuantumCircuit(controlled_native.value)


def quantum_circuit_copy(circuit: QuantumCircuit | None) -> QuantumCircuit:
    """Makes a circuit that is the same as another, and apart from it: a change to one is no change
    to the other. One may then be simulated on a thread while the other is added to.

    On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        copy_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_copy(circuit_native, ctypes.byref(copy_native)))
        return QuantumCircuit(copy_native.value)


def quantum_circuit_count_ops(circuit: QuantumCircuit | None) -> Counts:
    """Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
    `measure`. A barrier is counted too. The circuit is evaluated for it.

    On success `*counts` is a handle to read as the counts of a simulation are and to free with
    `qrace_counts_free`; on failure it is null.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        counts_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_count_ops(circuit_native, ctypes.byref(counts_native)))
        return Counts(counts_native.value)


def quantum_circuit_delay(circuit: QuantumCircuit | None, duration: float, qubits: Sequence[int], unit: str | None) -> None:
    """Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
    `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        duration_native = runtime.check_number(duration, "duration")
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        unit_native = runtime.encode_text(unit, "unit")
        check(native.qrace_quantum_circuit_delay(circuit_native, duration_native, qubits_native, qubit_count_native, unit_native))


def quantum_circuit_depth(circuit: QuantumCircuit | None) -> int:
    """Writes to `*depth` how many steps the circuit takes if operations on different qubits are
    done at once: the longest row of operations that each wait for the one before. A barrier is
    no step.

    The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
    drawn.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        depth_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_depth(circuit_native, ctypes.byref(depth_native)))
        return depth_native.value


def quantum_circuit_from_qasm(qasm: str | None) -> QuantumCircuit:
    """Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
    is read too, converted first as `qrace_convert_qasm2` converts one.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    qasm_native = runtime.encode_text(qasm, "qasm")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_quantum_circuit_from_qasm(qasm_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def quantum_circuit_from_qasm_file(path: str | None) -> QuantumCircuit:
    """Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
    from beside it, and its statements are part of the circuit.

    `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
    `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
    line and column of the `include`, and its message names the file and the place in it. A
    program that holds a zero byte, where a text of C ends, is refused.
    """
    path_native = runtime.encode_text(path, "path")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_quantum_circuit_from_qasm_file(path_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def quantum_circuit_get_creg(circuit: QuantumCircuit | None, index: int) -> Register:
    """Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
    of their bits.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        creg_native = native.QraceRegister()
        check(native.qrace_quantum_circuit_get_creg(circuit_native, index_native, ctypes.byref(creg_native)))
        return structs.read_register(creg_native)


def quantum_circuit_get_creg_count(circuit: QuantumCircuit | None) -> int:
    """Writes to `*count` how many classical registers the circuit has."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_get_creg_count(circuit_native, ctypes.byref(count_native)))
        return count_native.value


def quantum_circuit_get_instructions(circuit: QuantumCircuit | None) -> Instructions:
    """Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
    the gates of `stdgates.inc`, and its angles are worked out.

    On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
    null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
    anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        instructions_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_get_instructions(circuit_native, ctypes.byref(instructions_native)))
        return Instructions(instructions_native.value)


def quantum_circuit_get_parameter(circuit: QuantumCircuit | None, index: int) -> str | None:
    """Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
    order the program declares them.

    The name is zero-terminated text the circuit owns: do not free it. It is valid until the
    circuit is freed.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        name_native = ctypes.c_char_p()
        check(native.qrace_quantum_circuit_get_parameter(circuit_native, index_native, ctypes.byref(name_native)))
        return runtime.read_text(name_native.value)


def quantum_circuit_get_parameter_count(circuit: QuantumCircuit | None) -> int:
    """Writes to `*count` how many parameters the circuit has: the inputs of its program that are
    yet to be given a value, as `input float theta;`.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_get_parameter_count(circuit_native, ctypes.byref(count_native)))
        return count_native.value


def quantum_circuit_get_qreg(circuit: QuantumCircuit | None, index: int) -> Register:
    """Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
    of their qubits: those of a program that names hardware qubits come first, `$0` and up.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        qreg_native = native.QraceRegister()
        check(native.qrace_quantum_circuit_get_qreg(circuit_native, index_native, ctypes.byref(qreg_native)))
        return structs.read_register(qreg_native)


def quantum_circuit_get_qreg_count(circuit: QuantumCircuit | None) -> int:
    """Writes to `*count` how many quantum registers the circuit has."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_get_qreg_count(circuit_native, ctypes.byref(count_native)))
        return count_native.value


def quantum_circuit_inverse(circuit: QuantumCircuit | None) -> QuantumCircuit:
    """Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
    measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.

    On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
    is null.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        inverse_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_inverse(circuit_native, ctypes.byref(inverse_native)))
        return QuantumCircuit(inverse_native.value)


def quantum_circuit_measure(circuit: QuantumCircuit | None, qubit: int, clbit: int) -> None:
    """Measures a qubit into a bit."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        qubit_native = runtime.check_integer(qubit, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubit")
        clbit_native = runtime.check_integer(clbit, 0, 0xFFFF_FFFF_FFFF_FFFF, "clbit")
        check(native.qrace_quantum_circuit_measure(circuit_native, qubit_native, clbit_native))


def quantum_circuit_measure_all(circuit: QuantumCircuit | None) -> None:
    """Measures every qubit into a new register of bits, `meas`, after a barrier."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        check(native.qrace_quantum_circuit_measure_all(circuit_native))


def quantum_circuit_new(num_qubits: int, num_clbits: int) -> QuantumCircuit:
    """Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
    `c`, with the gates of `stdgates.inc`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
    """
    num_qubits_native = runtime.check_integer(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_qubits")
    num_clbits_native = runtime.check_integer(num_clbits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_clbits")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_quantum_circuit_new(num_qubits_native, num_clbits_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def quantum_circuit_num_clbits(circuit: QuantumCircuit | None) -> int:
    """Writes to `*num_clbits` how many bits the circuit has."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        num_clbits_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_num_clbits(circuit_native, ctypes.byref(num_clbits_native)))
        return num_clbits_native.value


def quantum_circuit_num_qubits(circuit: QuantumCircuit | None) -> int:
    """Writes to `*num_qubits` how many qubits the circuit has."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        num_qubits_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_num_qubits(circuit_native, ctypes.byref(num_qubits_native)))
        return num_qubits_native.value


def quantum_circuit_power(circuit: QuantumCircuit | None, exponent: int) -> QuantumCircuit:
    """Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
    more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.

    On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
    is null.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        exponent_native = runtime.check_integer(exponent, -0x8000_0000, 0x7FFF_FFFF, "exponent")
        power_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_power(circuit_native, exponent_native, ctypes.byref(power_native)))
        return QuantumCircuit(power_native.value)


def quantum_circuit_reset(circuit: QuantumCircuit | None, qubit: int) -> None:
    """Puts a qubit back to 0."""
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        qubit_native = runtime.check_integer(qubit, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubit")
        check(native.qrace_quantum_circuit_reset(circuit_native, qubit_native))


def quantum_circuit_size(circuit: QuantumCircuit | None) -> int:
    """Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
    delays. The circuit is evaluated for it.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        size_native = ctypes.c_size_t()
        check(native.qrace_quantum_circuit_size(circuit_native, ctypes.byref(size_native)))
        return size_native.value


def quantum_circuit_to_qasm(circuit: QuantumCircuit | None) -> str:
    """Writes the circuit as the text of an OpenQASM 3 program.

    On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
    """
    with runtime.use_handles((circuit, QuantumCircuit)) as (circuit_native,):
        qasm_native = ctypes.c_void_p()
        check(native.qrace_quantum_circuit_to_qasm(circuit_native, ctypes.byref(qasm_native)))
        return take_text(qasm_native.value)


def real_amplitudes(num_qubits: int, entanglement: Entanglement, reps: int) -> QuantumCircuit:
    """Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
    again. It has real amplitudes only.

    Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
    each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.

    On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
    null.
    """
    num_qubits_native = runtime.check_integer(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_qubits")
    entanglement_native = runtime.get_number(entanglement, Entanglement, "entanglement")
    reps_native = runtime.check_integer(reps, 0, 0xFFFF_FFFF_FFFF_FFFF, "reps")
    circuit_native = ctypes.c_void_p()
    check(native.qrace_real_amplitudes(num_qubits_native, entanglement_native, reps_native, ctypes.byref(circuit_native)))
    return QuantumCircuit(circuit_native.value)


def requests_get_count(requests: Requests | None) -> int:
    """Writes to `*count` how many requests there are."""
    with runtime.use_handles((requests, Requests)) as (requests_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_requests_get_count(requests_native, ctypes.byref(count_native)))
        return count_native.value


def requests_get_request(requests: Requests | None, index: int) -> Request:
    """Writes to `*request` the request at `index`, from 0."""
    with runtime.use_handles((requests, Requests)) as (requests_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        request_native = native.QraceRequest()
        check(native.qrace_requests_get_request(requests_native, index_native, ctypes.byref(request_native)))
        return structs.read_request(request_native)


def run_options_new() -> RunOptions:
    """Makes the options of a job: 1024 shots, of which the bits are sent.

    On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_run_options_new(ctypes.byref(options_native)))
    return RunOptions(options_native.value)


def run_options_set_meas_level(options: RunOptions | None, meas_level: MeasLevel) -> None:
    """Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
    called.
    """
    with runtime.use_handles((options, RunOptions)) as (options_native,):
        meas_level_native = runtime.get_number(meas_level, MeasLevel, "meas_level")
        check(native.qrace_run_options_set_meas_level(options_native, meas_level_native))


def run_options_set_meas_return(options: RunOptions | None, meas_return: MeasReturnType) -> None:
    """Sets whether the backend sends the points of each shot, as it does at
    `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
    `QRACE_MEAS_RAW`. Bits always come shot by shot.
    """
    with runtime.use_handles((options, RunOptions)) as (options_native,):
        meas_return_native = runtime.get_number(meas_return, MeasReturnType, "meas_return")
        check(native.qrace_run_options_set_meas_return(options_native, meas_return_native))


def run_options_set_project_id(options: RunOptions | None, project_id: str | None) -> None:
    """Sets the project whose time the job takes, by its id. A token that is for a project says it already,
    and a runner has no projects.
    """
    with runtime.use_handles((options, RunOptions)) as (options_native,):
        project_id_native = runtime.encode_text(project_id, "project_id")
        check(native.qrace_run_options_set_project_id(options_native, project_id_native))


def run_options_set_shots(options: RunOptions | None, shots: int) -> None:
    """Sets how many times each circuit is run."""
    with runtime.use_handles((options, RunOptions)) as (options_native,):
        shots_native = runtime.check_integer(shots, 0, 0xFFFF_FFFF_FFFF_FFFF, "shots")
        check(native.qrace_run_options_set_shots(options_native, shots_native))


def simulate(circuit: QuantumCircuit | None, options: SimulationOptions | None) -> SimulationResult:
    """Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
    its bits measured.

    `options` is null, or what is asked of the run. On success `*result` is a handle to free
    with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
    options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
    times are not possible, is `QRACE_INVALID_INPUT`.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (options, SimulationOptions)) as (circuit_native, options_native,):
        result_native = ctypes.c_void_p()
        check(native.qrace_simulate(circuit_native, options_native, ctypes.byref(result_native)))
        return SimulationResult(result_native.value)


def simulation_options_new() -> SimulationOptions:
    """Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
    each run, at most 28 qubits, and no noise.

    On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
    is null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_simulation_options_new(ctypes.byref(options_native)))
    return SimulationOptions(options_native.value)


def simulation_options_set_max_qubits(options: SimulationOptions | None, max_qubits: int) -> None:
    """Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
    takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
    is unless set are 4 GiB.
    """
    with runtime.use_handles((options, SimulationOptions)) as (options_native,):
        max_qubits_native = runtime.check_integer(max_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "max_qubits")
        check(native.qrace_simulation_options_set_max_qubits(options_native, max_qubits_native))


def simulation_options_set_noise(options: SimulationOptions | None, noise: NoiseModel | None) -> None:
    """Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
    freed after. Gates are exact unless this is set.
    """
    with runtime.use_handles((options, SimulationOptions), (noise, NoiseModel)) as (options_native, noise_native,):
        check(native.qrace_simulation_options_set_noise(options_native, noise_native))


def simulation_options_set_seed(options: SimulationOptions | None, seed: int) -> None:
    """Sets what the random numbers start from: the same seed gives the same counts. Options whose
    seed is not set give each run a seed of its own, which its result names.
    """
    with runtime.use_handles((options, SimulationOptions)) as (options_native,):
        seed_native = runtime.check_integer(seed, 0, 0xFFFF_FFFF_FFFF_FFFF, "seed")
        check(native.qrace_simulation_options_set_seed(options_native, seed_native))


def simulation_options_set_shots(options: SimulationOptions | None, shots: int) -> None:
    """Sets how many times the circuit is run. A simulation with no shots is refused."""
    with runtime.use_handles((options, SimulationOptions)) as (options_native,):
        shots_native = runtime.check_integer(shots, 0, 0xFFFF_FFFF_FFFF_FFFF, "shots")
        check(native.qrace_simulation_options_set_shots(options_native, shots_native))


def simulation_result_get_counts(result: SimulationResult | None) -> Counts:
    """Gives how many shots measured each value of the bits, as counts of their own.

    On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
    result; on failure it is null.
    """
    with runtime.use_handles((result, SimulationResult)) as (result_native,):
        counts_native = ctypes.c_void_p()
        check(native.qrace_simulation_result_get_counts(result_native, ctypes.byref(counts_native)))
        return Counts(counts_native.value)


def simulation_result_get_seed(result: SimulationResult | None) -> int:
    """Writes to `*seed` the seed the run used: given again, it gives the same counts again."""
    with runtime.use_handles((result, SimulationResult)) as (result_native,):
        seed_native = ctypes.c_uint64()
        check(native.qrace_simulation_result_get_seed(result_native, ctypes.byref(seed_native)))
        return seed_native.value


def simulation_result_get_shots(result: SimulationResult | None) -> int:
    """Writes to `*shots` how many times the circuit was run."""
    with runtime.use_handles((result, SimulationResult)) as (result_native,):
        shots_native = ctypes.c_uint64()
        check(native.qrace_simulation_result_get_shots(result_native, ctypes.byref(shots_native)))
        return shots_native.value


def sparse_pauli_op_copy(observable: SparsePauliOp | None) -> SparsePauliOp:
    """Makes an observable that is the same as another, and apart from it: a gradient or an
    expectation value may be worked out with one on a thread while the other is used, or freed.

    On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
    """
    with runtime.use_handles((observable, SparsePauliOp)) as (observable_native,):
        copy_native = ctypes.c_void_p()
        check(native.qrace_sparse_pauli_op_copy(observable_native, ctypes.byref(copy_native)))
        return SparsePauliOp(copy_native.value)


def sparse_pauli_op_from_list(labels: Sequence[str | None], coefficients: Sequence[float]) -> SparsePauliOp:
    """Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.

    The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
    handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
    """
    labels_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "labels") for value in runtime.check_array(labels, "labels")])
    label_count_native = runtime.get_length("label_count", labels)
    coefficients_native = runtime.copy_array(ctypes.c_double, [runtime.check_number(value, "coefficients") for value in runtime.check_array(coefficients, "coefficients")])
    coefficient_count_native = runtime.get_length("coefficient_count", coefficients)
    observable_native = ctypes.c_void_p()
    check(native.qrace_sparse_pauli_op_from_list(labels_native, label_count_native, coefficients_native, coefficient_count_native, ctypes.byref(observable_native)))
    return SparsePauliOp(observable_native.value)


def sparse_pauli_op_get_term(observable: SparsePauliOp | None, index: int) -> PauliTerm:
    """Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
    they were given in.
    """
    with runtime.use_handles((observable, SparsePauliOp)) as (observable_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        term_native = native.QracePauliTerm()
        check(native.qrace_sparse_pauli_op_get_term(observable_native, index_native, ctypes.byref(term_native)))
        return structs.read_pauli_term(term_native)


def sparse_pauli_op_get_term_count(observable: SparsePauliOp | None) -> int:
    """Writes to `*count` how many Pauli strings the observable is the sum of."""
    with runtime.use_handles((observable, SparsePauliOp)) as (observable_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_sparse_pauli_op_get_term_count(observable_native, ctypes.byref(count_native)))
        return count_native.value


def sparse_pauli_op_num_qubits(observable: SparsePauliOp | None) -> int:
    """Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
    strings has.
    """
    with runtime.use_handles((observable, SparsePauliOp)) as (observable_native,):
        num_qubits_native = ctypes.c_size_t()
        check(native.qrace_sparse_pauli_op_num_qubits(observable_native, ctypes.byref(num_qubits_native)))
        return num_qubits_native.value


def statevector_evolve(statevector: Statevector | None, circuit: QuantumCircuit | None) -> Statevector:
    """Gives the state that the gates of a circuit leave of a state, which stays as it is.

    On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
    circuit is on as many qubits as the state, and one that measures or resets a qubit is
    `QRACE_INVALID_INPUT`.
    """
    with runtime.use_handles((statevector, Statevector), (circuit, QuantumCircuit)) as (statevector_native, circuit_native,):
        evolved_native = ctypes.c_void_p()
        check(native.qrace_statevector_evolve(statevector_native, circuit_native, ctypes.byref(evolved_native)))
        return Statevector(evolved_native.value)


def statevector_expectation_value(statevector: Statevector | None, observable: SparsePauliOp | None) -> float:
    """Writes to `*value` what a state is expected to measure of an observable: its mean over many
    shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
    """
    with runtime.use_handles((statevector, Statevector), (observable, SparsePauliOp)) as (statevector_native, observable_native,):
        value_native = ctypes.c_double()
        check(native.qrace_statevector_expectation_value(statevector_native, observable_native, ctypes.byref(value_native)))
        return value_native.value


def statevector_from_label(label: str | None) -> Statevector:
    """Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
    a 1, and `r` and `l` for those with an `s` after the `h`.

    On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
    null.
    """
    label_native = runtime.encode_text(label, "label")
    statevector_native = ctypes.c_void_p()
    check(native.qrace_statevector_from_label(label_native, ctypes.byref(statevector_native)))
    return Statevector(statevector_native.value)


def statevector_get_amplitude(statevector: Statevector | None, index: int) -> Complex:
    """Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
    `qrace_statevector_get_amplitudes` gives.

    An index past the last amplitude is `QRACE_INVALID_INPUT`.
    """
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        amplitude_native = native.QraceComplex()
        check(native.qrace_statevector_get_amplitude(statevector_native, index_native, ctypes.byref(amplitude_native)))
        return structs.read_complex(amplitude_native)


def statevector_get_amplitudes(statevector: Statevector | None) -> list[Complex]:
    """Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
    there are: 2 to the power of the qubits.

    The amplitude at an index is that of the value of the qubits whose number the index is,
    where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
    state is freed. On a failure neither is written.
    """
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        amplitudes_native = ctypes.POINTER(native.QraceComplex)()
        amplitude_count_native = ctypes.c_size_t()
        check(native.qrace_statevector_get_amplitudes(statevector_native, ctypes.byref(amplitudes_native), ctypes.byref(amplitude_count_native)))
        return runtime.read_array(amplitudes_native, amplitude_count_native.value, structs.read_complex)


def statevector_get_memory_size(statevector: Statevector | None) -> int:
    """Gives how many bytes the amplitudes of the state take, or 0 if it is null.

    It is for a language whose garbage collector has to be told what a handle holds.
    """
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        result: int = native.qrace_statevector_get_memory_size(statevector_native)
        return result


def statevector_get_probabilities(statevector: Statevector | None) -> array.array[float]:
    """Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
    `*probabilities_count` how many there are: 2 to the power of the qubits.

    The probability at an index is that of the value whose number the index is, as with
    `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
    freed. The first call works it out, and takes half as much memory again as the state does.
    On a failure neither is written.
    """
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        probabilities_native = ctypes.POINTER(ctypes.c_double)()
        probabilities_count_native = ctypes.c_size_t()
        check(native.qrace_statevector_get_probabilities(statevector_native, ctypes.byref(probabilities_native), ctypes.byref(probabilities_count_native)))
        return runtime.read_numbers(probabilities_native, probabilities_count_native.value)


def statevector_measure(statevector: Statevector | None, qubits: Sequence[int], seed: int | None) -> MeasuredState:
    """Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.

    `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
    with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
    failure it is null.
    """
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        seed_native = runtime.copy_array(ctypes.c_uint64, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "seed") for value in runtime.check_array(runtime.list_optional(seed), "seed")])
        measured_native = ctypes.c_void_p()
        check(native.qrace_statevector_measure(statevector_native, qubits_native, qubit_count_native, seed_native, ctypes.byref(measured_native)))
        return MeasuredState(measured_native.value)


def statevector_num_qubits(statevector: Statevector | None) -> int:
    """Writes to `*num_qubits` how many qubits the state is of."""
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        num_qubits_native = ctypes.c_size_t()
        check(native.qrace_statevector_num_qubits(statevector_native, ctypes.byref(num_qubits_native)))
        return num_qubits_native.value


def statevector_sample_counts(statevector: Statevector | None, shots: int, seed: int | None) -> Counts:
    """Measures every qubit of `shots` copies of a state, and counts what they were.

    `seed` is null, or what the random numbers start from: the same one gives the same counts. On
    success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
    """
    with runtime.use_handles((statevector, Statevector)) as (statevector_native,):
        shots_native = runtime.check_integer(shots, 0, 0xFFFF_FFFF_FFFF_FFFF, "shots")
        seed_native = runtime.copy_array(ctypes.c_uint64, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "seed") for value in runtime.check_array(runtime.list_optional(seed), "seed")])
        counts_native = ctypes.c_void_p()
        check(native.qrace_statevector_sample_counts(statevector_native, shots_native, seed_native, ctypes.byref(counts_native)))
        return Counts(counts_native.value)


def svg_options_new() -> SvgOptions:
    """Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
    its own size, for a light page.

    On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
    null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_svg_options_new(ctypes.byref(options_native)))
    return SvgOptions(options_native.value)


def svg_options_set_fold(options: SvgOptions | None, fold: int) -> None:
    """Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
    marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
    """
    with runtime.use_handles((options, SvgOptions)) as (options_native,):
        fold_native = runtime.check_integer(fold, -0x8000_0000, 0x7FFF_FFFF, "fold")
        check(native.qrace_svg_options_set_fold(options_native, fold_native))


def svg_options_set_scale(options: SvgOptions | None, scale: float) -> None:
    """Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
    that is not above 0, or is above 1000, is refused.
    """
    with runtime.use_handles((options, SvgOptions)) as (options_native,):
        scale_native = runtime.check_number(scale, "scale")
        check(native.qrace_svg_options_set_scale(options_native, scale_native))


def svg_options_set_theme(options: SvgOptions | None, theme: Theme) -> None:
    """Sets whether the drawing is for a light page or a dark one."""
    with runtime.use_handles((options, SvgOptions)) as (options_native,):
        theme_native = runtime.get_number(theme, Theme, "theme")
        check(native.qrace_svg_options_set_theme(options_native, theme_native))


def svg_options_set_width(options: SvgOptions | None, width: float) -> None:
    """Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
    below, as it does after the columns of the fold. A row has one column at least. A width that is
    not above 0, or is no finite number, is refused.
    """
    with runtime.use_handles((options, SvgOptions)) as (options_native,):
        width_native = runtime.check_number(width, "width")
        check(native.qrace_svg_options_set_width(options_native, width_native))


def target_copy(target: Target | None) -> Target:
    """Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
    on a thread while the other is used, or freed.

    On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
    """
    with runtime.use_handles((target, Target)) as (target_native,):
        copy_native = ctypes.c_void_p()
        check(native.qrace_target_copy(target_native, ctypes.byref(copy_native)))
        return Target(copy_native.value)


def target_from_device_config(text: str | None) -> Target:
    """Makes the device a device configuration of qrace-control describes, from the text of its JSON or
    YAML file. Qubits and couplings that are not calibrated are left out.

    On success `*target` is a handle to free with `qrace_target_free`; on failure it
    is null.
    """
    text_native = runtime.encode_text(text, "text")
    target_native = ctypes.c_void_p()
    check(native.qrace_target_from_device_config(text_native, ctypes.byref(target_native)))
    return Target(target_native.value)


def target_get_coupling(target: Target | None, index: int) -> Coupling:
    """Writes to `*coupling` the coupling at an index."""
    with runtime.use_handles((target, Target)) as (target_native,):
        index_native = runtime.check_integer(index, 0, 0xFFFF_FFFF_FFFF_FFFF, "index")
        coupling_native = native.QraceCoupling()
        check(native.qrace_target_get_coupling(target_native, index_native, ctypes.byref(coupling_native)))
        return structs.read_coupling(coupling_native)


def target_get_coupling_count(target: Target | None) -> int:
    """Writes to `*count` how many couplings the device has."""
    with runtime.use_handles((target, Target)) as (target_native,):
        count_native = ctypes.c_size_t()
        check(native.qrace_target_get_coupling_count(target_native, ctypes.byref(count_native)))
        return count_native.value


def target_get_qubits(target: Target | None) -> list[int]:
    """Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
    are. The array is the target's, and valid until the target is freed. On a failure neither is
    written.
    """
    with runtime.use_handles((target, Target)) as (target_native,):
        qubits_native = ctypes.POINTER(ctypes.c_size_t)()
        qubit_count_native = ctypes.c_size_t()
        check(native.qrace_target_get_qubits(target_native, ctypes.byref(qubits_native), ctypes.byref(qubit_count_native)))
        return runtime.read_array(qubits_native, qubit_count_native.value)


def target_new(num_qubits: int, couplings: Sequence[Coupling], basis_gates: Sequence[str | None]) -> Target:
    """Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
    has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.

    On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
    """
    num_qubits_native = runtime.check_integer(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, "num_qubits")
    couplings_native = runtime.copy_array(native.QraceCoupling, [structs.pack_coupling(value) for value in runtime.check_array(couplings, "couplings")])
    coupling_count_native = runtime.get_length("coupling_count", couplings)
    basis_gates_native = runtime.copy_array(ctypes.c_char_p, [runtime.encode_text(value, "basis_gates") for value in runtime.check_array(basis_gates, "basis_gates")])
    basis_gate_count_native = runtime.get_length("basis_gate_count", basis_gates)
    target_native = ctypes.c_void_p()
    check(native.qrace_target_new(num_qubits_native, couplings_native, coupling_count_native, basis_gates_native, basis_gate_count_native, ctypes.byref(target_native)))
    return Target(target_native.value)


def transpile(circuit: QuantumCircuit | None, target: Target | None, options: TranspileOptions | None) -> FittedCircuit:
    """Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
    with the gates of the device only, on qubits it couples.

    `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
    `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
    `QRACE_INVALID_INPUT`.
    """
    with runtime.use_handles((circuit, QuantumCircuit), (target, Target), (options, TranspileOptions)) as (circuit_native, target_native, options_native,):
        fitted_native = ctypes.c_void_p()
        check(native.qrace_transpile(circuit_native, target_native, options_native, ctypes.byref(fitted_native)))
        return FittedCircuit(fitted_native.value)


def transpile_options_new() -> TranspileOptions:
    """Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
    layout that is chosen, and a reset of the qubits it uses at its start.

    On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
    is null.
    """
    options_native = ctypes.c_void_p()
    check(native.qrace_transpile_options_new(ctypes.byref(options_native)))
    return TranspileOptions(options_native.value)


def transpile_options_set_initial_layout(options: TranspileOptions | None, qubits: Sequence[int]) -> None:
    """Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy."""
    with runtime.use_handles((options, TranspileOptions)) as (options_native,):
        qubits_native = runtime.copy_array(ctypes.c_size_t, [runtime.check_integer(value, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubits") for value in runtime.check_array(qubits, "qubits")])
        qubit_count_native = runtime.get_length("qubit_count", qubits)
        check(native.qrace_transpile_options_set_initial_layout(options_native, qubits_native, qubit_count_native))


def transpile_options_set_optimization_level(options: TranspileOptions | None, level: int) -> None:
    """Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
    level.
    """
    with runtime.use_handles((options, TranspileOptions)) as (options_native,):
        level_native = runtime.check_integer(level, 0, 0xFF, "level")
        check(native.qrace_transpile_options_set_optimization_level(options_native, level_native))


def transpile_options_set_should_reset_qubits(options: TranspileOptions | None, should_reset_qubits: bool) -> None:
    """Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
    them as its last one left them.
    """
    with runtime.use_handles((options, TranspileOptions)) as (options_native,):
        should_reset_qubits_native = runtime.check_flag(should_reset_qubits, "should_reset_qubits")
        check(native.qrace_transpile_options_set_should_reset_qubits(options_native, should_reset_qubits_native))
