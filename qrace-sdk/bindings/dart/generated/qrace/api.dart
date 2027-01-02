// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

import 'dart:ffi';

import '../../errors.dart' show makeLibraryError;
import 'enums.dart';
import 'handles.dart';
import 'structs.dart';
import 'native.dart' as native;
import 'runtime.dart';

export 'enums.dart';
export 'handles.dart';
export 'structs.dart';

/// The version of the library this was generated from.
const version = '2027.1.7';

void check(int status) {
  if (status == 0) {
    return;
  }
  throw makeLibraryError(
    Status.read(status),
    readText(native.lastErrorMessage()) ?? '',
    native.lastErrorLine(),
    native.lastErrorColumn(),
    null,
  );
}

String? takeText(Pointer<Char> text) {
  try {
    return readText(text);
  } finally {
    native.freeString(text);
  }
}

/// Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
/// inverse subtracts.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
/// qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
/// `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit adder(int numStateQubits) {
  return QuantumCircuit(runNow([], () => _adder(numStateQubits)));
}

int _adder(int numStateQubits) {
  final arena = Arena();
  try {
    final numStateQubitsNative = checkRange(numStateQubits, 0, maxSize, 'num_state_qubits');
    final circuitNative = arena<Pointer<Void>>();
    check(native.adder(numStateQubitsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Cancels a booking of the backend that has not started.
Future<void> backendCancelBooking(Backend? backend, String? bookingId) async {
  final backendAddress = getAddress(backend);
  return await runApart([backend], () => _backendCancelBooking(backendAddress, bookingId));
}

void _backendCancelBooking(int backendAddress, String? bookingId) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final bookingIdNative = arena.copyText(bookingId);
    check(native.backendCancelBooking(backendNative, bookingIdNative));
  } finally {
    arena.freeAll();
  }
}

/// Moves a booking of the backend that has not started to other times, in seconds since 1970, in
/// UTC. One that cannot be moved there stays as it is.
Future<void> backendChangeBooking(Backend? backend, String? bookingId, double startsAt, double endsAt) async {
  final backendAddress = getAddress(backend);
  return await runApart([backend], () => _backendChangeBooking(backendAddress, bookingId, startsAt, endsAt));
}

void _backendChangeBooking(int backendAddress, String? bookingId, double startsAt, double endsAt) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final bookingIdNative = arena.copyText(bookingId);
    final startsAtNative = startsAt;
    final endsAtNative = endsAt;
    check(native.backendChangeBooking(backendNative, bookingIdNative, startsAtNative, endsAtNative));
  } finally {
    arena.freeAll();
  }
}

/// Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
/// only the jobs of the token's user. The token must be for no project.
///
/// On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
/// failure it is null.
Future<String?> backendCreateBooking(Backend? backend, double startsAt, double endsAt) async {
  final backendAddress = getAddress(backend);
  return await runApart([backend], () => _backendCreateBooking(backendAddress, startsAt, endsAt));
}

String? _backendCreateBooking(int backendAddress, double startsAt, double endsAt) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final startsAtNative = startsAt;
    final endsAtNative = endsAt;
    final bookingIdNative = arena<Pointer<Char>>();
    check(native.backendCreateBooking(backendNative, startsAtNative, endsAtNative, bookingIdNative));
    return takeText(bookingIdNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
Future<BookingRules> backendGetBookingRules(Backend? backend) async {
  final backendAddress = getAddress(backend);
  return await runApart([backend], () => _backendGetBookingRules(backendAddress));
}

BookingRules _backendGetBookingRules(int backendAddress) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final rulesNative = arena<native.BookingRules>();
    check(native.backendGetBookingRules(backendNative, rulesNative));
    return BookingRules.read(rulesNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Asks the cloud for the bookings of the backend that have not ended, by when they start.
///
/// On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
Future<Bookings> backendGetBookings(Backend? backend) async {
  final backendAddress = getAddress(backend);
  return Bookings(await runApart([backend], () => _backendGetBookings(backendAddress)));
}

int _backendGetBookings(int backendAddress) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final bookingsNative = arena<Pointer<Void>>();
    check(native.backendGetBookings(backendNative, bookingsNative));
    return bookingsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*info` what the server said of the backend when it was asked for it.
BackendInfo backendGetInfo(Backend? backend) {
  final backendAddress = getAddress(backend);
  return runNow([backend], () => _backendGetInfo(backendAddress));
}

BackendInfo _backendGetInfo(int backendAddress) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final infoNative = arena<native.BackendInfo>();
    check(native.backendGetInfo(backendNative, infoNative));
    return BackendInfo.read(infoNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Asks the cloud for those bookings of the backend that are the token's user's own and have not
/// ended, by when they start.
///
/// On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
Future<Bookings> backendGetMyBookings(Backend? backend) async {
  final backendAddress = getAddress(backend);
  return Bookings(await runApart([backend], () => _backendGetMyBookings(backendAddress)));
}

int _backendGetMyBookings(int backendAddress) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final bookingsNative = arena<Pointer<Void>>();
    check(native.backendGetMyBookings(backendNative, bookingsNative));
    return bookingsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the server for the gates of the backend and the qubits it couples, as its latest
/// calibration has them: what to transpile a circuit to before it is run.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
Future<Target> backendGetTarget(Backend? backend) async {
  final backendAddress = getAddress(backend);
  return Target(await runApart([backend], () => _backendGetTarget(backendAddress)));
}

int _backendGetTarget(int backendAddress) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final targetNative = arena<Pointer<Void>>();
    check(native.backendGetTarget(backendNative, targetNative));
    return targetNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
/// default ones.
///
/// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
/// not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
///
/// On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
Future<Job> backendRun(Backend? backend, Circuits? circuits, RunOptions? options) async {
  final backendAddress = getAddress(backend);
  final circuitsAddress = getAddress(circuits);
  final optionsAddress = getAddress(options);
  return Job(await runApart([backend, circuits, options], () => _backendRun(backendAddress, circuitsAddress, optionsAddress)));
}

int _backendRun(int backendAddress, int circuitsAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final backendNative = Pointer<Void>.fromAddress(backendAddress);
    final circuitsNative = Pointer<Void>.fromAddress(circuitsAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final jobNative = arena<Pointer<Void>>();
    check(native.backendRun(backendNative, circuitsNative, optionsNative, jobNative));
    return jobNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives the backend at `index`, from 0, as a handle of its own.
///
/// On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
Backend backendsGetBackend(Backends? backends, int index_) {
  final backendsAddress = getAddress(backends);
  return Backend(runNow([backends], () => _backendsGetBackend(backendsAddress, index_)));
}

int _backendsGetBackend(int backendsAddress, int index_) {
  final arena = Arena();
  try {
    final backendsNative = Pointer<Void>.fromAddress(backendsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final backendNative = arena<Pointer<Void>>();
    check(native.backendsGetBackend(backendsNative, indexNative, backendNative));
    return backendNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many backends there are.
int backendsGetCount(Backends? backends) {
  final backendsAddress = getAddress(backends);
  return runNow([backends], () => _backendsGetCount(backendsAddress));
}

int _backendsGetCount(int backendsAddress) {
  final arena = Arena();
  try {
    final backendsNative = Pointer<Void>.fromAddress(backendsAddress);
    final countNative = arena<Size>();
    check(native.backendsGetCount(backendsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*booking` the booking at `index`, from 0.
Booking bookingsGetBooking(Bookings? bookings, int index_) {
  final bookingsAddress = getAddress(bookings);
  return runNow([bookings], () => _bookingsGetBooking(bookingsAddress, index_));
}

Booking _bookingsGetBooking(int bookingsAddress, int index_) {
  final arena = Arena();
  try {
    final bookingsNative = Pointer<Void>.fromAddress(bookingsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final bookingNative = arena<native.Booking>();
    check(native.bookingsGetBooking(bookingsNative, indexNative, bookingNative));
    return Booking.read(bookingNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many bookings there are.
int bookingsGetCount(Bookings? bookings) {
  final bookingsAddress = getAddress(bookings);
  return runNow([bookings], () => _bookingsGetCount(bookingsAddress));
}

int _bookingsGetCount(int bookingsAddress) {
  final arena = Arena();
  try {
    final bookingsNative = Pointer<Void>.fromAddress(bookingsAddress);
    final countNative = arena<Size>();
    check(native.bookingsGetCount(bookingsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Adds a copy of a circuit to the end of the list.
void circuitsAdd(Circuits? circuits, QuantumCircuit? circuit) {
  final circuitsAddress = getAddress(circuits);
  final circuitAddress = getAddress(circuit);
  return runNow([circuits, circuit], () => _circuitsAdd(circuitsAddress, circuitAddress));
}

void _circuitsAdd(int circuitsAddress, int circuitAddress) {
  final circuitsNative = Pointer<Void>.fromAddress(circuitsAddress);
  final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
  check(native.circuitsAdd(circuitsNative, circuitNative));
}

/// Makes a list of circuits, empty, to be sent as one job.
///
/// On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
Circuits circuitsNew() {
  return Circuits(runNow([], () => _circuitsNew()));
}

int _circuitsNew() {
  final arena = Arena();
  try {
    final circuitsNative = arena<Pointer<Void>>();
    check(native.circuitsNew(circuitsNative));
    return circuitsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
/// becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
/// lacks and the program uses.
///
/// On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
/// program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
/// gate `QRACE_UNSUPPORTED`.
String? convertQasm2(String? qasm) {
  return runNow([], () => _convertQasm2(qasm));
}

String? _convertQasm2(String? qasm) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final convertedNative = arena<Pointer<Char>>();
    check(native.convertQasm2(qasmNative, convertedNative));
    return takeText(convertedNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
/// `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
/// and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
Counts countsFromList(List<String?> keys, List<int> values) {
  return Counts(runNow([], () => _countsFromList(keys, values)));
}

int _countsFromList(List<String?> keys, List<int> values) {
  final arena = Arena();
  try {
    final keysNative = arena.copyTexts(keys);
    final keyCountNative = getLength('key_count', [keys.length]);
    final valuesNative = arena.copyUint64s(values);
    final valueCountNative = getLength('value_count', [values.length]);
    final countsNative = arena<Pointer<Void>>();
    check(native.countsFromList(keysNative, keyCountNative, valuesNative, valueCountNative, countsNative));
    return countsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
/// as text: `00` before `01`.
Count countsGet(Counts? counts, int index_) {
  final countsAddress = getAddress(counts);
  return runNow([counts], () => _countsGet(countsAddress, index_));
}

Count _countsGet(int countsAddress, int index_) {
  final arena = Arena();
  try {
    final countsNative = Pointer<Void>.fromAddress(countsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final entryNative = arena<native.Count>();
    check(native.countsGet(countsNative, indexNative, entryNative));
    return Count.read(entryNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many keys the counts have: how many values of the bits were
/// measured, or how many operations of different names a circuit has.
int countsGetCount(Counts? counts) {
  final countsAddress = getAddress(counts);
  return runNow([counts], () => _countsGetCount(countsAddress));
}

int _countsGetCount(int countsAddress) {
  final arena = Arena();
  try {
    final countsNative = Pointer<Void>.fromAddress(countsAddress);
    final countNative = arena<Size>();
    check(native.countsGetCount(countsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
/// a register of bits. Each line ends with a line break.
///
/// `options` is null, or how to draw it. On success `*drawing` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
/// with both its sides.
String? draw(QuantumCircuit? circuit, DrawOptions? options) {
  final circuitAddress = getAddress(circuit);
  final optionsAddress = getAddress(options);
  return runNow([circuit, options], () => _draw(circuitAddress, optionsAddress));
}

String? _draw(int circuitAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final drawingNative = arena<Pointer<Char>>();
    check(native.draw(circuitNative, optionsNative, drawingNative));
    return takeText(drawingNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
/// run side by side, in the colour that the name of the run has above the chart.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null.
String? drawHistogramOfRunsSvg(HistogramRuns? runs, HistogramOptions? options) {
  final runsAddress = getAddress(runs);
  final optionsAddress = getAddress(options);
  return runNow([runs, options], () => _drawHistogramOfRunsSvg(runsAddress, optionsAddress));
}

String? _drawHistogramOfRunsSvg(int runsAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final runsNative = Pointer<Void>.fromAddress(runsAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final svgNative = arena<Pointer<Char>>();
    check(native.drawHistogramOfRunsSvg(runsNative, optionsNative, svgNative));
    return takeText(svgNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
/// high as its count. It is one `<svg>` element that needs no other file.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null.
String? drawHistogramSvg(Counts? counts, HistogramOptions? options) {
  final countsAddress = getAddress(counts);
  final optionsAddress = getAddress(options);
  return runNow([counts, options], () => _drawHistogramSvg(countsAddress, optionsAddress));
}

String? _drawHistogramSvg(int countsAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final countsNative = Pointer<Void>.fromAddress(countsAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final svgNative = arena<Pointer<Char>>();
    check(native.drawHistogramSvg(countsNative, optionsNative, svgNative));
    return takeText(svgNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
/// has in it. It uses the package quantikz, of version 1 or later.
///
/// `options` is null, or how to draw it. On success `*latex` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
/// sides.
String? drawLatex(QuantumCircuit? circuit, LatexOptions? options) {
  final circuitAddress = getAddress(circuit);
  final optionsAddress = getAddress(options);
  return runNow([circuit, options], () => _drawLatex(circuitAddress, optionsAddress));
}

String? _drawLatex(int circuitAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final latexNative = arena<Pointer<Char>>();
    check(native.drawLatex(circuitNative, optionsNative, latexNative));
    return takeText(latexNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
///
/// On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
/// null.
DrawOptions drawOptionsNew() {
  return DrawOptions(runNow([], () => _drawOptionsNew()));
}

int _drawOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.drawOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
/// `«`. A `fold` of -1 is for lines as long as the circuit.
void drawOptionsSetFold(DrawOptions? options, int fold) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _drawOptionsSetFold(optionsAddress, fold));
}

void _drawOptionsSetFold(int optionsAddress, int fold) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final foldNative = checkRange(fold, -0x80000000, 0x7FFFFFFF, 'fold');
  check(native.drawOptionsSetFold(optionsNative, foldNative));
}

/// Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
/// other file, with in each column what `qrace_draw` has in it.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
/// with both its sides.
String? drawSvg(QuantumCircuit? circuit, SvgOptions? options) {
  final circuitAddress = getAddress(circuit);
  final optionsAddress = getAddress(options);
  return runNow([circuit, options], () => _drawSvg(circuitAddress, optionsAddress));
}

String? _drawSvg(int circuitAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final svgNative = arena<Pointer<Char>>();
    check(native.drawSvg(circuitNative, optionsNative, svgNative));
    return takeText(svgNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
/// of `ry`: `2 * (reps + 1)` parameters for each qubit.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit efficientSu2(int numQubits, Entanglement entanglement, int reps) {
  return QuantumCircuit(runNow([], () => _efficientSu2(numQubits, entanglement, reps)));
}

int _efficientSu2(int numQubits, Entanglement entanglement, int reps) {
  final arena = Arena();
  try {
    final numQubitsNative = checkRange(numQubits, 0, maxSize, 'num_qubits');
    final entanglementNative = entanglement.value;
    final repsNative = checkRange(reps, 0, maxSize, 'reps');
    final circuitNative = arena<Pointer<Void>>();
    check(native.efficientSu2(numQubitsNative, entanglementNative, repsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
/// noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
/// they are many.
///
/// `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
/// what it leaves is then the state after that. The observable is on every qubit of the circuit.
Future<double> estimateExpectationValue(
  QuantumCircuit? circuit,
  SparsePauliOp? observable,
  SimulationOptions? options,
) async {
  final circuitAddress = getAddress(circuit);
  final observableAddress = getAddress(observable);
  final optionsAddress = getAddress(options);
  return await runApart([circuit, observable, options], () => _estimateExpectationValue(circuitAddress, observableAddress, optionsAddress));
}

double _estimateExpectationValue(int circuitAddress, int observableAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final valueNative = arena<Double>();
    check(native.estimateExpectationValue(circuitNative, observableNative, optionsNative, valueNative));
    return valueNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null. It may outlive the fitted circuit.
QuantumCircuit fittedCircuitGetCircuit(FittedCircuit? fitted) {
  final fittedAddress = getAddress(fitted);
  return QuantumCircuit(runNow([fitted], () => _fittedCircuitGetCircuit(fittedAddress)));
}

int _fittedCircuitGetCircuit(int fittedAddress) {
  final arena = Arena();
  try {
    final fittedNative = Pointer<Void>.fromAddress(fittedAddress);
    final circuitNative = arena<Pointer<Void>>();
    check(native.fittedCircuitGetCircuit(fittedNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
/// and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
/// is freed. On a failure neither is written.
List<int> fittedCircuitGetFinalLayout(FittedCircuit? fitted) {
  final fittedAddress = getAddress(fitted);
  return runNow([fitted], () => _fittedCircuitGetFinalLayout(fittedAddress));
}

List<int> _fittedCircuitGetFinalLayout(int fittedAddress) {
  final arena = Arena();
  try {
    final fittedNative = Pointer<Void>.fromAddress(fittedAddress);
    final qubitsNative = arena<Pointer<Size>>();
    final qubitCountNative = arena<Size>();
    check(native.fittedCircuitGetFinalLayout(fittedNative, qubitsNative, qubitCountNative));
    return readArray(qubitsNative.value, qubitCountNative.value, (index) => qubitsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
/// `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
/// freed. On a failure neither is written.
List<int> fittedCircuitGetInitialLayout(FittedCircuit? fitted) {
  final fittedAddress = getAddress(fitted);
  return runNow([fitted], () => _fittedCircuitGetInitialLayout(fittedAddress));
}

List<int> _fittedCircuitGetInitialLayout(int fittedAddress) {
  final arena = Arena();
  try {
    final fittedNative = Pointer<Void>.fromAddress(fittedAddress);
    final qubitsNative = arena<Pointer<Size>>();
    final qubitCountNative = arena<Size>();
    check(native.fittedCircuitGetInitialLayout(fittedNative, qubitsNative, qubitCountNative));
    return readArray(qubitsNative.value, qubitCountNative.value, (index) => qubitsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
/// indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
/// OpenQASM 3.
///
/// On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
String? formatQasm(String? qasm) {
  return runNow([], () => _formatQasm(qasm));
}

String? _formatQasm(String? qasm) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final formattedNative = arena<Pointer<Char>>();
    check(native.formatQasm(qasmNative, formattedNative));
    return takeText(formattedNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
/// counts them under. The circuit is the one that ran: that of a fitted circuit.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
/// that is measured into and has no values, or not as many as the others, is
/// `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
/// measures is `QRACE_UNSUPPORTED`.
Counts getCountsOfShots(QuantumCircuit? circuit, MeasuredBits? measured) {
  final circuitAddress = getAddress(circuit);
  final measuredAddress = getAddress(measured);
  return Counts(runNow([circuit, measured], () => _getCountsOfShots(circuitAddress, measuredAddress)));
}

int _getCountsOfShots(int circuitAddress, int measuredAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final measuredNative = Pointer<Void>.fromAddress(measuredAddress);
    final countsNative = arena<Pointer<Void>>();
    check(native.getCountsOfShots(circuitNative, measuredNative, countsNative));
    return countsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
/// mean over many shots, exactly.
///
/// The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
/// and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
Future<double> getExpectationValue(QuantumCircuit? circuit, SparsePauliOp? observable) async {
  final circuitAddress = getAddress(circuit);
  final observableAddress = getAddress(observable);
  return await runApart([circuit, observable], () => _getExpectationValue(circuitAddress, observableAddress));
}

double _getExpectationValue(int circuitAddress, int observableAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final valueNative = arena<Double>();
    check(native.getExpectationValue(circuitNative, observableNative, valueNative));
    return valueNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*value` the mean of an observable over the shots that were counted.
///
/// The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
/// its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
/// the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
double getExpectationValueOfCounts(Counts? counts, SparsePauliOp? observable) {
  final countsAddress = getAddress(counts);
  final observableAddress = getAddress(observable);
  return runNow([counts, observable], () => _getExpectationValueOfCounts(countsAddress, observableAddress));
}

double _getExpectationValueOfCounts(int countsAddress, int observableAddress) {
  final arena = Arena();
  try {
    final countsNative = Pointer<Void>.fromAddress(countsAddress);
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final valueNative = arena<Double>();
    check(native.getExpectationValueOfCounts(countsNative, observableNative, valueNative));
    return valueNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Works out how fast the value of an observable that a circuit is expected to measure grows with
/// each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
/// parameter is given one.
///
/// The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
/// parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
/// the number of its parameters. On success `*gradient` is a handle to free with
/// `qrace_gradient_free`; on failure it is null.
Future<Gradient> getGradient(
  QuantumCircuit? circuit,
  List<String?> names,
  List<double> values,
  SparsePauliOp? observable,
) async {
  final circuitAddress = getAddress(circuit);
  final observableAddress = getAddress(observable);
  return Gradient(await runApart([circuit, observable], () => _getGradient(circuitAddress, names, values, observableAddress)));
}

int _getGradient(int circuitAddress, List<String?> names, List<double> values, int observableAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final namesNative = arena.copyTexts(names);
    final nameCountNative = getLength('name_count', [names.length]);
    final valuesNative = arena.copyDoubles(values);
    final valueCountNative = getLength('value_count', [values.length]);
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final gradientNative = arena<Pointer<Void>>();
    check(native.getGradient(circuitNative, namesNative, nameCountNative, valuesNative, valueCountNative, observableNative, gradientNative));
    return gradientNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
/// null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
/// state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
Future<Statevector> getStatevector(QuantumCircuit? circuit) async {
  final circuitAddress = getAddress(circuit);
  return Statevector(await runApart([circuit], () => _getStatevector(circuitAddress)));
}

int _getStatevector(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final statevectorNative = arena<Pointer<Void>>();
    check(native.getStatevector(circuitNative, statevectorNative));
    return statevectorNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// The version of the library that is loaded, as `2027.1.7`. It may be another than the one a
/// program was compiled with.
///
/// On success `*version` is text to free with `qrace_free_string`; on failure it is null.
String? getVersion() {
  return runNow([], () => _getVersion());
}

String? _getVersion() {
  final arena = Arena();
  try {
    final versionNative = arena<Pointer<Char>>();
    check(native.getVersion(versionNative));
    return takeText(versionNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
/// `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
/// freed. On a failure neither is written.
List<double> gradientGetValues(Gradient? gradient) {
  final gradientAddress = getAddress(gradient);
  return runNow([gradient], () => _gradientGetValues(gradientAddress));
}

List<double> _gradientGetValues(int gradientAddress) {
  final arena = Arena();
  try {
    final gradientNative = Pointer<Void>.fromAddress(gradientAddress);
    final valuesNative = arena<Pointer<Double>>();
    final valueCountNative = arena<Size>();
    check(native.gradientGetValues(gradientNative, valuesNative, valueCountNative));
    return readArray(valuesNative.value, valueCountNative.value, (index) => valuesNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Makes one step of a search: `oracle`, and then what turns the state about the one the search
/// starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
/// it is null.
///
/// The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
/// says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit groverOperator(QuantumCircuit? oracle, QuantumCircuit? statePreparation) {
  final oracleAddress = getAddress(oracle);
  final statePreparationAddress = getAddress(statePreparation);
  return QuantumCircuit(runNow([oracle, statePreparation], () => _groverOperator(oracleAddress, statePreparationAddress)));
}

int _groverOperator(int oracleAddress, int statePreparationAddress) {
  final arena = Arena();
  try {
    final oracleNative = Pointer<Void>.fromAddress(oracleAddress);
    final statePreparationNative = Pointer<Void>.fromAddress(statePreparationAddress);
    final circuitNative = arena<Pointer<Void>>();
    check(native.groverOperator(oracleNative, statePreparationNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that turns the sign of the amplitude of each marked value, and of no
/// other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
/// 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit groverOracle(List<String?> markedStates) {
  return QuantumCircuit(runNow([], () => _groverOracle(markedStates)));
}

int _groverOracle(List<String?> markedStates) {
  final arena = Arena();
  try {
    final markedStatesNative = arena.copyTexts(markedStates);
    final markedStateCountNative = getLength('marked_state_count', [markedStates.length]);
    final circuitNative = arena<Pointer<Void>>();
    check(native.groverOracle(markedStatesNative, markedStateCountNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the options a histogram has unless told otherwise: its own size, for a light page.
///
/// On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
/// is null.
HistogramOptions histogramOptionsNew() {
  return HistogramOptions(runNow([], () => _histogramOptionsNew()));
}

int _histogramOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.histogramOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
/// is not above 0, or is above 1000, is refused.
void histogramOptionsSetScale(HistogramOptions? options, double scale) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _histogramOptionsSetScale(optionsAddress, scale));
}

void _histogramOptionsSetScale(int optionsAddress, double scale) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final scaleNative = scale;
  check(native.histogramOptionsSetScale(optionsNative, scaleNative));
}

/// Sets whether a bar is as high as the part of the shots that had its key, and not as their
/// count.
void histogramOptionsSetShouldShowProbabilities(HistogramOptions? options, bool shouldShowProbabilities) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _histogramOptionsSetShouldShowProbabilities(optionsAddress, shouldShowProbabilities));
}

void _histogramOptionsSetShouldShowProbabilities(int optionsAddress, bool shouldShowProbabilities) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final shouldShowProbabilitiesNative = shouldShowProbabilities;
  check(native.histogramOptionsSetShouldShowProbabilities(optionsNative, shouldShowProbabilitiesNative));
}

/// Sets whether the chart is for a light page or a dark one.
void histogramOptionsSetTheme(HistogramOptions? options, Theme theme) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _histogramOptionsSetTheme(optionsAddress, theme));
}

void _histogramOptionsSetTheme(int optionsAddress, Theme theme) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final themeNative = theme.value;
  check(native.histogramOptionsSetTheme(optionsNative, themeNative));
}

/// Adds a copy of what a run counted to the end of the list, with the name it has in the chart.
void histogramRunsAdd(HistogramRuns? runs, String? name, Counts? counts) {
  final runsAddress = getAddress(runs);
  final countsAddress = getAddress(counts);
  return runNow([runs, counts], () => _histogramRunsAdd(runsAddress, name, countsAddress));
}

void _histogramRunsAdd(int runsAddress, String? name, int countsAddress) {
  final arena = Arena();
  try {
    final runsNative = Pointer<Void>.fromAddress(runsAddress);
    final nameNative = arena.copyText(name);
    final countsNative = Pointer<Void>.fromAddress(countsAddress);
    check(native.histogramRunsAdd(runsNative, nameNative, countsNative));
  } finally {
    arena.freeAll();
  }
}

/// Makes a list of runs, empty, to be drawn in one chart.
///
/// On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
HistogramRuns histogramRunsNew() {
  return HistogramRuns(runNow([], () => _histogramRunsNew()));
}

int _histogramRunsNew() {
  final arena = Arena();
  try {
    final runsNative = arena<Pointer<Void>>();
    check(native.histogramRunsNew(runsNative));
    return runsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
/// many there are. Those an `if_else` reads come before them, and one may come twice.
///
/// The array is the instructions', valid until they are freed.
List<int> instructionsGetClbits(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetClbits(instructionsAddress, index_));
}

List<int> _instructionsGetClbits(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final clbitsNative = arena<Pointer<Size>>();
    final clbitCountNative = arena<Size>();
    check(native.instructionsGetClbits(instructionsNative, indexNative, clbitsNative, clbitCountNative));
    return readArray(clbitsNative.value, clbitCountNative.value, (index) => clbitsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
/// how many there are: none for any other instruction.
///
/// The array is the instructions', valid until they are freed.
List<int> instructionsGetConditionClbits(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetConditionClbits(instructionsAddress, index_));
}

List<int> _instructionsGetConditionClbits(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final clbitsNative = arena<Pointer<Size>>();
    final clbitCountNative = arena<Size>();
    check(native.instructionsGetConditionClbits(instructionsNative, indexNative, clbitsNative, clbitCountNative));
    return readArray(clbitsNative.value, clbitCountNative.value, (index) => clbitsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
/// `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
/// number. For any other number the `else` is done.
///
/// The array is the instructions', valid until they are freed.
List<int> instructionsGetConditionValues(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetConditionValues(instructionsAddress, index_));
}

List<int> _instructionsGetConditionValues(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final valuesNative = arena<Pointer<Uint64>>();
    final valueCountNative = arena<Size>();
    check(native.instructionsGetConditionValues(instructionsNative, indexNative, valuesNative, valueCountNative));
    return readArray(valuesNative.value, valueCountNative.value, (index) => valuesNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many instructions there are.
int instructionsGetCount(Instructions? instructions) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetCount(instructionsAddress));
}

int _instructionsGetCount(int instructionsAddress) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final countNative = arena<Size>();
    check(native.instructionsGetCount(instructionsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
/// without an `else`, or for one that is no `if_else`.
///
/// On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
/// is null.
Instructions instructionsGetElseBlock(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return Instructions(runNow([instructions], () => _instructionsGetElseBlock(instructionsAddress, index_)));
}

int _instructionsGetElseBlock(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final blockNative = arena<Pointer<Void>>();
    check(native.instructionsGetElseBlock(instructionsNative, indexNative, blockNative));
    return blockNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
/// no `if_else`.
///
/// On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
/// is null.
Instructions instructionsGetIfBlock(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return Instructions(runNow([instructions], () => _instructionsGetIfBlock(instructionsAddress, index_)));
}

int _instructionsGetIfBlock(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final blockNative = arena<Pointer<Void>>();
    check(native.instructionsGetIfBlock(instructionsNative, indexNative, blockNative));
    return blockNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
/// `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
///
/// It is zero-terminated text the instructions own, valid until they are freed.
String? instructionsGetName(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetName(instructionsAddress, index_));
}

String? _instructionsGetName(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final nameNative = arena<Pointer<Char>>();
    check(native.instructionsGetName(instructionsNative, indexNative, nameNative));
    return readText(nameNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
/// there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
/// `set_bit` gives a bit.
///
/// The array is the instructions', valid until they are freed.
List<double> instructionsGetParams(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetParams(instructionsAddress, index_));
}

List<double> _instructionsGetParams(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final paramsNative = arena<Pointer<Double>>();
    final paramCountNative = arena<Size>();
    check(native.instructionsGetParams(instructionsNative, indexNative, paramsNative, paramCountNative));
    return readArray(paramsNative.value, paramCountNative.value, (index) => paramsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
/// many there are. The controls of a gate come first, and one of an `if_else` may come twice.
///
/// The array is the instructions', valid until they are freed.
List<int> instructionsGetQubits(Instructions? instructions, int index_) {
  final instructionsAddress = getAddress(instructions);
  return runNow([instructions], () => _instructionsGetQubits(instructionsAddress, index_));
}

List<int> _instructionsGetQubits(int instructionsAddress, int index_) {
  final arena = Arena();
  try {
    final instructionsNative = Pointer<Void>.fromAddress(instructionsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final qubitsNative = arena<Pointer<Size>>();
    final qubitCountNative = arena<Size>();
    check(native.instructionsGetQubits(instructionsNative, indexNative, qubitsNative, qubitCountNative));
    return readArray(qubitsNative.value, qubitCountNative.value, (index) => qubitsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Asks the backend to cancel the job.
Future<void> jobCancel(Job? job) async {
  final jobAddress = getAddress(job);
  return await runApart([job], () => _jobCancel(jobAddress));
}

void _jobCancel(int jobAddress) {
  final jobNative = Pointer<Void>.fromAddress(jobAddress);
  check(native.jobCancel(jobNative));
}

/// Writes to `*info` how the job was measured.
JobDataInfo jobDataGetInfo(JobData? data) {
  final dataAddress = getAddress(data);
  return runNow([data], () => _jobDataGetInfo(dataAddress));
}

JobDataInfo _jobDataGetInfo(int dataAddress) {
  final arena = Arena();
  try {
    final dataNative = Pointer<Void>.fromAddress(dataAddress);
    final infoNative = arena<native.JobDataInfo>();
    check(native.jobDataGetInfo(dataNative, infoNative));
    return JobDataInfo.read(infoNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
/// circuit come first, in the order they were made.
Measurement jobDataGetMeasurement(JobData? data, int index_) {
  final dataAddress = getAddress(data);
  return runNow([data], () => _jobDataGetMeasurement(dataAddress, index_));
}

Measurement _jobDataGetMeasurement(int dataAddress, int index_) {
  final arena = Arena();
  try {
    final dataNative = Pointer<Void>.fromAddress(dataAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final measurementNative = arena<native.Measurement>();
    check(native.jobDataGetMeasurement(dataNative, indexNative, measurementNative));
    return Measurement.read(measurementNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
/// at `QRACE_MEAS_RAW`, the signal at each nanosecond.
///
/// `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
/// the data are freed.
List<Complex> jobDataGetPoints(JobData? data, int index_) {
  final dataAddress = getAddress(data);
  return runNow([data], () => _jobDataGetPoints(dataAddress, index_));
}

List<Complex> _jobDataGetPoints(int dataAddress, int index_) {
  final arena = Arena();
  try {
    final dataNative = Pointer<Void>.fromAddress(dataAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final pointsNative = arena<Pointer<native.Complex>>();
    final pointCountNative = arena<Size>();
    check(native.jobDataGetPoints(dataNative, indexNative, pointsNative, pointCountNative));
    return readArray(pointsNative.value, pointCountNative.value, (index) => Complex.read((pointsNative.value + index).ref));
  } finally {
    arena.freeAll();
  }
}

/// Reads a file that `qrace_job_save_data` wrote.
///
/// On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
Future<JobData> jobDataRead(String? path) async {
  return JobData(await runApart([], () => _jobDataRead(path)));
}

int _jobDataRead(String? path) {
  final arena = Arena();
  try {
    final pathNative = arena.copyText(path);
    final dataNative = arena<Pointer<Void>>();
    check(native.jobDataRead(pathNative, dataNative));
    return dataNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
/// the points that the bits were worked out from.
///
/// On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
Future<JobData> jobGetData(Job? job) async {
  final jobAddress = getAddress(job);
  return JobData(await runApart([job], () => _jobGetData(jobAddress)));
}

int _jobGetData(int jobAddress) {
  final arena = Arena();
  try {
    final jobNative = Pointer<Void>.fromAddress(jobAddress);
    final dataNative = arena<Pointer<Void>>();
    check(native.jobGetData(jobNative, dataNative));
    return dataNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
///
/// It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
String? jobGetId(Job? job) {
  final jobAddress = getAddress(job);
  return runNow([job], () => _jobGetId(jobAddress));
}

String? _jobGetId(int jobAddress) {
  final arena = Arena();
  try {
    final jobNative = Pointer<Void>.fromAddress(jobAddress);
    final jobIdNative = arena<Pointer<Char>>();
    check(native.jobGetId(jobNative, jobIdNative));
    return readText(jobIdNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Waits until the job has ended, and gives what its circuits measured. A job that failed or was
/// cancelled is refused with the reason.
///
/// On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
Future<JobResult> jobGetResult(Job? job) async {
  final jobAddress = getAddress(job);
  return JobResult(await runApart([job], () => _jobGetResult(jobAddress)));
}

int _jobGetResult(int jobAddress) {
  final arena = Arena();
  try {
    final jobNative = Pointer<Void>.fromAddress(jobAddress);
    final resultNative = arena<Pointer<Void>>();
    check(native.jobGetResult(jobNative, resultNative));
    return resultNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the server how far the job is, and writes it to `*job_status`.
Future<JobStatus> jobGetStatus(Job? job) async {
  final jobAddress = getAddress(job);
  return await runApart([job], () => _jobGetStatus(jobAddress));
}

JobStatus _jobGetStatus(int jobAddress) {
  final arena = Arena();
  try {
    final jobNative = Pointer<Void>.fromAddress(jobAddress);
    final jobStatusNative = arena<Int32>();
    check(native.jobGetStatus(jobNative, jobStatusNative));
    return JobStatus.read(jobStatusNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many circuits the job had.
int jobResultGetCircuitCount(JobResult? result) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _jobResultGetCircuitCount(resultAddress));
}

int _jobResultGetCircuitCount(int resultAddress) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final countNative = arena<Size>();
    check(native.jobResultGetCircuitCount(resultNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
/// counts at `QRACE_MEAS_CLASSIFIED` only.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
Counts jobResultGetCounts(JobResult? result, int index_) {
  final resultAddress = getAddress(result);
  return Counts(runNow([result], () => _jobResultGetCounts(resultAddress, index_)));
}

int _jobResultGetCounts(int resultAddress, int index_) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final countsNative = arena<Pointer<Void>>();
    check(native.jobResultGetCounts(resultNative, indexNative, countsNative));
    return countsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*meas_level` how far the backend worked out what it measured.
MeasLevel jobResultGetMeasLevel(JobResult? result) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _jobResultGetMeasLevel(resultAddress));
}

MeasLevel _jobResultGetMeasLevel(int resultAddress) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final measLevelNative = arena<Int32>();
    check(native.jobResultGetMeasLevel(resultNative, measLevelNative));
    return MeasLevel.read(measLevelNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
/// measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
int jobResultGetMeasuredBitCount(JobResult? result, int index_) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _jobResultGetMeasuredBitCount(resultAddress, index_));
}

int _jobResultGetMeasuredBitCount(int resultAddress, int index_) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final countNative = arena<Size>();
    check(native.jobResultGetMeasuredBitCount(resultNative, indexNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
/// for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
///
/// On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
String? jobResultGetMemory(JobResult? result, int index_) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _jobResultGetMemory(resultAddress, index_));
}

String? _jobResultGetMemory(int resultAddress, int index_) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final memoryNative = arena<Pointer<Char>>();
    check(native.jobResultGetMemory(resultNative, indexNative, memoryNative));
    return takeText(memoryNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
/// at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
/// signal at each nanosecond.
///
/// `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
/// until the result is freed.
List<Complex> jobResultGetPoints(JobResult? result, int index_, int measuredBit) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _jobResultGetPoints(resultAddress, index_, measuredBit));
}

List<Complex> _jobResultGetPoints(int resultAddress, int index_, int measuredBit) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final measuredBitNative = checkRange(measuredBit, 0, maxSize, 'measured_bit');
    final pointsNative = arena<Pointer<native.Complex>>();
    final pointCountNative = arena<Size>();
    check(native.jobResultGetPoints(resultNative, indexNative, measuredBitNative, pointsNative, pointCountNative));
    return readArray(pointsNative.value, pointCountNative.value, (index) => Complex.read((pointsNative.value + index).ref));
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*shots` how many times each circuit was run.
int jobResultGetShots(JobResult? result) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _jobResultGetShots(resultAddress));
}

int _jobResultGetShots(int resultAddress) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final shotsNative = arena<Uint64>();
    check(native.jobResultGetShots(resultNative, shotsNative));
    return shotsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Waits until the job has ended, and saves the file of all that it measured, over any file at
/// `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
Future<void> jobSaveData(Job? job, String? path) async {
  final jobAddress = getAddress(job);
  return await runApart([job], () => _jobSaveData(jobAddress, path));
}

void _jobSaveData(int jobAddress, String? path) {
  final arena = Arena();
  try {
    final jobNative = Pointer<Void>.fromAddress(jobAddress);
    final pathNative = arena.copyText(path);
    check(native.jobSaveData(jobNative, pathNative));
  } finally {
    arena.freeAll();
  }
}

/// Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
/// is then. A job that has not ended is no failure: it may be waited for again.
Future<JobStatus> jobWait(Job? job, double timeout) async {
  final jobAddress = getAddress(job);
  return await runApart([job], () => _jobWait(jobAddress, timeout));
}

JobStatus _jobWait(int jobAddress, double timeout) {
  final arena = Arena();
  try {
    final jobNative = Pointer<Void>.fromAddress(jobAddress);
    final timeoutNative = timeout;
    final jobStatusNative = arena<Int32>();
    check(native.jobWait(jobNative, timeoutNative, jobStatusNative));
    return JobStatus.read(jobStatusNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
///
/// On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
/// null.
LatexOptions latexOptionsNew() {
  return LatexOptions(runNow([], () => _latexOptionsNew()));
}

int _latexOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.latexOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
/// marked with `…`. A `fold` of -1 is for one row as long as the circuit.
void latexOptionsSetFold(LatexOptions? options, int fold) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _latexOptionsSetFold(optionsAddress, fold));
}

void _latexOptionsSetFold(int optionsAddress, int fold) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final foldNative = checkRange(fold, -0x80000000, 0x7FFFFFFF, 'fold');
  check(native.latexOptionsSetFold(optionsNative, foldNative));
}

/// Makes measured bits with no bit in them.
///
/// On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
/// is null.
MeasuredBits measuredBitsNew() {
  return MeasuredBits(runNow([], () => _measuredBitsNew()));
}

int _measuredBitsNew() {
  final arena = Arena();
  try {
    final measuredNative = arena<Pointer<Void>>();
    check(native.measuredBitsNew(measuredNative));
    return measuredNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
/// it, shot by shot, as qrace-control gives it. The bits take a copy.
void measuredBitsSet(MeasuredBits? measured, String? name, List<double> values) {
  final measuredAddress = getAddress(measured);
  return runNow([measured], () => _measuredBitsSet(measuredAddress, name, values));
}

void _measuredBitsSet(int measuredAddress, String? name, List<double> values) {
  final arena = Arena();
  try {
    final measuredNative = Pointer<Void>.fromAddress(measuredAddress);
    final nameNative = arena.copyText(name);
    final valuesNative = arena.copyDoubles(values);
    final valueCountNative = getLength('value_count', [values.length]);
    check(native.measuredBitsSet(measuredNative, nameNative, valuesNative, valueCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Gives the state after the measurement, as one of its own.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
/// measured state; on failure it is null.
Statevector measuredStateGetStatevector(MeasuredState? measured) {
  final measuredAddress = getAddress(measured);
  return Statevector(runNow([measured], () => _measuredStateGetStatevector(measuredAddress)));
}

int _measuredStateGetStatevector(int measuredAddress) {
  final arena = Arena();
  try {
    final measuredNative = Pointer<Void>.fromAddress(measuredAddress);
    final statevectorNative = arena<Pointer<Void>>();
    check(native.measuredStateGetStatevector(measuredNative, statevectorNative));
    return statevectorNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
/// the last character. On failure `*value` is null.
String? measuredStateGetValue(MeasuredState? measured) {
  final measuredAddress = getAddress(measured);
  return runNow([measured], () => _measuredStateGetValue(measuredAddress));
}

String? _measuredStateGetValue(int measuredAddress) {
  final arena = Arena();
  try {
    final measuredNative = Pointer<Void>.fromAddress(measuredAddress);
    final valueNative = arena<Pointer<Char>>();
    check(native.measuredStateGetValue(measuredNative, valueNative));
    return takeText(valueNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
/// stay.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
/// is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit multiplier(int numStateQubits) {
  return QuantumCircuit(runNow([], () => _multiplier(numStateQubits)));
}

int _multiplier(int numStateQubits) {
  final arena = Arena();
  try {
    final numStateQubitsNative = checkRange(numStateQubits, 0, maxSize, 'num_state_qubits');
    final circuitNative = arena<Pointer<Void>>();
    check(native.multiplier(numStateQubitsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
/// the one added last counts.
///
/// `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
/// that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
/// for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
/// no local noise of its own.
void noiseModelAddLocal(NoiseModel? noise, String? gate, List<int> qubits, NoiseModel? local) {
  final noiseAddress = getAddress(noise);
  final localAddress = getAddress(local);
  return runNow([noise, local], () => _noiseModelAddLocal(noiseAddress, gate, qubits, localAddress));
}

void _noiseModelAddLocal(int noiseAddress, String? gate, List<int> qubits, int localAddress) {
  final arena = Arena();
  try {
    final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
    final gateNative = arena.copyText(gate);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final localNative = Pointer<Void>.fromAddress(localAddress);
    check(native.noiseModelAddLocal(noiseNative, gateNative, qubitsNative, qubitCountNative, localNative));
  } finally {
    arena.freeAll();
  }
}

/// Makes a noise model without noise, to set the noise of.
///
/// On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
NoiseModel noiseModelNew() {
  return NoiseModel(runNow([], () => _noiseModelNew()));
}

int _noiseModelNew() {
  final arena = Arena();
  try {
    final noiseNative = arena<Pointer<Void>>();
    check(native.noiseModelNew(noiseNative));
    return noiseNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the chance that a gate flips a qubit it is on: an X after it.
void noiseModelSetBitFlip(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetBitFlip(noiseAddress, chance));
}

void _noiseModelSetBitFlip(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetBitFlip(noiseNative, chanceNative));
}

/// Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
void noiseModelSetDepolarizing(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetDepolarizing(noiseAddress, chance));
}

void _noiseModelSetDepolarizing(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetDepolarizing(noiseNative, chanceNative));
}

/// Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
/// nothing on each, and not nothing on both. Each of these 15 is as likely.
void noiseModelSetDepolarizingPair(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetDepolarizingPair(noiseAddress, chance));
}

void _noiseModelSetDepolarizingPair(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetDepolarizingPair(noiseNative, chanceNative));
}

/// Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
/// for each of its qubits.
void noiseModelSetDepolarizingTwoQubit(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetDepolarizingTwoQubit(noiseAddress, chance));
}

void _noiseModelSetDepolarizingTwoQubit(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetDepolarizingTwoQubit(noiseNative, chanceNative));
}

/// Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
void noiseModelSetPhaseFlip(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetPhaseFlip(noiseAddress, chance));
}

void _noiseModelSetPhaseFlip(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetPhaseFlip(noiseNative, chanceNative));
}

/// Sets the chance that a qubit at 0 is read as 1.
void noiseModelSetReadout0As1(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetReadout0As1(noiseAddress, chance));
}

void _noiseModelSetReadout0As1(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetReadout0As1(noiseNative, chanceNative));
}

/// Sets the chance that a qubit at 1 is read as 0.
void noiseModelSetReadout1As0(NoiseModel? noise, double chance) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetReadout1As0(noiseAddress, chance));
}

void _noiseModelSetReadout1As0(int noiseAddress, double chance) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final chanceNative = chance;
  check(native.noiseModelSetReadout1As0(noiseNative, chanceNative));
}

/// Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
/// three times are in seconds.
///
/// `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
/// the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
/// long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
void noiseModelSetRelaxation(NoiseModel? noise, double t1, double t2, double gateSeconds) {
  final noiseAddress = getAddress(noise);
  return runNow([noise], () => _noiseModelSetRelaxation(noiseAddress, t1, t2, gateSeconds));
}

void _noiseModelSetRelaxation(int noiseAddress, double t1, double t2, double gateSeconds) {
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  final t1Native = t1;
  final t2Native = t2;
  final gateSecondsNative = gateSeconds;
  check(native.noiseModelSetRelaxation(noiseNative, t1Native, t2Native, gateSecondsNative));
}

/// Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
/// measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
/// search starts from every value alike. More steps than this make it less likely again.
///
/// More than 52 qubits are `QRACE_UNSUPPORTED`.
int optimalNumIterations(int numSolutions, int numQubits) {
  return runNow([], () => _optimalNumIterations(numSolutions, numQubits));
}

int _optimalNumIterations(int numSolutions, int numQubits) {
  final arena = Arena();
  try {
    final numSolutionsNative = numSolutions;
    final numQubitsNative = checkRange(numQubits, 0, maxSize, 'num_qubits');
    final numIterationsNative = arena<Uint32>();
    check(native.optimalNumIterations(numSolutionsNative, numQubitsNative, numIterationsNative));
    return numIterationsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
/// by a part `φ` of a whole turn and changes in no other way.
///
/// The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
/// divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
/// The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
/// and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
/// `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit phaseEstimation(int numEvaluationQubits, QuantumCircuit? unitary) {
  final unitaryAddress = getAddress(unitary);
  return QuantumCircuit(runNow([unitary], () => _phaseEstimation(numEvaluationQubits, unitaryAddress)));
}

int _phaseEstimation(int numEvaluationQubits, int unitaryAddress) {
  final arena = Arena();
  try {
    final numEvaluationQubitsNative = checkRange(numEvaluationQubits, 0, maxSize, 'num_evaluation_qubits');
    final unitaryNative = Pointer<Void>.fromAddress(unitaryAddress);
    final circuitNative = arena<Pointer<Void>>();
    check(native.phaseEstimation(numEvaluationQubitsNative, unitaryNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
/// value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
///
/// The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
/// than 16 qubits is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit prepareState(List<Complex> amplitudes) {
  return QuantumCircuit(runNow([], () => _prepareState(amplitudes)));
}

int _prepareState(List<Complex> amplitudes) {
  final arena = Arena();
  try {
    final amplitudesNative = Complex.copyAll(amplitudes, arena);
    final amplitudeCountNative = getLength('amplitude_count', [amplitudes.length]);
    final circuitNative = arena<Pointer<Void>>();
    check(native.prepareState(amplitudesNative, amplitudeCountNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many projects there are.
int projectsGetCount(Projects? projects) {
  final projectsAddress = getAddress(projects);
  return runNow([projects], () => _projectsGetCount(projectsAddress));
}

int _projectsGetCount(int projectsAddress) {
  final arena = Arena();
  try {
    final projectsNative = Pointer<Void>.fromAddress(projectsAddress);
    final countNative = arena<Size>();
    check(native.projectsGetCount(projectsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*project` the project at `index`, from 0.
Project projectsGetProject(Projects? projects, int index_) {
  final projectsAddress = getAddress(projects);
  return runNow([projects], () => _projectsGetProject(projectsAddress, index_));
}

Project _projectsGetProject(int projectsAddress, int index_) {
  final arena = Arena();
  try {
    final projectsNative = Pointer<Void>.fromAddress(projectsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final projectNative = arena<native.Project>();
    check(native.projectsGetProject(projectsNative, indexNative, projectNative));
    return Project.read(projectNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
/// read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
/// for no project.
///
/// On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
/// failure it is null.
Future<String?> providerCreateTimeRequest(
  Provider? provider,
  String? projectId,
  double qpuSeconds,
  String? reason,
) async {
  final providerAddress = getAddress(provider);
  return await runApart([provider], () => _providerCreateTimeRequest(providerAddress, projectId, qpuSeconds, reason));
}

String? _providerCreateTimeRequest(
  int providerAddress,
  String? projectId,
  double qpuSeconds,
  String? reason,
) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final projectIdNative = arena.copyText(projectId);
    final qpuSecondsNative = qpuSeconds;
    final reasonNative = arena.copyText(reason);
    final requestIdNative = arena<Pointer<Char>>();
    check(native.providerCreateTimeRequest(providerNative, projectIdNative, qpuSecondsNative, reasonNative, requestIdNative));
    return takeText(requestIdNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Asks the server for the quantum computer of a name.
///
/// On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
Future<Backend> providerGetBackend(Provider? provider, String? name) async {
  final providerAddress = getAddress(provider);
  return Backend(await runApart([provider], () => _providerGetBackend(providerAddress, name)));
}

int _providerGetBackend(int providerAddress, String? name) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final nameNative = arena.copyText(name);
    final backendNative = arena<Pointer<Void>>();
    check(native.providerGetBackend(providerNative, nameNative, backendNative));
    return backendNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the server for the quantum computers it knows, those that are offline too.
///
/// On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
Future<Backends> providerGetBackends(Provider? provider) async {
  final providerAddress = getAddress(provider);
  return Backends(await runApart([provider], () => _providerGetBackends(providerAddress)));
}

int _providerGetBackends(int providerAddress) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final backendsNative = arena<Pointer<Void>>();
    check(native.providerGetBackends(providerNative, backendsNative));
    return backendsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
/// finds are that user's alone. It is for a program that sends jobs for others, as a server does.
/// `provider` must have been made with a key.
///
/// On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
Provider providerGetForUser(Provider? provider, String? user) {
  final providerAddress = getAddress(provider);
  return Provider(runNow([provider], () => _providerGetForUser(providerAddress, user)));
}

int _providerGetForUser(int providerAddress, String? user) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final userNative = arena.copyText(user);
    final userProviderNative = arena<Pointer<Void>>();
    check(native.providerGetForUser(providerNative, userNative, userProviderNative));
    return userProviderNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the server for a job that was sent before, by its id, from this program or another. The
/// bits of its counts are in one register, as the server does not know the names of others.
///
/// On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
Future<Job> providerGetJob(Provider? provider, String? jobId) async {
  final providerAddress = getAddress(provider);
  return Job(await runApart([provider], () => _providerGetJob(providerAddress, jobId)));
}

int _providerGetJob(int providerAddress, String? jobId) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final jobIdNative = arena.copyText(jobId);
    final jobNative = arena<Pointer<Void>>();
    check(native.providerGetJob(providerNative, jobIdNative, jobNative));
    return jobNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the cloud for the projects of the token's user, by name. The token must be for no project.
///
/// On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
Future<Projects> providerGetProjects(Provider? provider) async {
  final providerAddress = getAddress(provider);
  return Projects(await runApart([provider], () => _providerGetProjects(providerAddress)));
}

int _providerGetProjects(int providerAddress) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final projectsNative = arena<Pointer<Void>>();
    check(native.providerGetProjects(providerNative, projectsNative));
    return projectsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
/// must be for no project.
///
/// On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
Future<Requests> providerGetRequests(Provider? provider) async {
  final providerAddress = getAddress(provider);
  return Requests(await runApart([provider], () => _providerGetRequests(providerAddress)));
}

int _providerGetRequests(int providerAddress) {
  final arena = Arena();
  try {
    final providerNative = Pointer<Void>.fromAddress(providerAddress);
    final requestsNative = arena<Pointer<Void>>();
    check(native.providerGetRequests(providerNative, requestsNative));
    return requestsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
/// that its page Tokens gave. Nothing is sent yet.
///
/// On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
Provider providerNew(String? url, String? token) {
  return Provider(runNow([], () => _providerNew(url, token)));
}

int _providerNew(String? url, String? token) {
  final arena = Arena();
  try {
    final urlNative = arena.copyText(url);
    final tokenNative = arena.copyText(token);
    final providerNative = arena<Pointer<Void>>();
    check(native.providerNew(urlNative, tokenNative, providerNative));
    return providerNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
/// between. The admin of the runner must have registered the public key of `client`; `key_file`
/// is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
/// that not every user of this computer can read. The key signs each request and is never sent.
/// Nothing is sent yet.
///
/// On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
Provider providerNewWithKey(String? url, String? client, String? keyFile) {
  return Provider(runNow([], () => _providerNewWithKey(url, client, keyFile)));
}

int _providerNewWithKey(String? url, String? client, String? keyFile) {
  final arena = Arena();
  try {
    final urlNative = arena.copyText(url);
    final clientNative = arena.copyText(client);
    final keyFileNative = arena.copyText(keyFile);
    final providerNative = arena<Pointer<Void>>();
    check(native.providerNewWithKey(urlNative, clientNative, keyFileNative, providerNative));
    return providerNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
/// times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
///
/// Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
/// cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
/// is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit qaoaAnsatz(SparsePauliOp? costOperator, int reps) {
  final costOperatorAddress = getAddress(costOperator);
  return QuantumCircuit(runNow([costOperator], () => _qaoaAnsatz(costOperatorAddress, reps)));
}

int _qaoaAnsatz(int costOperatorAddress, int reps) {
  final arena = Arena();
  try {
    final costOperatorNative = Pointer<Void>.fromAddress(costOperatorAddress);
    final repsNative = checkRange(reps, 0, maxSize, 'reps');
    final circuitNative = arena<Pointer<Void>>();
    check(native.qaoaAnsatz(costOperatorNative, repsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
/// `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
/// `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit qft(int numQubits) {
  return QuantumCircuit(runNow([], () => _qft(numQubits)));
}

int _qft(int numQubits) {
  final arena = Arena();
  try {
    final numQubitsNative = checkRange(numQubits, 0, maxSize, 'num_qubits');
    final circuitNative = arena<Pointer<Void>>();
    check(native.qft(numQubitsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Adds `size` bits under a name. They are numbered after the bits there are.
void quantumCircuitAddClassicalRegister(QuantumCircuit? circuit, int size, String? name) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitAddClassicalRegister(circuitAddress, size, name));
}

void _quantumCircuitAddClassicalRegister(int circuitAddress, int size, String? name) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final sizeNative = checkRange(size, 0, maxSize, 'size');
    final nameNative = arena.copyText(name);
    check(native.quantumCircuitAddClassicalRegister(circuitNative, sizeNative, nameNative));
  } finally {
    arena.freeAll();
  }
}

/// Adds `size` qubits under a name. They are numbered after the qubits there are.
void quantumCircuitAddQuantumRegister(QuantumCircuit? circuit, int size, String? name) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitAddQuantumRegister(circuitAddress, size, name));
}

void _quantumCircuitAddQuantumRegister(int circuitAddress, int size, String? name) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final sizeNative = checkRange(size, 0, maxSize, 'size');
    final nameNative = arena.copyText(name);
    check(native.quantumCircuitAddQuantumRegister(circuitNative, sizeNative, nameNative));
  } finally {
    arena.freeAll();
  }
}

/// Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
/// what the `h`, `cx` and `rz` of a wrapper call.
///
/// `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
/// order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
void quantumCircuitAppend(QuantumCircuit? circuit, String? name, List<double> params, List<int> qubits) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitAppend(circuitAddress, name, params, qubits));
}

void _quantumCircuitAppend(int circuitAddress, String? name, List<double> params, List<int> qubits) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final nameNative = arena.copyText(name);
    final paramsNative = arena.copyDoubles(params);
    final paramCountNative = getLength('param_count', [params.length]);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    check(native.quantumCircuitAppend(circuitNative, nameNative, paramsNative, paramCountNative, qubitsNative, qubitCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
/// `2 * theta + pi / 2`.
///
/// A name in `params` that the program does not have is a new parameter of the circuit, for
/// `qrace_quantum_circuit_assign_parameters` to give a value.
void quantumCircuitAppendExpressions(
  QuantumCircuit? circuit,
  String? name,
  List<String?> params,
  List<int> qubits,
) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitAppendExpressions(circuitAddress, name, params, qubits));
}

void _quantumCircuitAppendExpressions(
  int circuitAddress,
  String? name,
  List<String?> params,
  List<int> qubits,
) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final nameNative = arena.copyText(name);
    final paramsNative = arena.copyTexts(params);
    final paramCountNative = getLength('param_count', [params.length]);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    check(native.quantumCircuitAppendExpressions(circuitNative, nameNative, paramsNative, paramCountNative, qubitsNative, qubitCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit with parameters given values: `values[i]` is for the parameter
/// `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
///
/// An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
/// `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
/// name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
/// that are not as many.
QuantumCircuit quantumCircuitAssignParameters(
  QuantumCircuit? circuit,
  List<String?> names,
  List<double> values,
) {
  final circuitAddress = getAddress(circuit);
  return QuantumCircuit(runNow([circuit], () => _quantumCircuitAssignParameters(circuitAddress, names, values)));
}

int _quantumCircuitAssignParameters(int circuitAddress, List<String?> names, List<double> values) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final namesNative = arena.copyTexts(names);
    final nameCountNative = getLength('name_count', [names.length]);
    final valuesNative = arena.copyDoubles(values);
    final valueCountNative = getLength('value_count', [values.length]);
    final assignedNative = arena<Pointer<Void>>();
    check(native.quantumCircuitAssignParameters(circuitNative, namesNative, nameCountNative, valuesNative, valueCountNative, assignedNative));
    return assignedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Keeps what is before it on these qubits apart from what is after it, in a drawing and when
/// gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
void quantumCircuitBarrier(QuantumCircuit? circuit, List<int> qubits) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitBarrier(circuitAddress, qubits));
}

void _quantumCircuitBarrier(int circuitAddress, List<int> qubits) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    check(native.quantumCircuitBarrier(circuitNative, qubitsNative, qubitCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
/// bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
/// bits.
///
/// `circuit` keeps its program and its parameters. `other` is written as the instructions it
/// comes to, so its parameters need values. On success `*composed` is a handle to free with
/// `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
/// `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
QuantumCircuit quantumCircuitCompose(
  QuantumCircuit? circuit,
  QuantumCircuit? other,
  List<int> qubits,
  List<int> clbits,
) {
  final circuitAddress = getAddress(circuit);
  final otherAddress = getAddress(other);
  return QuantumCircuit(runNow([circuit, other], () => _quantumCircuitCompose(circuitAddress, otherAddress, qubits, clbits)));
}

int _quantumCircuitCompose(int circuitAddress, int otherAddress, List<int> qubits, List<int> clbits) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final otherNative = Pointer<Void>.fromAddress(otherAddress);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final clbitsNative = arena.copySizes(clbits, 'clbits');
    final clbitCountNative = getLength('clbit_count', [clbits.length]);
    final composedNative = arena<Pointer<Void>>();
    check(native.quantumCircuitCompose(circuitNative, otherNative, qubitsNative, qubitCountNative, clbitsNative, clbitCountNative, composedNative));
    return composedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
/// They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
/// bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
///
/// On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
QuantumCircuit quantumCircuitControl(QuantumCircuit? circuit, int numCtrlQubits) {
  final circuitAddress = getAddress(circuit);
  return QuantumCircuit(runNow([circuit], () => _quantumCircuitControl(circuitAddress, numCtrlQubits)));
}

int _quantumCircuitControl(int circuitAddress, int numCtrlQubits) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final numCtrlQubitsNative = checkRange(numCtrlQubits, 0, maxSize, 'num_ctrl_qubits');
    final controlledNative = arena<Pointer<Void>>();
    check(native.quantumCircuitControl(circuitNative, numCtrlQubitsNative, controlledNative));
    return controlledNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes a circuit that is the same as another, and apart from it: a change to one is no change
/// to the other. One may then be simulated on a thread while the other is added to.
///
/// On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit quantumCircuitCopy(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return QuantumCircuit(runNow([circuit], () => _quantumCircuitCopy(circuitAddress)));
}

int _quantumCircuitCopy(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final copyNative = arena<Pointer<Void>>();
    check(native.quantumCircuitCopy(circuitNative, copyNative));
    return copyNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
/// `measure`. A barrier is counted too. The circuit is evaluated for it.
///
/// On success `*counts` is a handle to read as the counts of a simulation are and to free with
/// `qrace_counts_free`; on failure it is null.
Counts quantumCircuitCountOps(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return Counts(runNow([circuit], () => _quantumCircuitCountOps(circuitAddress)));
}

int _quantumCircuitCountOps(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final countsNative = arena<Pointer<Void>>();
    check(native.quantumCircuitCountOps(circuitNative, countsNative));
    return countsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
/// `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
void quantumCircuitDelay(QuantumCircuit? circuit, double duration, List<int> qubits, String? unit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitDelay(circuitAddress, duration, qubits, unit));
}

void _quantumCircuitDelay(int circuitAddress, double duration, List<int> qubits, String? unit) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final durationNative = duration;
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final unitNative = arena.copyText(unit);
    check(native.quantumCircuitDelay(circuitNative, durationNative, qubitsNative, qubitCountNative, unitNative));
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*depth` how many steps the circuit takes if operations on different qubits are
/// done at once: the longest row of operations that each wait for the one before. A barrier is
/// no step.
///
/// The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
/// drawn.
int quantumCircuitDepth(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitDepth(circuitAddress));
}

int _quantumCircuitDepth(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final depthNative = arena<Size>();
    check(native.quantumCircuitDepth(circuitNative, depthNative));
    return depthNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
/// is read too, converted first as `qrace_convert_qasm2` converts one.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit quantumCircuitFromQasm(String? qasm) {
  return QuantumCircuit(runNow([], () => _quantumCircuitFromQasm(qasm)));
}

int _quantumCircuitFromQasm(String? qasm) {
  final arena = Arena();
  try {
    final qasmNative = arena.copyText(qasm);
    final circuitNative = arena<Pointer<Void>>();
    check(native.quantumCircuitFromQasm(qasmNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
/// from beside it, and its statements are part of the circuit.
///
/// `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
/// `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
/// line and column of the `include`, and its message names the file and the place in it. A
/// program that holds a zero byte, where a text of C ends, is refused.
QuantumCircuit quantumCircuitFromQasmFile(String? path) {
  return QuantumCircuit(runNow([], () => _quantumCircuitFromQasmFile(path)));
}

int _quantumCircuitFromQasmFile(String? path) {
  final arena = Arena();
  try {
    final pathNative = arena.copyText(path);
    final circuitNative = arena<Pointer<Void>>();
    check(native.quantumCircuitFromQasmFile(pathNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
/// of their bits.
Register quantumCircuitGetCreg(QuantumCircuit? circuit, int index_) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitGetCreg(circuitAddress, index_));
}

Register _quantumCircuitGetCreg(int circuitAddress, int index_) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final cregNative = arena<native.Register>();
    check(native.quantumCircuitGetCreg(circuitNative, indexNative, cregNative));
    return Register.read(cregNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many classical registers the circuit has.
int quantumCircuitGetCregCount(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitGetCregCount(circuitAddress));
}

int _quantumCircuitGetCregCount(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final countNative = arena<Size>();
    check(native.quantumCircuitGetCregCount(circuitNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
/// the gates of `stdgates.inc`, and its angles are worked out.
///
/// On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
/// null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
/// anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
Instructions quantumCircuitGetInstructions(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return Instructions(runNow([circuit], () => _quantumCircuitGetInstructions(circuitAddress)));
}

int _quantumCircuitGetInstructions(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final instructionsNative = arena<Pointer<Void>>();
    check(native.quantumCircuitGetInstructions(circuitNative, instructionsNative));
    return instructionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
/// order the program declares them.
///
/// The name is zero-terminated text the circuit owns: do not free it. It is valid until the
/// circuit is freed.
String? quantumCircuitGetParameter(QuantumCircuit? circuit, int index_) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitGetParameter(circuitAddress, index_));
}

String? _quantumCircuitGetParameter(int circuitAddress, int index_) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final nameNative = arena<Pointer<Char>>();
    check(native.quantumCircuitGetParameter(circuitNative, indexNative, nameNative));
    return readText(nameNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many parameters the circuit has: the inputs of its program that are
/// yet to be given a value, as `input float theta;`.
int quantumCircuitGetParameterCount(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitGetParameterCount(circuitAddress));
}

int _quantumCircuitGetParameterCount(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final countNative = arena<Size>();
    check(native.quantumCircuitGetParameterCount(circuitNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
/// of their qubits: those of a program that names hardware qubits come first, `$0` and up.
Register quantumCircuitGetQreg(QuantumCircuit? circuit, int index_) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitGetQreg(circuitAddress, index_));
}

Register _quantumCircuitGetQreg(int circuitAddress, int index_) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final qregNative = arena<native.Register>();
    check(native.quantumCircuitGetQreg(circuitNative, indexNative, qregNative));
    return Register.read(qregNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many quantum registers the circuit has.
int quantumCircuitGetQregCount(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitGetQregCount(circuitAddress));
}

int _quantumCircuitGetQregCount(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final countNative = arena<Size>();
    check(native.quantumCircuitGetQregCount(circuitNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
/// measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
///
/// On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
QuantumCircuit quantumCircuitInverse(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return QuantumCircuit(runNow([circuit], () => _quantumCircuitInverse(circuitAddress)));
}

int _quantumCircuitInverse(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final inverseNative = arena<Pointer<Void>>();
    check(native.quantumCircuitInverse(circuitNative, inverseNative));
    return inverseNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Measures a qubit into a bit.
void quantumCircuitMeasure(QuantumCircuit? circuit, int qubit, int clbit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitMeasure(circuitAddress, qubit, clbit));
}

void _quantumCircuitMeasure(int circuitAddress, int qubit, int clbit) {
  final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
  final qubitNative = checkRange(qubit, 0, maxSize, 'qubit');
  final clbitNative = checkRange(clbit, 0, maxSize, 'clbit');
  check(native.quantumCircuitMeasure(circuitNative, qubitNative, clbitNative));
}

/// Measures every qubit into a new register of bits, `meas`, after a barrier.
void quantumCircuitMeasureAll(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitMeasureAll(circuitAddress));
}

void _quantumCircuitMeasureAll(int circuitAddress) {
  final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
  check(native.quantumCircuitMeasureAll(circuitNative));
}

/// Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
/// `c`, with the gates of `stdgates.inc`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
QuantumCircuit quantumCircuitNew(int numQubits, int numClbits) {
  return QuantumCircuit(runNow([], () => _quantumCircuitNew(numQubits, numClbits)));
}

int _quantumCircuitNew(int numQubits, int numClbits) {
  final arena = Arena();
  try {
    final numQubitsNative = checkRange(numQubits, 0, maxSize, 'num_qubits');
    final numClbitsNative = checkRange(numClbits, 0, maxSize, 'num_clbits');
    final circuitNative = arena<Pointer<Void>>();
    check(native.quantumCircuitNew(numQubitsNative, numClbitsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*num_clbits` how many bits the circuit has.
int quantumCircuitNumClbits(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitNumClbits(circuitAddress));
}

int _quantumCircuitNumClbits(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final numClbitsNative = arena<Size>();
    check(native.quantumCircuitNumClbits(circuitNative, numClbitsNative));
    return numClbitsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*num_qubits` how many qubits the circuit has.
int quantumCircuitNumQubits(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitNumQubits(circuitAddress));
}

int _quantumCircuitNumQubits(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final numQubitsNative = arena<Size>();
    check(native.quantumCircuitNumQubits(circuitNative, numQubitsNative));
    return numQubitsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
/// more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
///
/// On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
QuantumCircuit quantumCircuitPower(QuantumCircuit? circuit, int exponent) {
  final circuitAddress = getAddress(circuit);
  return QuantumCircuit(runNow([circuit], () => _quantumCircuitPower(circuitAddress, exponent)));
}

int _quantumCircuitPower(int circuitAddress, int exponent) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final exponentNative = checkRange(exponent, -0x80000000, 0x7FFFFFFF, 'exponent');
    final powerNative = arena<Pointer<Void>>();
    check(native.quantumCircuitPower(circuitNative, exponentNative, powerNative));
    return powerNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Puts a qubit back to 0.
void quantumCircuitReset(QuantumCircuit? circuit, int qubit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitReset(circuitAddress, qubit));
}

void _quantumCircuitReset(int circuitAddress, int qubit) {
  final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
  final qubitNative = checkRange(qubit, 0, maxSize, 'qubit');
  check(native.quantumCircuitReset(circuitNative, qubitNative));
}

/// Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
/// delays. The circuit is evaluated for it.
int quantumCircuitSize(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitSize(circuitAddress));
}

int _quantumCircuitSize(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final sizeNative = arena<Size>();
    check(native.quantumCircuitSize(circuitNative, sizeNative));
    return sizeNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes the circuit as the text of an OpenQASM 3 program.
///
/// On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
String? quantumCircuitToQasm(QuantumCircuit? circuit) {
  final circuitAddress = getAddress(circuit);
  return runNow([circuit], () => _quantumCircuitToQasm(circuitAddress));
}

String? _quantumCircuitToQasm(int circuitAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final qasmNative = arena<Pointer<Char>>();
    check(native.quantumCircuitToQasm(circuitNative, qasmNative));
    return takeText(qasmNative.value);
  } finally {
    arena.freeAll();
  }
}

/// Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
/// again. It has real amplitudes only.
///
/// Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
/// each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
QuantumCircuit realAmplitudes(int numQubits, Entanglement entanglement, int reps) {
  return QuantumCircuit(runNow([], () => _realAmplitudes(numQubits, entanglement, reps)));
}

int _realAmplitudes(int numQubits, Entanglement entanglement, int reps) {
  final arena = Arena();
  try {
    final numQubitsNative = checkRange(numQubits, 0, maxSize, 'num_qubits');
    final entanglementNative = entanglement.value;
    final repsNative = checkRange(reps, 0, maxSize, 'reps');
    final circuitNative = arena<Pointer<Void>>();
    check(native.realAmplitudes(numQubitsNative, entanglementNative, repsNative, circuitNative));
    return circuitNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many requests there are.
int requestsGetCount(Requests? requests) {
  final requestsAddress = getAddress(requests);
  return runNow([requests], () => _requestsGetCount(requestsAddress));
}

int _requestsGetCount(int requestsAddress) {
  final arena = Arena();
  try {
    final requestsNative = Pointer<Void>.fromAddress(requestsAddress);
    final countNative = arena<Size>();
    check(native.requestsGetCount(requestsNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*request` the request at `index`, from 0.
Request requestsGetRequest(Requests? requests, int index_) {
  final requestsAddress = getAddress(requests);
  return runNow([requests], () => _requestsGetRequest(requestsAddress, index_));
}

Request _requestsGetRequest(int requestsAddress, int index_) {
  final arena = Arena();
  try {
    final requestsNative = Pointer<Void>.fromAddress(requestsAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final requestNative = arena<native.Request>();
    check(native.requestsGetRequest(requestsNative, indexNative, requestNative));
    return Request.read(requestNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Makes the options of a job: 1024 shots, of which the bits are sent.
///
/// On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
RunOptions runOptionsNew() {
  return RunOptions(runNow([], () => _runOptionsNew()));
}

int _runOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.runOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
/// called.
void runOptionsSetMeasLevel(RunOptions? options, MeasLevel measLevel) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _runOptionsSetMeasLevel(optionsAddress, measLevel));
}

void _runOptionsSetMeasLevel(int optionsAddress, MeasLevel measLevel) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final measLevelNative = measLevel.value;
  check(native.runOptionsSetMeasLevel(optionsNative, measLevelNative));
}

/// Sets whether the backend sends the points of each shot, as it does at
/// `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
/// `QRACE_MEAS_RAW`. Bits always come shot by shot.
void runOptionsSetMeasReturn(RunOptions? options, MeasReturnType measReturn) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _runOptionsSetMeasReturn(optionsAddress, measReturn));
}

void _runOptionsSetMeasReturn(int optionsAddress, MeasReturnType measReturn) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final measReturnNative = measReturn.value;
  check(native.runOptionsSetMeasReturn(optionsNative, measReturnNative));
}

/// Sets the project whose time the job takes, by its id. A token that is for a project says it already,
/// and a runner has no projects.
void runOptionsSetProjectId(RunOptions? options, String? projectId) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _runOptionsSetProjectId(optionsAddress, projectId));
}

void _runOptionsSetProjectId(int optionsAddress, String? projectId) {
  final arena = Arena();
  try {
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final projectIdNative = arena.copyText(projectId);
    check(native.runOptionsSetProjectId(optionsNative, projectIdNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets how many times each circuit is run.
void runOptionsSetShots(RunOptions? options, int shots) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _runOptionsSetShots(optionsAddress, shots));
}

void _runOptionsSetShots(int optionsAddress, int shots) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final shotsNative = shots;
  check(native.runOptionsSetShots(optionsNative, shotsNative));
}

/// Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
/// its bits measured.
///
/// `options` is null, or what is asked of the run. On success `*result` is a handle to free
/// with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
/// options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
/// times are not possible, is `QRACE_INVALID_INPUT`.
Future<SimulationResult> simulate(QuantumCircuit? circuit, SimulationOptions? options) async {
  final circuitAddress = getAddress(circuit);
  final optionsAddress = getAddress(options);
  return SimulationResult(await runApart([circuit, options], () => _simulate(circuitAddress, optionsAddress)));
}

int _simulate(int circuitAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final resultNative = arena<Pointer<Void>>();
    check(native.simulate(circuitNative, optionsNative, resultNative));
    return resultNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
/// each run, at most 28 qubits, and no noise.
///
/// On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
/// is null.
SimulationOptions simulationOptionsNew() {
  return SimulationOptions(runNow([], () => _simulationOptionsNew()));
}

int _simulationOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.simulationOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
/// takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
/// is unless set are 4 GiB.
void simulationOptionsSetMaxQubits(SimulationOptions? options, int maxQubits) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _simulationOptionsSetMaxQubits(optionsAddress, maxQubits));
}

void _simulationOptionsSetMaxQubits(int optionsAddress, int maxQubits) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final maxQubitsNative = checkRange(maxQubits, 0, maxSize, 'max_qubits');
  check(native.simulationOptionsSetMaxQubits(optionsNative, maxQubitsNative));
}

/// Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
/// freed after. Gates are exact unless this is set.
void simulationOptionsSetNoise(SimulationOptions? options, NoiseModel? noise) {
  final optionsAddress = getAddress(options);
  final noiseAddress = getAddress(noise);
  return runNow([options, noise], () => _simulationOptionsSetNoise(optionsAddress, noiseAddress));
}

void _simulationOptionsSetNoise(int optionsAddress, int noiseAddress) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final noiseNative = Pointer<Void>.fromAddress(noiseAddress);
  check(native.simulationOptionsSetNoise(optionsNative, noiseNative));
}

/// Sets what the random numbers start from: the same seed gives the same counts. Options whose
/// seed is not set give each run a seed of its own, which its result names.
void simulationOptionsSetSeed(SimulationOptions? options, int seed) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _simulationOptionsSetSeed(optionsAddress, seed));
}

void _simulationOptionsSetSeed(int optionsAddress, int seed) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final seedNative = seed;
  check(native.simulationOptionsSetSeed(optionsNative, seedNative));
}

/// Sets how many times the circuit is run. A simulation with no shots is refused.
void simulationOptionsSetShots(SimulationOptions? options, int shots) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _simulationOptionsSetShots(optionsAddress, shots));
}

void _simulationOptionsSetShots(int optionsAddress, int shots) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final shotsNative = shots;
  check(native.simulationOptionsSetShots(optionsNative, shotsNative));
}

/// Gives how many shots measured each value of the bits, as counts of their own.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
/// result; on failure it is null.
Counts simulationResultGetCounts(SimulationResult? result) {
  final resultAddress = getAddress(result);
  return Counts(runNow([result], () => _simulationResultGetCounts(resultAddress)));
}

int _simulationResultGetCounts(int resultAddress) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final countsNative = arena<Pointer<Void>>();
    check(native.simulationResultGetCounts(resultNative, countsNative));
    return countsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*seed` the seed the run used: given again, it gives the same counts again.
int simulationResultGetSeed(SimulationResult? result) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _simulationResultGetSeed(resultAddress));
}

int _simulationResultGetSeed(int resultAddress) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final seedNative = arena<Uint64>();
    check(native.simulationResultGetSeed(resultNative, seedNative));
    return seedNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*shots` how many times the circuit was run.
int simulationResultGetShots(SimulationResult? result) {
  final resultAddress = getAddress(result);
  return runNow([result], () => _simulationResultGetShots(resultAddress));
}

int _simulationResultGetShots(int resultAddress) {
  final arena = Arena();
  try {
    final resultNative = Pointer<Void>.fromAddress(resultAddress);
    final shotsNative = arena<Uint64>();
    check(native.simulationResultGetShots(resultNative, shotsNative));
    return shotsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Makes an observable that is the same as another, and apart from it: a gradient or an
/// expectation value may be worked out with one on a thread while the other is used, or freed.
///
/// On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
SparsePauliOp sparsePauliOpCopy(SparsePauliOp? observable) {
  final observableAddress = getAddress(observable);
  return SparsePauliOp(runNow([observable], () => _sparsePauliOpCopy(observableAddress)));
}

int _sparsePauliOpCopy(int observableAddress) {
  final arena = Arena();
  try {
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final copyNative = arena<Pointer<Void>>();
    check(native.sparsePauliOpCopy(observableNative, copyNative));
    return copyNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
///
/// The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
/// handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
SparsePauliOp sparsePauliOpFromList(List<String?> labels, List<double> coefficients) {
  return SparsePauliOp(runNow([], () => _sparsePauliOpFromList(labels, coefficients)));
}

int _sparsePauliOpFromList(List<String?> labels, List<double> coefficients) {
  final arena = Arena();
  try {
    final labelsNative = arena.copyTexts(labels);
    final labelCountNative = getLength('label_count', [labels.length]);
    final coefficientsNative = arena.copyDoubles(coefficients);
    final coefficientCountNative = getLength('coefficient_count', [coefficients.length]);
    final observableNative = arena<Pointer<Void>>();
    check(native.sparsePauliOpFromList(labelsNative, labelCountNative, coefficientsNative, coefficientCountNative, observableNative));
    return observableNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
/// they were given in.
PauliTerm sparsePauliOpGetTerm(SparsePauliOp? observable, int index_) {
  final observableAddress = getAddress(observable);
  return runNow([observable], () => _sparsePauliOpGetTerm(observableAddress, index_));
}

PauliTerm _sparsePauliOpGetTerm(int observableAddress, int index_) {
  final arena = Arena();
  try {
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final termNative = arena<native.PauliTerm>();
    check(native.sparsePauliOpGetTerm(observableNative, indexNative, termNative));
    return PauliTerm.read(termNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many Pauli strings the observable is the sum of.
int sparsePauliOpGetTermCount(SparsePauliOp? observable) {
  final observableAddress = getAddress(observable);
  return runNow([observable], () => _sparsePauliOpGetTermCount(observableAddress));
}

int _sparsePauliOpGetTermCount(int observableAddress) {
  final arena = Arena();
  try {
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final countNative = arena<Size>();
    check(native.sparsePauliOpGetTermCount(observableNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
/// strings has.
int sparsePauliOpNumQubits(SparsePauliOp? observable) {
  final observableAddress = getAddress(observable);
  return runNow([observable], () => _sparsePauliOpNumQubits(observableAddress));
}

int _sparsePauliOpNumQubits(int observableAddress) {
  final arena = Arena();
  try {
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final numQubitsNative = arena<Size>();
    check(native.sparsePauliOpNumQubits(observableNative, numQubitsNative));
    return numQubitsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Gives the state that the gates of a circuit leave of a state, which stays as it is.
///
/// On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
/// circuit is on as many qubits as the state, and one that measures or resets a qubit is
/// `QRACE_INVALID_INPUT`.
Future<Statevector> statevectorEvolve(Statevector? statevector, QuantumCircuit? circuit) async {
  final statevectorAddress = getAddress(statevector);
  final circuitAddress = getAddress(circuit);
  return Statevector(await runApart([statevector, circuit], () => _statevectorEvolve(statevectorAddress, circuitAddress)));
}

int _statevectorEvolve(int statevectorAddress, int circuitAddress) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final evolvedNative = arena<Pointer<Void>>();
    check(native.statevectorEvolve(statevectorNative, circuitNative, evolvedNative));
    return evolvedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*value` what a state is expected to measure of an observable: its mean over many
/// shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
double statevectorExpectationValue(Statevector? statevector, SparsePauliOp? observable) {
  final statevectorAddress = getAddress(statevector);
  final observableAddress = getAddress(observable);
  return runNow([statevector, observable], () => _statevectorExpectationValue(statevectorAddress, observableAddress));
}

double _statevectorExpectationValue(int statevectorAddress, int observableAddress) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final observableNative = Pointer<Void>.fromAddress(observableAddress);
    final valueNative = arena<Double>();
    check(native.statevectorExpectationValue(statevectorNative, observableNative, valueNative));
    return valueNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
/// a 1, and `r` and `l` for those with an `s` after the `h`.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
/// null.
Statevector statevectorFromLabel(String? label) {
  return Statevector(runNow([], () => _statevectorFromLabel(label)));
}

int _statevectorFromLabel(String? label) {
  final arena = Arena();
  try {
    final labelNative = arena.copyText(label);
    final statevectorNative = arena<Pointer<Void>>();
    check(native.statevectorFromLabel(labelNative, statevectorNative));
    return statevectorNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
/// `qrace_statevector_get_amplitudes` gives.
///
/// An index past the last amplitude is `QRACE_INVALID_INPUT`.
Complex statevectorGetAmplitude(Statevector? statevector, int index_) {
  final statevectorAddress = getAddress(statevector);
  return runNow([statevector], () => _statevectorGetAmplitude(statevectorAddress, index_));
}

Complex _statevectorGetAmplitude(int statevectorAddress, int index_) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final amplitudeNative = arena<native.Complex>();
    check(native.statevectorGetAmplitude(statevectorNative, indexNative, amplitudeNative));
    return Complex.read(amplitudeNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
/// there are: 2 to the power of the qubits.
///
/// The amplitude at an index is that of the value of the qubits whose number the index is,
/// where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
/// state is freed. On a failure neither is written.
List<Complex> statevectorGetAmplitudes(Statevector? statevector) {
  final statevectorAddress = getAddress(statevector);
  return runNow([statevector], () => _statevectorGetAmplitudes(statevectorAddress));
}

List<Complex> _statevectorGetAmplitudes(int statevectorAddress) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final amplitudesNative = arena<Pointer<native.Complex>>();
    final amplitudeCountNative = arena<Size>();
    check(native.statevectorGetAmplitudes(statevectorNative, amplitudesNative, amplitudeCountNative));
    return readArray(amplitudesNative.value, amplitudeCountNative.value, (index) => Complex.read((amplitudesNative.value + index).ref));
  } finally {
    arena.freeAll();
  }
}

/// Gives how many bytes the amplitudes of the state take, or 0 if it is null.
///
/// It is for a language whose garbage collector has to be told what a handle holds.
int statevectorGetMemorySize(Statevector? statevector) {
  final statevectorAddress = getAddress(statevector);
  return runNow([statevector], () => _statevectorGetMemorySize(statevectorAddress));
}

int _statevectorGetMemorySize(int statevectorAddress) {
  final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
  return native.statevectorGetMemorySize(statevectorNative);
}

/// Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
/// `*probabilities_count` how many there are: 2 to the power of the qubits.
///
/// The probability at an index is that of the value whose number the index is, as with
/// `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
/// freed. The first call works it out, and takes half as much memory again as the state does.
/// On a failure neither is written.
List<double> statevectorGetProbabilities(Statevector? statevector) {
  final statevectorAddress = getAddress(statevector);
  return runNow([statevector], () => _statevectorGetProbabilities(statevectorAddress));
}

List<double> _statevectorGetProbabilities(int statevectorAddress) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final probabilitiesNative = arena<Pointer<Double>>();
    final probabilitiesCountNative = arena<Size>();
    check(native.statevectorGetProbabilities(statevectorNative, probabilitiesNative, probabilitiesCountNative));
    return readArray(probabilitiesNative.value, probabilitiesCountNative.value, (index) => probabilitiesNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
///
/// `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
/// with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
/// failure it is null.
Future<MeasuredState> statevectorMeasure(Statevector? statevector, List<int> qubits, int? seed) async {
  final statevectorAddress = getAddress(statevector);
  return MeasuredState(await runApart([statevector], () => _statevectorMeasure(statevectorAddress, qubits, seed)));
}

int _statevectorMeasure(int statevectorAddress, List<int> qubits, int? seed) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    final seedNative = arena.copyUint64s([?seed]);
    final measuredNative = arena<Pointer<Void>>();
    check(native.statevectorMeasure(statevectorNative, qubitsNative, qubitCountNative, seedNative, measuredNative));
    return measuredNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*num_qubits` how many qubits the state is of.
int statevectorNumQubits(Statevector? statevector) {
  final statevectorAddress = getAddress(statevector);
  return runNow([statevector], () => _statevectorNumQubits(statevectorAddress));
}

int _statevectorNumQubits(int statevectorAddress) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final numQubitsNative = arena<Size>();
    check(native.statevectorNumQubits(statevectorNative, numQubitsNative));
    return numQubitsNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Measures every qubit of `shots` copies of a state, and counts what they were.
///
/// `seed` is null, or what the random numbers start from: the same one gives the same counts. On
/// success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
Future<Counts> statevectorSampleCounts(Statevector? statevector, int shots, int? seed) async {
  final statevectorAddress = getAddress(statevector);
  return Counts(await runApart([statevector], () => _statevectorSampleCounts(statevectorAddress, shots, seed)));
}

int _statevectorSampleCounts(int statevectorAddress, int shots, int? seed) {
  final arena = Arena();
  try {
    final statevectorNative = Pointer<Void>.fromAddress(statevectorAddress);
    final shotsNative = shots;
    final seedNative = arena.copyUint64s([?seed]);
    final countsNative = arena<Pointer<Void>>();
    check(native.statevectorSampleCounts(statevectorNative, shotsNative, seedNative, countsNative));
    return countsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
/// its own size, for a light page.
///
/// On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
/// null.
SvgOptions svgOptionsNew() {
  return SvgOptions(runNow([], () => _svgOptionsNew()));
}

int _svgOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.svgOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
/// marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
void svgOptionsSetFold(SvgOptions? options, int fold) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _svgOptionsSetFold(optionsAddress, fold));
}

void _svgOptionsSetFold(int optionsAddress, int fold) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final foldNative = checkRange(fold, -0x80000000, 0x7FFFFFFF, 'fold');
  check(native.svgOptionsSetFold(optionsNative, foldNative));
}

/// Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
/// that is not above 0, or is above 1000, is refused.
void svgOptionsSetScale(SvgOptions? options, double scale) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _svgOptionsSetScale(optionsAddress, scale));
}

void _svgOptionsSetScale(int optionsAddress, double scale) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final scaleNative = scale;
  check(native.svgOptionsSetScale(optionsNative, scaleNative));
}

/// Sets whether the drawing is for a light page or a dark one.
void svgOptionsSetTheme(SvgOptions? options, Theme theme) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _svgOptionsSetTheme(optionsAddress, theme));
}

void _svgOptionsSetTheme(int optionsAddress, Theme theme) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final themeNative = theme.value;
  check(native.svgOptionsSetTheme(optionsNative, themeNative));
}

/// Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
/// below, as it does after the columns of the fold. A row has one column at least. A width that is
/// not above 0, or is no finite number, is refused.
void svgOptionsSetWidth(SvgOptions? options, double width) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _svgOptionsSetWidth(optionsAddress, width));
}

void _svgOptionsSetWidth(int optionsAddress, double width) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final widthNative = width;
  check(native.svgOptionsSetWidth(optionsNative, widthNative));
}

/// Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
/// on a thread while the other is used, or freed.
///
/// On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
Target targetCopy(Target? target) {
  final targetAddress = getAddress(target);
  return Target(runNow([target], () => _targetCopy(targetAddress)));
}

int _targetCopy(int targetAddress) {
  final arena = Arena();
  try {
    final targetNative = Pointer<Void>.fromAddress(targetAddress);
    final copyNative = arena<Pointer<Void>>();
    check(native.targetCopy(targetNative, copyNative));
    return copyNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the device a device configuration of qrace-control describes, from the text of its JSON or
/// YAML file. Qubits and couplings that are not calibrated are left out.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it
/// is null.
Target targetFromDeviceConfig(String? text) {
  return Target(runNow([], () => _targetFromDeviceConfig(text)));
}

int _targetFromDeviceConfig(String? text) {
  final arena = Arena();
  try {
    final textNative = arena.copyText(text);
    final targetNative = arena<Pointer<Void>>();
    check(native.targetFromDeviceConfig(textNative, targetNative));
    return targetNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*coupling` the coupling at an index.
Coupling targetGetCoupling(Target? target, int index_) {
  final targetAddress = getAddress(target);
  return runNow([target], () => _targetGetCoupling(targetAddress, index_));
}

Coupling _targetGetCoupling(int targetAddress, int index_) {
  final arena = Arena();
  try {
    final targetNative = Pointer<Void>.fromAddress(targetAddress);
    final indexNative = checkRange(index_, 0, maxSize, 'index');
    final couplingNative = arena<native.Coupling>();
    check(native.targetGetCoupling(targetNative, indexNative, couplingNative));
    return Coupling.read(couplingNative.ref);
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*count` how many couplings the device has.
int targetGetCouplingCount(Target? target) {
  final targetAddress = getAddress(target);
  return runNow([target], () => _targetGetCouplingCount(targetAddress));
}

int _targetGetCouplingCount(int targetAddress) {
  final arena = Arena();
  try {
    final targetNative = Pointer<Void>.fromAddress(targetAddress);
    final countNative = arena<Size>();
    check(native.targetGetCouplingCount(targetNative, countNative));
    return countNative.value;
  } finally {
    arena.freeAll();
  }
}

/// Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
/// are. The array is the target's, and valid until the target is freed. On a failure neither is
/// written.
List<int> targetGetQubits(Target? target) {
  final targetAddress = getAddress(target);
  return runNow([target], () => _targetGetQubits(targetAddress));
}

List<int> _targetGetQubits(int targetAddress) {
  final arena = Arena();
  try {
    final targetNative = Pointer<Void>.fromAddress(targetAddress);
    final qubitsNative = arena<Pointer<Size>>();
    final qubitCountNative = arena<Size>();
    check(native.targetGetQubits(targetNative, qubitsNative, qubitCountNative));
    return readArray(qubitsNative.value, qubitCountNative.value, (index) => qubitsNative.value[index]);
  } finally {
    arena.freeAll();
  }
}

/// Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
/// has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
Target targetNew(int numQubits, List<Coupling> couplings, List<String?> basisGates) {
  return Target(runNow([], () => _targetNew(numQubits, couplings, basisGates)));
}

int _targetNew(int numQubits, List<Coupling> couplings, List<String?> basisGates) {
  final arena = Arena();
  try {
    final numQubitsNative = checkRange(numQubits, 0, maxSize, 'num_qubits');
    final couplingsNative = Coupling.copyAll(couplings, arena);
    final couplingCountNative = getLength('coupling_count', [couplings.length]);
    final basisGatesNative = arena.copyTexts(basisGates);
    final basisGateCountNative = getLength('basis_gate_count', [basisGates.length]);
    final targetNative = arena<Pointer<Void>>();
    check(native.targetNew(numQubitsNative, couplingsNative, couplingCountNative, basisGatesNative, basisGateCountNative, targetNative));
    return targetNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
/// with the gates of the device only, on qubits it couples.
///
/// `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
/// `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
/// `QRACE_INVALID_INPUT`.
Future<FittedCircuit> transpile(QuantumCircuit? circuit, Target? target, TranspileOptions? options) async {
  final circuitAddress = getAddress(circuit);
  final targetAddress = getAddress(target);
  final optionsAddress = getAddress(options);
  return FittedCircuit(await runApart([circuit, target, options], () => _transpile(circuitAddress, targetAddress, optionsAddress)));
}

int _transpile(int circuitAddress, int targetAddress, int optionsAddress) {
  final arena = Arena();
  try {
    final circuitNative = Pointer<Void>.fromAddress(circuitAddress);
    final targetNative = Pointer<Void>.fromAddress(targetAddress);
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final fittedNative = arena<Pointer<Void>>();
    check(native.transpile(circuitNative, targetNative, optionsNative, fittedNative));
    return fittedNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
/// layout that is chosen, and a reset of the qubits it uses at its start.
///
/// On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
/// is null.
TranspileOptions transpileOptionsNew() {
  return TranspileOptions(runNow([], () => _transpileOptionsNew()));
}

int _transpileOptionsNew() {
  final arena = Arena();
  try {
    final optionsNative = arena<Pointer<Void>>();
    check(native.transpileOptionsNew(optionsNative));
    return optionsNative.value.address;
  } finally {
    arena.freeAll();
  }
}

/// Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
void transpileOptionsSetInitialLayout(TranspileOptions? options, List<int> qubits) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _transpileOptionsSetInitialLayout(optionsAddress, qubits));
}

void _transpileOptionsSetInitialLayout(int optionsAddress, List<int> qubits) {
  final arena = Arena();
  try {
    final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
    final qubitsNative = arena.copySizes(qubits, 'qubits');
    final qubitCountNative = getLength('qubit_count', [qubits.length]);
    check(native.transpileOptionsSetInitialLayout(optionsNative, qubitsNative, qubitCountNative));
  } finally {
    arena.freeAll();
  }
}

/// Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
/// level.
void transpileOptionsSetOptimizationLevel(TranspileOptions? options, int level) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _transpileOptionsSetOptimizationLevel(optionsAddress, level));
}

void _transpileOptionsSetOptimizationLevel(int optionsAddress, int level) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final levelNative = checkRange(level, 0, 0xFF, 'level');
  check(native.transpileOptionsSetOptimizationLevel(optionsNative, levelNative));
}

/// Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
/// them as its last one left them.
void transpileOptionsSetShouldResetQubits(TranspileOptions? options, bool shouldResetQubits) {
  final optionsAddress = getAddress(options);
  return runNow([options], () => _transpileOptionsSetShouldResetQubits(optionsAddress, shouldResetQubits));
}

void _transpileOptionsSetShouldResetQubits(int optionsAddress, bool shouldResetQubits) {
  final optionsNative = Pointer<Void>.fromAddress(optionsAddress);
  final shouldResetQubitsNative = shouldResetQubits;
  check(native.transpileOptionsSetShouldResetQubits(optionsNative, shouldResetQubitsNative));
}

