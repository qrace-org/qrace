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

package qrace.generated;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BOOLEAN;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;
import static java.lang.foreign.ValueLayout.JAVA_SHORT;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;

/** The functions of qrace_ffi, version 2027.1.8. */
public final class QraceApi {
    /** The version of the library this was generated from. */
    public static final String VERSION = "2027.1.8";

    private QraceApi() {
    }

    /**
     * Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
     * inverse subtracts.
     *
     * The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
     * `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
     * qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
     * `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit adder(long numStateQubits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_adder(numStateQubits, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Cancels a booking of the backend that has not started.
     */
    public static void backendCancelBooking(QraceBackend backend, String bookingId) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            check(Native.qrace_backend_cancel_booking(backendNative, Memory.text(arena, bookingId)));
        }
    }

    /**
     * Moves a booking of the backend that has not started to other times, in seconds since 1970, in
     * UTC. One that cannot be moved there stays as it is.
     */
    public static void backendChangeBooking(QraceBackend backend, String bookingId, double startsAt, double endsAt) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            check(Native.qrace_backend_change_booking(backendNative, Memory.text(arena, bookingId), startsAt, endsAt));
        }
    }

    /**
     * Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
     * only the jobs of the token's user. The token must be for no project.
     *
     * On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
     * failure it is null.
     */
    public static String backendCreateBooking(QraceBackend backend, double startsAt, double endsAt) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment bookingIdNative = arena.allocate(8L, 8L);
            check(Native.qrace_backend_create_booking(backendNative, startsAt, endsAt, bookingIdNative));
            return takeText(bookingIdNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
     */
    public static QraceBookingRules backendGetBookingRules(QraceBackend backend) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment rulesNative = arena.allocate(QraceBookingRules.SIZE, QraceBookingRules.ALIGNMENT);
            check(Native.qrace_backend_get_booking_rules(backendNative, rulesNative));
            return QraceBookingRules.read(rulesNative, 0);
        }
    }

    /**
     * Asks the cloud for the bookings of the backend that have not ended, by when they start.
     *
     * On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
     */
    public static QraceBookings backendGetBookings(QraceBackend backend) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment bookingsNative = arena.allocate(8L, 8L);
            check(Native.qrace_backend_get_bookings(backendNative, bookingsNative));
            return new QraceBookings(bookingsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*info` what the server said of the backend when it was asked for it.
     */
    public static QraceBackendInfo backendGetInfo(QraceBackend backend) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment infoNative = arena.allocate(QraceBackendInfo.SIZE, QraceBackendInfo.ALIGNMENT);
            check(Native.qrace_backend_get_info(backendNative, infoNative));
            return QraceBackendInfo.read(infoNative, 0);
        }
    }

    /**
     * Asks the cloud for those bookings of the backend that are the token's user's own and have not
     * ended, by when they start.
     *
     * On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
     */
    public static QraceBookings backendGetMyBookings(QraceBackend backend) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment bookingsNative = arena.allocate(8L, 8L);
            check(Native.qrace_backend_get_my_bookings(backendNative, bookingsNative));
            return new QraceBookings(bookingsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the server for the gates of the backend and the qubits it couples, as its latest
     * calibration has them: what to transpile a circuit to before it is run.
     *
     * On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
     */
    public static QraceTarget backendGetTarget(QraceBackend backend) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment targetNative = arena.allocate(8L, 8L);
            check(Native.qrace_backend_get_target(backendNative, targetNative));
            return new QraceTarget(targetNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
     * default ones.
     *
     * Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
     * not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
     *
     * On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
     */
    public static QraceJob backendRun(QraceBackend backend, QraceCircuits circuits, QraceRunOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backend, circuits, options)) {
            MemorySegment backendNative = uses.getPointer(backend);
            MemorySegment circuitsNative = uses.getPointer(circuits);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment jobNative = arena.allocate(8L, 8L);
            check(Native.qrace_backend_run(backendNative, circuitsNative, optionsNative, jobNative));
            return new QraceJob(jobNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives the backend at `index`, from 0, as a handle of its own.
     *
     * On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
     */
    public static QraceBackend backendsGetBackend(QraceBackends backends, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backends)) {
            MemorySegment backendsNative = uses.getPointer(backends);
            MemorySegment backendNative = arena.allocate(8L, 8L);
            check(Native.qrace_backends_get_backend(backendsNative, index, backendNative));
            return new QraceBackend(backendNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*count` how many backends there are.
     */
    public static long backendsGetCount(QraceBackends backends) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(backends)) {
            MemorySegment backendsNative = uses.getPointer(backends);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_backends_get_count(backendsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*booking` the booking at `index`, from 0.
     */
    public static QraceBooking bookingsGetBooking(QraceBookings bookings, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(bookings)) {
            MemorySegment bookingsNative = uses.getPointer(bookings);
            MemorySegment bookingNative = arena.allocate(QraceBooking.SIZE, QraceBooking.ALIGNMENT);
            check(Native.qrace_bookings_get_booking(bookingsNative, index, bookingNative));
            return QraceBooking.read(bookingNative, 0);
        }
    }

    /**
     * Writes to `*count` how many bookings there are.
     */
    public static long bookingsGetCount(QraceBookings bookings) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(bookings)) {
            MemorySegment bookingsNative = uses.getPointer(bookings);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_bookings_get_count(bookingsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Adds a copy of a circuit to the end of the list.
     */
    public static void circuitsAdd(QraceCircuits circuits, QraceQuantumCircuit circuit) {
        try (Memory.Uses uses = new Memory.Uses(circuits, circuit)) {
            MemorySegment circuitsNative = uses.getPointer(circuits);
            MemorySegment circuitNative = uses.getPointer(circuit);
            check(Native.qrace_circuits_add(circuitsNative, circuitNative));
        }
    }

    /**
     * Makes a list of circuits, empty, to be sent as one job.
     *
     * On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
     */
    public static QraceCircuits circuitsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_circuits_new(circuitsNative));
            return new QraceCircuits(circuitsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
     * becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
     * lacks and the program uses.
     *
     * On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
     * program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
     * gate `QRACE_UNSUPPORTED`.
     */
    public static String convertQasm2(String qasm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment convertedNative = arena.allocate(8L, 8L);
            check(Native.qrace_convert_qasm2(Memory.text(arena, qasm), convertedNative));
            return takeText(convertedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
     * `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
     *
     * On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
     * and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
     */
    public static QraceCounts countsFromList(String[] keys, long[] values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment keysNative = Memory.allocate(arena, 8L, 8L, keys.length);
            for (int i = 0; i < keys.length; i++) {
                keysNative.set(ADDRESS, i * 8L, Memory.text(arena, keys[i]));
            }
            long keyCountNative = Memory.length("key_count", keys.length);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_LONG, i * 8L, values[i]);
            }
            long valueCountNative = Memory.length("value_count", values.length);
            MemorySegment countsNative = arena.allocate(8L, 8L);
            check(Native.qrace_counts_from_list(keysNative, keyCountNative, valuesNative, valueCountNative, countsNative));
            return new QraceCounts(countsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
     * as text: `00` before `01`.
     */
    public static QraceCount countsGet(QraceCounts counts, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(counts)) {
            MemorySegment countsNative = uses.getPointer(counts);
            MemorySegment entryNative = arena.allocate(QraceCount.SIZE, QraceCount.ALIGNMENT);
            check(Native.qrace_counts_get(countsNative, index, entryNative));
            return QraceCount.read(entryNative, 0);
        }
    }

    /**
     * Writes to `*count` how many keys the counts have: how many values of the bits were
     * measured, or how many operations of different names a circuit has.
     */
    public static long countsGetCount(QraceCounts counts) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(counts)) {
            MemorySegment countsNative = uses.getPointer(counts);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_counts_get_count(countsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
     * a register of bits. Each line ends with a line break.
     *
     * `options` is null, or how to draw it. On success `*drawing` is text to free with
     * `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
     * with both its sides.
     */
    public static String draw(QraceQuantumCircuit circuit, QraceDrawOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, options)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment drawingNative = arena.allocate(8L, 8L);
            check(Native.qrace_draw(circuitNative, optionsNative, drawingNative));
            return takeText(drawingNative.get(ADDRESS, 0));
        }
    }

    /**
     * Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
     * run side by side, in the colour that the name of the run has above the chart.
     *
     * `options` is null, or how to draw it. On success `*svg` is text to free with
     * `qrace_free_string`; on failure it is null.
     */
    public static String drawHistogramOfRunsSvg(QraceHistogramRuns runs, QraceHistogramOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(runs, options)) {
            MemorySegment runsNative = uses.getPointer(runs);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment svgNative = arena.allocate(8L, 8L);
            check(Native.qrace_draw_histogram_of_runs_svg(runsNative, optionsNative, svgNative));
            return takeText(svgNative.get(ADDRESS, 0));
        }
    }

    /**
     * Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
     * high as its count. It is one `&lt;svg&gt;` element that needs no other file.
     *
     * `options` is null, or how to draw it. On success `*svg` is text to free with
     * `qrace_free_string`; on failure it is null.
     */
    public static String drawHistogramSvg(QraceCounts counts, QraceHistogramOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(counts, options)) {
            MemorySegment countsNative = uses.getPointer(counts);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment svgNative = arena.allocate(8L, 8L);
            check(Native.qrace_draw_histogram_svg(countsNative, optionsNative, svgNative));
            return takeText(svgNative.get(ADDRESS, 0));
        }
    }

    /**
     * Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
     * has in it. It uses the package quantikz, of version 1 or later.
     *
     * `options` is null, or how to draw it. On success `*latex` is text to free with
     * `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
     * sides.
     */
    public static String drawLatex(QraceQuantumCircuit circuit, QraceLatexOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, options)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment latexNative = arena.allocate(8L, 8L);
            check(Native.qrace_draw_latex(circuitNative, optionsNative, latexNative));
            return takeText(latexNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
     *
     * On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
     * null.
     */
    public static QraceDrawOptions drawOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_draw_options_new(optionsNative));
            return new QraceDrawOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
     * `«`. A `fold` of -1 is for lines as long as the circuit.
     */
    public static void drawOptionsSetFold(QraceDrawOptions options, int fold) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_draw_options_set_fold(optionsNative, fold));
        }
    }

    /**
     * Draws a circuit as the text of an SVG file, for a page: one `&lt;svg&gt;` element that needs no
     * other file, with in each column what `qrace_draw` has in it.
     *
     * `options` is null, or how to draw it. On success `*svg` is text to free with
     * `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
     * with both its sides.
     */
    public static String drawSvg(QraceQuantumCircuit circuit, QraceSvgOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, options)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment svgNative = arena.allocate(8L, 8L);
            check(Native.qrace_draw_svg(circuitNative, optionsNative, svgNative));
            return takeText(svgNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
     * of `ry`: `2 * (reps + 1)` parameters for each qubit.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit efficientSu2(long numQubits, QraceEntanglement entanglement, long reps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_efficient_su2(numQubits, entanglement.value, reps, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
     * noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
     * they are many.
     *
     * `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
     * what it leaves is then the state after that. The observable is on every qubit of the circuit.
     */
    public static double estimateExpectationValue(QraceQuantumCircuit circuit, QraceSparsePauliOp observable, QraceSimulationOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, observable, options)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.qrace_estimate_expectation_value(circuitNative, observableNative, optionsNative, valueNative));
            return valueNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
     * is null. It may outlive the fitted circuit.
     */
    public static QraceQuantumCircuit fittedCircuitGetCircuit(QraceFittedCircuit fitted) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fitted)) {
            MemorySegment fittedNative = uses.getPointer(fitted);
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_fitted_circuit_get_circuit(fittedNative, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
     * and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
     * is freed. On a failure neither is written.
     */
    public static long[] fittedCircuitGetFinalLayout(QraceFittedCircuit fitted) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fitted)) {
            MemorySegment fittedNative = uses.getPointer(fitted);
            MemorySegment qubitsNative = arena.allocate(8L, 8L);
            MemorySegment qubitCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_fitted_circuit_get_final_layout(fittedNative, qubitsNative, qubitCountNative));
            long[] qubitsNativeRead = new long[Memory.count(qubitsNative.get(ADDRESS, 0), qubitCountNative.get(JAVA_LONG, 0))];
            MemorySegment qubitsNativeReadView = Memory.view(qubitsNative.get(ADDRESS, 0), qubitsNativeRead.length * 8L);
            for (int i = 0; i < qubitsNativeRead.length; i++) {
                qubitsNativeRead[i] = qubitsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return qubitsNativeRead;
        }
    }

    /**
     * Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
     * `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
     * freed. On a failure neither is written.
     */
    public static long[] fittedCircuitGetInitialLayout(QraceFittedCircuit fitted) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fitted)) {
            MemorySegment fittedNative = uses.getPointer(fitted);
            MemorySegment qubitsNative = arena.allocate(8L, 8L);
            MemorySegment qubitCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_fitted_circuit_get_initial_layout(fittedNative, qubitsNative, qubitCountNative));
            long[] qubitsNativeRead = new long[Memory.count(qubitsNative.get(ADDRESS, 0), qubitCountNative.get(JAVA_LONG, 0))];
            MemorySegment qubitsNativeReadView = Memory.view(qubitsNative.get(ADDRESS, 0), qubitsNativeRead.length * 8L);
            for (int i = 0; i < qubitsNativeRead.length; i++) {
                qubitsNativeRead[i] = qubitsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return qubitsNativeRead;
        }
    }

    /**
     * Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
     * indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
     * OpenQASM 3.
     *
     * On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
     */
    public static String formatQasm(String qasm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment formattedNative = arena.allocate(8L, 8L);
            check(Native.qrace_format_qasm(Memory.text(arena, qasm), formattedNative));
            return takeText(formattedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
     * counts them under. The circuit is the one that ran: that of a fitted circuit.
     *
     * On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
     * that is measured into and has no values, or not as many as the others, is
     * `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
     * measures is `QRACE_UNSUPPORTED`.
     */
    public static QraceCounts getCountsOfShots(QraceQuantumCircuit circuit, QraceMeasuredBits measured) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, measured)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment measuredNative = uses.getPointer(measured);
            MemorySegment countsNative = arena.allocate(8L, 8L);
            check(Native.qrace_get_counts_of_shots(circuitNative, measuredNative, countsNative));
            return new QraceCounts(countsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
     * mean over many shots, exactly.
     *
     * The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
     * and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
     */
    public static double getExpectationValue(QraceQuantumCircuit circuit, QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, observable)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.qrace_get_expectation_value(circuitNative, observableNative, valueNative));
            return valueNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Writes to `*value` the mean of an observable over the shots that were counted.
     *
     * The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
     * its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
     * the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
     */
    public static double getExpectationValueOfCounts(QraceCounts counts, QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(counts, observable)) {
            MemorySegment countsNative = uses.getPointer(counts);
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.qrace_get_expectation_value_of_counts(countsNative, observableNative, valueNative));
            return valueNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Works out how fast the value of an observable that a circuit is expected to measure grows with
     * each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
     * parameter is given one.
     *
     * The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
     * parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
     * the number of its parameters. On success `*gradient` is a handle to free with
     * `qrace_gradient_free`; on failure it is null.
     */
    public static QraceGradient getGradient(QraceQuantumCircuit circuit, String[] names, double[] values, QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, observable)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
            for (int i = 0; i < names.length; i++) {
                namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
            }
            long nameCountNative = Memory.length("name_count", names.length);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_DOUBLE, i * 8L, values[i]);
            }
            long valueCountNative = Memory.length("value_count", values.length);
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment gradientNative = arena.allocate(8L, 8L);
            check(Native.qrace_get_gradient(circuitNative, namesNative, nameCountNative, valuesNative, valueCountNative, observableNative, gradientNative));
            return new QraceGradient(gradientNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
     *
     * On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
     * null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
     * state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
     */
    public static QraceStatevector getStatevector(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment statevectorNative = arena.allocate(8L, 8L);
            check(Native.qrace_get_statevector(circuitNative, statevectorNative));
            return new QraceStatevector(statevectorNative.get(ADDRESS, 0));
        }
    }

    /**
     * The version of the library that is loaded, as `2027.1.8`. It may be another than the one a
     * program was compiled with.
     *
     * On success `*version` is text to free with `qrace_free_string`; on failure it is null.
     */
    public static String getVersion() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment versionNative = arena.allocate(8L, 8L);
            check(Native.qrace_get_version(versionNative));
            return takeText(versionNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
     * `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
     * freed. On a failure neither is written.
     */
    public static double[] gradientGetValues(QraceGradient gradient) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(gradient)) {
            MemorySegment gradientNative = uses.getPointer(gradient);
            MemorySegment valuesNative = arena.allocate(8L, 8L);
            MemorySegment valueCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_gradient_get_values(gradientNative, valuesNative, valueCountNative));
            double[] valuesNativeRead = new double[Memory.count(valuesNative.get(ADDRESS, 0), valueCountNative.get(JAVA_LONG, 0))];
            MemorySegment valuesNativeReadView = Memory.view(valuesNative.get(ADDRESS, 0), valuesNativeRead.length * 8L);
            for (int i = 0; i < valuesNativeRead.length; i++) {
                valuesNativeRead[i] = valuesNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            return valuesNativeRead;
        }
    }

    /**
     * Makes one step of a search: `oracle`, and then what turns the state about the one the search
     * starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
     * it is null.
     *
     * The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
     * says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit groverOperator(QraceQuantumCircuit oracle, QraceQuantumCircuit statePreparation) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(oracle, statePreparation)) {
            MemorySegment oracleNative = uses.getPointer(oracle);
            MemorySegment statePreparationNative = uses.getPointer(statePreparation);
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_grover_operator(oracleNative, statePreparationNative, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the circuit that turns the sign of the amplitude of each marked value, and of no
     * other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
     * 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit groverOracle(String[] markedStates) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment markedStatesNative = Memory.allocate(arena, 8L, 8L, markedStates.length);
            for (int i = 0; i < markedStates.length; i++) {
                markedStatesNative.set(ADDRESS, i * 8L, Memory.text(arena, markedStates[i]));
            }
            long markedStateCountNative = Memory.length("marked_state_count", markedStates.length);
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_grover_oracle(markedStatesNative, markedStateCountNative, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the options a histogram has unless told otherwise: its own size, for a light page.
     *
     * On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
     * is null.
     */
    public static QraceHistogramOptions histogramOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_histogram_options_new(optionsNative));
            return new QraceHistogramOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
     * is not above 0, or is above 1000, is refused.
     */
    public static void histogramOptionsSetScale(QraceHistogramOptions options, double scale) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_histogram_options_set_scale(optionsNative, scale));
        }
    }

    /**
     * Sets whether a bar is as high as the part of the shots that had its key, and not as their
     * count.
     */
    public static void histogramOptionsSetShouldShowProbabilities(QraceHistogramOptions options, boolean shouldShowProbabilities) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_histogram_options_set_should_show_probabilities(optionsNative, shouldShowProbabilities));
        }
    }

    /**
     * Sets whether the chart is for a light page or a dark one.
     */
    public static void histogramOptionsSetTheme(QraceHistogramOptions options, QraceTheme theme) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_histogram_options_set_theme(optionsNative, theme.value));
        }
    }

    /**
     * Adds a copy of what a run counted to the end of the list, with the name it has in the chart.
     */
    public static void histogramRunsAdd(QraceHistogramRuns runs, String name, QraceCounts counts) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(runs, counts)) {
            MemorySegment runsNative = uses.getPointer(runs);
            MemorySegment countsNative = uses.getPointer(counts);
            check(Native.qrace_histogram_runs_add(runsNative, Memory.text(arena, name), countsNative));
        }
    }

    /**
     * Makes a list of runs, empty, to be drawn in one chart.
     *
     * On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
     */
    public static QraceHistogramRuns histogramRunsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment runsNative = arena.allocate(8L, 8L);
            check(Native.qrace_histogram_runs_new(runsNative));
            return new QraceHistogramRuns(runsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
     * many there are. Those an `if_else` reads come before them, and one may come twice.
     *
     * The array is the instructions', valid until they are freed.
     */
    public static long[] instructionsGetClbits(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment clbitsNative = arena.allocate(8L, 8L);
            MemorySegment clbitCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_clbits(instructionsNative, index, clbitsNative, clbitCountNative));
            long[] clbitsNativeRead = new long[Memory.count(clbitsNative.get(ADDRESS, 0), clbitCountNative.get(JAVA_LONG, 0))];
            MemorySegment clbitsNativeReadView = Memory.view(clbitsNative.get(ADDRESS, 0), clbitsNativeRead.length * 8L);
            for (int i = 0; i < clbitsNativeRead.length; i++) {
                clbitsNativeRead[i] = clbitsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return clbitsNativeRead;
        }
    }

    /**
     * Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
     * how many there are: none for any other instruction.
     *
     * The array is the instructions', valid until they are freed.
     */
    public static long[] instructionsGetConditionClbits(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment clbitsNative = arena.allocate(8L, 8L);
            MemorySegment clbitCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_condition_clbits(instructionsNative, index, clbitsNative, clbitCountNative));
            long[] clbitsNativeRead = new long[Memory.count(clbitsNative.get(ADDRESS, 0), clbitCountNative.get(JAVA_LONG, 0))];
            MemorySegment clbitsNativeReadView = Memory.view(clbitsNative.get(ADDRESS, 0), clbitsNativeRead.length * 8L);
            for (int i = 0; i < clbitsNativeRead.length; i++) {
                clbitsNativeRead[i] = clbitsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return clbitsNativeRead;
        }
    }

    /**
     * Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
     * `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
     * number. For any other number the `else` is done.
     *
     * The array is the instructions', valid until they are freed.
     */
    public static long[] instructionsGetConditionValues(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment valuesNative = arena.allocate(8L, 8L);
            MemorySegment valueCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_condition_values(instructionsNative, index, valuesNative, valueCountNative));
            long[] valuesNativeRead = new long[Memory.count(valuesNative.get(ADDRESS, 0), valueCountNative.get(JAVA_LONG, 0))];
            MemorySegment valuesNativeReadView = Memory.view(valuesNative.get(ADDRESS, 0), valuesNativeRead.length * 8L);
            for (int i = 0; i < valuesNativeRead.length; i++) {
                valuesNativeRead[i] = valuesNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return valuesNativeRead;
        }
    }

    /**
     * Writes to `*count` how many instructions there are.
     */
    public static long instructionsGetCount(QraceInstructions instructions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_count(instructionsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
     * without an `else`, or for one that is no `if_else`.
     *
     * On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
     * is null.
     */
    public static QraceInstructions instructionsGetElseBlock(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment blockNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_else_block(instructionsNative, index, blockNative));
            return new QraceInstructions(blockNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
     * no `if_else`.
     *
     * On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
     * is null.
     */
    public static QraceInstructions instructionsGetIfBlock(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment blockNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_if_block(instructionsNative, index, blockNative));
            return new QraceInstructions(blockNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
     * `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
     *
     * It is zero-terminated text the instructions own, valid until they are freed.
     */
    public static String instructionsGetName(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment nameNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_name(instructionsNative, index, nameNative));
            return Memory.readText(nameNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
     * there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
     * `set_bit` gives a bit.
     *
     * The array is the instructions', valid until they are freed.
     */
    public static double[] instructionsGetParams(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment paramsNative = arena.allocate(8L, 8L);
            MemorySegment paramCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_params(instructionsNative, index, paramsNative, paramCountNative));
            double[] paramsNativeRead = new double[Memory.count(paramsNative.get(ADDRESS, 0), paramCountNative.get(JAVA_LONG, 0))];
            MemorySegment paramsNativeReadView = Memory.view(paramsNative.get(ADDRESS, 0), paramsNativeRead.length * 8L);
            for (int i = 0; i < paramsNativeRead.length; i++) {
                paramsNativeRead[i] = paramsNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            return paramsNativeRead;
        }
    }

    /**
     * Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
     * many there are. The controls of a gate come first, and one of an `if_else` may come twice.
     *
     * The array is the instructions', valid until they are freed.
     */
    public static long[] instructionsGetQubits(QraceInstructions instructions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment qubitsNative = arena.allocate(8L, 8L);
            MemorySegment qubitCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_instructions_get_qubits(instructionsNative, index, qubitsNative, qubitCountNative));
            long[] qubitsNativeRead = new long[Memory.count(qubitsNative.get(ADDRESS, 0), qubitCountNative.get(JAVA_LONG, 0))];
            MemorySegment qubitsNativeReadView = Memory.view(qubitsNative.get(ADDRESS, 0), qubitsNativeRead.length * 8L);
            for (int i = 0; i < qubitsNativeRead.length; i++) {
                qubitsNativeRead[i] = qubitsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return qubitsNativeRead;
        }
    }

    /**
     * Asks the backend to cancel the job.
     */
    public static void jobCancel(QraceJob job) {
        try (Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            check(Native.qrace_job_cancel(jobNative));
        }
    }

    /**
     * Writes to `*info` how the job was measured.
     */
    public static QraceJobDataInfo jobDataGetInfo(QraceJobData data) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(data)) {
            MemorySegment dataNative = uses.getPointer(data);
            MemorySegment infoNative = arena.allocate(QraceJobDataInfo.SIZE, QraceJobDataInfo.ALIGNMENT);
            check(Native.qrace_job_data_get_info(dataNative, infoNative));
            return QraceJobDataInfo.read(infoNative, 0);
        }
    }

    /**
     * Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
     * circuit come first, in the order they were made.
     */
    public static QraceMeasurement jobDataGetMeasurement(QraceJobData data, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(data)) {
            MemorySegment dataNative = uses.getPointer(data);
            MemorySegment measurementNative = arena.allocate(QraceMeasurement.SIZE, QraceMeasurement.ALIGNMENT);
            check(Native.qrace_job_data_get_measurement(dataNative, index, measurementNative));
            return QraceMeasurement.read(measurementNative, 0);
        }
    }

    /**
     * Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
     * at `QRACE_MEAS_RAW`, the signal at each nanosecond.
     *
     * `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
     * the data are freed.
     */
    public static QraceComplex[] jobDataGetPoints(QraceJobData data, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(data)) {
            MemorySegment dataNative = uses.getPointer(data);
            MemorySegment pointsNative = arena.allocate(8L, 8L);
            MemorySegment pointCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_data_get_points(dataNative, index, pointsNative, pointCountNative));
            QraceComplex[] pointsNativeRead = new QraceComplex[Memory.count(pointsNative.get(ADDRESS, 0), pointCountNative.get(JAVA_LONG, 0))];
            MemorySegment pointsNativeReadView = Memory.view(pointsNative.get(ADDRESS, 0), pointsNativeRead.length * QraceComplex.SIZE);
            for (int i = 0; i < pointsNativeRead.length; i++) {
                pointsNativeRead[i] = QraceComplex.read(pointsNativeReadView, i * QraceComplex.SIZE);
            }
            return pointsNativeRead;
        }
    }

    /**
     * Reads a file that `qrace_job_save_data` wrote.
     *
     * On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
     */
    public static QraceJobData jobDataRead(String path) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment dataNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_data_read(Memory.text(arena, path), dataNative));
            return new QraceJobData(dataNative.get(ADDRESS, 0));
        }
    }

    /**
     * Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
     * the points that the bits were worked out from.
     *
     * On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
     */
    public static QraceJobData jobGetData(QraceJob job) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            MemorySegment dataNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_get_data(jobNative, dataNative));
            return new QraceJobData(dataNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
     *
     * It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
     */
    public static String jobGetId(QraceJob job) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            MemorySegment jobIdNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_get_id(jobNative, jobIdNative));
            return Memory.readText(jobIdNative.get(ADDRESS, 0));
        }
    }

    /**
     * Waits until the job has ended, and gives what its circuits measured. A job that failed or was
     * cancelled is refused with the reason.
     *
     * On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
     */
    public static QraceJobResult jobGetResult(QraceJob job) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            MemorySegment resultNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_get_result(jobNative, resultNative));
            return new QraceJobResult(resultNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the server how far the job is, and writes it to `*job_status`.
     */
    public static QraceJobStatus jobGetStatus(QraceJob job) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            MemorySegment jobStatusNative = arena.allocate(4L, 4L);
            check(Native.qrace_job_get_status(jobNative, jobStatusNative));
            return QraceJobStatus.of(jobStatusNative.get(JAVA_INT, 0));
        }
    }

    /**
     * Writes to `*count` how many circuits the job had.
     */
    public static long jobResultGetCircuitCount(QraceJobResult result) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_result_get_circuit_count(resultNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
     * counts at `QRACE_MEAS_CLASSIFIED` only.
     *
     * On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
     */
    public static QraceCounts jobResultGetCounts(QraceJobResult result, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment countsNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_result_get_counts(resultNative, index, countsNative));
            return new QraceCounts(countsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*meas_level` how far the backend worked out what it measured.
     */
    public static QraceMeasLevel jobResultGetMeasLevel(QraceJobResult result) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment measLevelNative = arena.allocate(4L, 4L);
            check(Native.qrace_job_result_get_meas_level(resultNative, measLevelNative));
            return QraceMeasLevel.of(measLevelNative.get(JAVA_INT, 0));
        }
    }

    /**
     * Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
     * measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
     */
    public static long jobResultGetMeasuredBitCount(QraceJobResult result, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_result_get_measured_bit_count(resultNative, index, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
     * for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
     *
     * On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
     */
    public static String jobResultGetMemory(QraceJobResult result, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment memoryNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_result_get_memory(resultNative, index, memoryNative));
            return takeText(memoryNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
     * at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
     * signal at each nanosecond.
     *
     * `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
     * until the result is freed.
     */
    public static QraceComplex[] jobResultGetPoints(QraceJobResult result, long index, long measuredBit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment pointsNative = arena.allocate(8L, 8L);
            MemorySegment pointCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_result_get_points(resultNative, index, measuredBit, pointsNative, pointCountNative));
            QraceComplex[] pointsNativeRead = new QraceComplex[Memory.count(pointsNative.get(ADDRESS, 0), pointCountNative.get(JAVA_LONG, 0))];
            MemorySegment pointsNativeReadView = Memory.view(pointsNative.get(ADDRESS, 0), pointsNativeRead.length * QraceComplex.SIZE);
            for (int i = 0; i < pointsNativeRead.length; i++) {
                pointsNativeRead[i] = QraceComplex.read(pointsNativeReadView, i * QraceComplex.SIZE);
            }
            return pointsNativeRead;
        }
    }

    /**
     * Writes to `*shots` how many times each circuit was run.
     */
    public static long jobResultGetShots(QraceJobResult result) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment shotsNative = arena.allocate(8L, 8L);
            check(Native.qrace_job_result_get_shots(resultNative, shotsNative));
            return shotsNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Waits until the job has ended, and saves the file of all that it measured, over any file at
     * `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
     */
    public static void jobSaveData(QraceJob job, String path) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            check(Native.qrace_job_save_data(jobNative, Memory.text(arena, path)));
        }
    }

    /**
     * Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
     * is then. A job that has not ended is no failure: it may be waited for again.
     */
    public static QraceJobStatus jobWait(QraceJob job, double timeout) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(job)) {
            MemorySegment jobNative = uses.getPointer(job);
            MemorySegment jobStatusNative = arena.allocate(4L, 4L);
            check(Native.qrace_job_wait(jobNative, timeout, jobStatusNative));
            return QraceJobStatus.of(jobStatusNative.get(JAVA_INT, 0));
        }
    }

    /**
     * Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
     *
     * On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
     * null.
     */
    public static QraceLatexOptions latexOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_latex_options_new(optionsNative));
            return new QraceLatexOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
     * marked with `…`. A `fold` of -1 is for one row as long as the circuit.
     */
    public static void latexOptionsSetFold(QraceLatexOptions options, int fold) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_latex_options_set_fold(optionsNative, fold));
        }
    }

    /**
     * Makes measured bits with no bit in them.
     *
     * On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
     * is null.
     */
    public static QraceMeasuredBits measuredBitsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment measuredNative = arena.allocate(8L, 8L);
            check(Native.qrace_measured_bits_new(measuredNative));
            return new QraceMeasuredBits(measuredNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
     * it, shot by shot, as qrace-control gives it. The bits take a copy.
     */
    public static void measuredBitsSet(QraceMeasuredBits measured, String name, double[] values) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(measured)) {
            MemorySegment measuredNative = uses.getPointer(measured);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_DOUBLE, i * 8L, values[i]);
            }
            long valueCountNative = Memory.length("value_count", values.length);
            check(Native.qrace_measured_bits_set(measuredNative, Memory.text(arena, name), valuesNative, valueCountNative));
        }
    }

    /**
     * Gives the state after the measurement, as one of its own.
     *
     * On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
     * measured state; on failure it is null.
     */
    public static QraceStatevector measuredStateGetStatevector(QraceMeasuredState measured) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(measured)) {
            MemorySegment measuredNative = uses.getPointer(measured);
            MemorySegment statevectorNative = arena.allocate(8L, 8L);
            check(Native.qrace_measured_state_get_statevector(measuredNative, statevectorNative));
            return new QraceStatevector(statevectorNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
     * the last character. On failure `*value` is null.
     */
    public static String measuredStateGetValue(QraceMeasuredState measured) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(measured)) {
            MemorySegment measuredNative = uses.getPointer(measured);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.qrace_measured_state_get_value(measuredNative, valueNative));
            return takeText(valueNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
     * stay.
     *
     * The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
     * `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
     * is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit multiplier(long numStateQubits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_multiplier(numStateQubits, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
     * the one added last counts.
     *
     * `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
     * that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
     * for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
     * no local noise of its own.
     */
    public static void noiseModelAddLocal(QraceNoiseModel noise, String gate, long[] qubits, QraceNoiseModel local) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(noise, local)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment localNative = uses.getPointer(local);
            check(Native.qrace_noise_model_add_local(noiseNative, Memory.text(arena, gate), qubitsNative, qubitCountNative, localNative));
        }
    }

    /**
     * Makes a noise model without noise, to set the noise of.
     *
     * On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
     */
    public static QraceNoiseModel noiseModelNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment noiseNative = arena.allocate(8L, 8L);
            check(Native.qrace_noise_model_new(noiseNative));
            return new QraceNoiseModel(noiseNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the chance that a gate flips a qubit it is on: an X after it.
     */
    public static void noiseModelSetBitFlip(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_bit_flip(noiseNative, chance));
        }
    }

    /**
     * Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
     */
    public static void noiseModelSetDepolarizing(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_depolarizing(noiseNative, chance));
        }
    }

    /**
     * Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
     * nothing on each, and not nothing on both. Each of these 15 is as likely.
     */
    public static void noiseModelSetDepolarizingPair(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_depolarizing_pair(noiseNative, chance));
        }
    }

    /**
     * Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
     * for each of its qubits.
     */
    public static void noiseModelSetDepolarizingTwoQubit(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_depolarizing_two_qubit(noiseNative, chance));
        }
    }

    /**
     * Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
     */
    public static void noiseModelSetPhaseFlip(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_phase_flip(noiseNative, chance));
        }
    }

    /**
     * Sets the chance that a qubit at 0 is read as 1.
     */
    public static void noiseModelSetReadout0As1(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_readout_0_as_1(noiseNative, chance));
        }
    }

    /**
     * Sets the chance that a qubit at 1 is read as 0.
     */
    public static void noiseModelSetReadout1As0(QraceNoiseModel noise, double chance) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_readout_1_as_0(noiseNative, chance));
        }
    }

    /**
     * Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
     * three times are in seconds.
     *
     * `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
     * the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
     * long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
     */
    public static void noiseModelSetRelaxation(QraceNoiseModel noise, double t1, double t2, double gateSeconds) {
        try (Memory.Uses uses = new Memory.Uses(noise)) {
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_noise_model_set_relaxation(noiseNative, t1, t2, gateSeconds));
        }
    }

    /**
     * Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
     * measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
     * search starts from every value alike. More steps than this make it less likely again.
     *
     * More than 52 qubits are `QRACE_UNSUPPORTED`.
     */
    public static long optimalNumIterations(long numSolutions, long numQubits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment numIterationsNative = arena.allocate(4L, 4L);
            check(Native.qrace_optimal_num_iterations(numSolutions, numQubits, numIterationsNative));
            return Integer.toUnsignedLong(numIterationsNative.get(JAVA_INT, 0));
        }
    }

    /**
     * Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
     * by a part `φ` of a whole turn and changes in no other way.
     *
     * The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
     * divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
     * The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
     * and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
     * `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit phaseEstimation(long numEvaluationQubits, QraceQuantumCircuit unitary) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(unitary)) {
            MemorySegment unitaryNative = uses.getPointer(unitary);
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_phase_estimation(numEvaluationQubits, unitaryNative, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
     * value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
     *
     * The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
     * than 16 qubits is `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit prepareState(QraceComplex[] amplitudes) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment amplitudesNative = Memory.allocate(arena, QraceComplex.SIZE, QraceComplex.ALIGNMENT, amplitudes.length);
            for (int i = 0; i < amplitudes.length; i++) {
                amplitudes[i].write(amplitudesNative, i * QraceComplex.SIZE, arena);
            }
            long amplitudeCountNative = Memory.length("amplitude_count", amplitudes.length);
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_prepare_state(amplitudesNative, amplitudeCountNative, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*count` how many projects there are.
     */
    public static long projectsGetCount(QraceProjects projects) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(projects)) {
            MemorySegment projectsNative = uses.getPointer(projects);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_projects_get_count(projectsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*project` the project at `index`, from 0.
     */
    public static QraceProject projectsGetProject(QraceProjects projects, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(projects)) {
            MemorySegment projectsNative = uses.getPointer(projects);
            MemorySegment projectNative = arena.allocate(QraceProject.SIZE, QraceProject.ALIGNMENT);
            check(Native.qrace_projects_get_project(projectsNative, index, projectNative));
            return QraceProject.read(projectNative, 0);
        }
    }

    /**
     * Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
     * read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
     * for no project.
     *
     * On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
     * failure it is null.
     */
    public static String providerCreateTimeRequest(QraceProvider provider, String projectId, double qpuSeconds, String reason) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment requestIdNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_create_time_request(providerNative, Memory.text(arena, projectId), qpuSeconds, Memory.text(arena, reason), requestIdNative));
            return takeText(requestIdNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the server for the quantum computer of a name.
     *
     * On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
     */
    public static QraceBackend providerGetBackend(QraceProvider provider, String name) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment backendNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_get_backend(providerNative, Memory.text(arena, name), backendNative));
            return new QraceBackend(backendNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the server for the quantum computers it knows, those that are offline too.
     *
     * On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
     */
    public static QraceBackends providerGetBackends(QraceProvider provider) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment backendsNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_get_backends(providerNative, backendsNative));
            return new QraceBackends(backendsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
     * finds are that user's alone. It is for a program that sends jobs for others, as a server does.
     * `provider` must have been made with a key.
     *
     * On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
     */
    public static QraceProvider providerGetForUser(QraceProvider provider, String user) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment userProviderNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_get_for_user(providerNative, Memory.text(arena, user), userProviderNative));
            return new QraceProvider(userProviderNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the server for a job that was sent before, by its id, from this program or another. The
     * bits of its counts are in one register, as the server does not know the names of others.
     *
     * On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
     */
    public static QraceJob providerGetJob(QraceProvider provider, String jobId) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment jobNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_get_job(providerNative, Memory.text(arena, jobId), jobNative));
            return new QraceJob(jobNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the cloud for the projects of the token's user, by name. The token must be for no project.
     *
     * On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
     */
    public static QraceProjects providerGetProjects(QraceProvider provider) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment projectsNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_get_projects(providerNative, projectsNative));
            return new QraceProjects(projectsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
     * must be for no project.
     *
     * On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
     */
    public static QraceRequests providerGetRequests(QraceProvider provider) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(provider)) {
            MemorySegment providerNative = uses.getPointer(provider);
            MemorySegment requestsNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_get_requests(providerNative, requestsNative));
            return new QraceRequests(requestsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
     * that its page Tokens gave. Nothing is sent yet.
     *
     * On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
     */
    public static QraceProvider providerNew(String url, String token) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment providerNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_new(Memory.text(arena, url), Memory.text(arena, token), providerNative));
            return new QraceProvider(providerNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
     * between. The admin of the runner must have registered the public key of `client`; `key_file`
     * is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
     * that not every user of this computer can read. The key signs each request and is never sent.
     * Nothing is sent yet.
     *
     * On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
     */
    public static QraceProvider providerNewWithKey(String url, String client, String keyFile) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment providerNative = arena.allocate(8L, 8L);
            check(Native.qrace_provider_new_with_key(Memory.text(arena, url), Memory.text(arena, client), Memory.text(arena, keyFile), providerNative));
            return new QraceProvider(providerNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
     * times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
     *
     * Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
     * cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
     * is `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit qaoaAnsatz(QraceSparsePauliOp costOperator, long reps) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(costOperator)) {
            MemorySegment costOperatorNative = uses.getPointer(costOperator);
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_qaoa_ansatz(costOperatorNative, reps, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
     * `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
     * `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit qft(long numQubits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_qft(numQubits, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Adds `size` bits under a name. They are numbered after the bits there are.
     */
    public static void quantumCircuitAddClassicalRegister(QraceQuantumCircuit circuit, long size, String name) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            check(Native.qrace_quantum_circuit_add_classical_register(circuitNative, size, Memory.text(arena, name)));
        }
    }

    /**
     * Adds `size` qubits under a name. They are numbered after the qubits there are.
     */
    public static void quantumCircuitAddQuantumRegister(QraceQuantumCircuit circuit, long size, String name) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            check(Native.qrace_quantum_circuit_add_quantum_register(circuitNative, size, Memory.text(arena, name)));
        }
    }

    /**
     * Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
     * what the `h`, `cx` and `rz` of a wrapper call.
     *
     * `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
     * order: controls before targets. `rz` is `("rz", &amp;phi, 1, &amp;qubit, 1)`.
     */
    public static void quantumCircuitAppend(QraceQuantumCircuit circuit, String name, double[] params, long[] qubits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment paramsNative = Memory.allocate(arena, 8L, 8L, params.length);
            for (int i = 0; i < params.length; i++) {
                paramsNative.set(JAVA_DOUBLE, i * 8L, params[i]);
            }
            long paramCountNative = Memory.length("param_count", params.length);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            check(Native.qrace_quantum_circuit_append(circuitNative, Memory.text(arena, name), paramsNative, paramCountNative, qubitsNative, qubitCountNative));
        }
    }

    /**
     * Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
     * `2 * theta + pi / 2`.
     *
     * A name in `params` that the program does not have is a new parameter of the circuit, for
     * `qrace_quantum_circuit_assign_parameters` to give a value.
     */
    public static void quantumCircuitAppendExpressions(QraceQuantumCircuit circuit, String name, String[] params, long[] qubits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment paramsNative = Memory.allocate(arena, 8L, 8L, params.length);
            for (int i = 0; i < params.length; i++) {
                paramsNative.set(ADDRESS, i * 8L, Memory.text(arena, params[i]));
            }
            long paramCountNative = Memory.length("param_count", params.length);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            check(Native.qrace_quantum_circuit_append_expressions(circuitNative, Memory.text(arena, name), paramsNative, paramCountNative, qubitsNative, qubitCountNative));
        }
    }

    /**
     * Makes the circuit with parameters given values: `values[i]` is for the parameter
     * `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
     *
     * An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
     * `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
     * name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
     * that are not as many.
     */
    public static QraceQuantumCircuit quantumCircuitAssignParameters(QraceQuantumCircuit circuit, String[] names, double[] values) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
            for (int i = 0; i < names.length; i++) {
                namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
            }
            long nameCountNative = Memory.length("name_count", names.length);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_DOUBLE, i * 8L, values[i]);
            }
            long valueCountNative = Memory.length("value_count", values.length);
            MemorySegment assignedNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_assign_parameters(circuitNative, namesNative, nameCountNative, valuesNative, valueCountNative, assignedNative));
            return new QraceQuantumCircuit(assignedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Keeps what is before it on these qubits apart from what is after it, in a drawing and when
     * gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
     */
    public static void quantumCircuitBarrier(QraceQuantumCircuit circuit, long[] qubits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            check(Native.qrace_quantum_circuit_barrier(circuitNative, qubitsNative, qubitCountNative));
        }
    }

    /**
     * Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
     * bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
     * bits.
     *
     * `circuit` keeps its program and its parameters. `other` is written as the instructions it
     * comes to, so its parameters need values. On success `*composed` is a handle to free with
     * `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
     * `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
     */
    public static QraceQuantumCircuit quantumCircuitCompose(QraceQuantumCircuit circuit, QraceQuantumCircuit other, long[] qubits, long[] clbits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, other)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment otherNative = uses.getPointer(other);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment clbitsNative = Memory.allocate(arena, 8L, 8L, clbits.length);
            for (int i = 0; i < clbits.length; i++) {
                clbitsNative.set(JAVA_LONG, i * 8L, clbits[i]);
            }
            long clbitCountNative = Memory.length("clbit_count", clbits.length);
            MemorySegment composedNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_compose(circuitNative, otherNative, qubitsNative, qubitCountNative, clbitsNative, clbitCountNative, composedNative));
            return new QraceQuantumCircuit(composedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
     * They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
     * bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
     *
     * On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
     * is null.
     */
    public static QraceQuantumCircuit quantumCircuitControl(QraceQuantumCircuit circuit, long numCtrlQubits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment controlledNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_control(circuitNative, numCtrlQubits, controlledNative));
            return new QraceQuantumCircuit(controlledNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a circuit that is the same as another, and apart from it: a change to one is no change
     * to the other. One may then be simulated on a thread while the other is added to.
     *
     * On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit quantumCircuitCopy(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment copyNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_copy(circuitNative, copyNative));
            return new QraceQuantumCircuit(copyNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
     * `measure`. A barrier is counted too. The circuit is evaluated for it.
     *
     * On success `*counts` is a handle to read as the counts of a simulation are and to free with
     * `qrace_counts_free`; on failure it is null.
     */
    public static QraceCounts quantumCircuitCountOps(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment countsNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_count_ops(circuitNative, countsNative));
            return new QraceCounts(countsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
     * `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
     */
    public static void quantumCircuitDelay(QraceQuantumCircuit circuit, double duration, long[] qubits, String unit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            check(Native.qrace_quantum_circuit_delay(circuitNative, duration, qubitsNative, qubitCountNative, Memory.text(arena, unit)));
        }
    }

    /**
     * Writes to `*depth` how many steps the circuit takes if operations on different qubits are
     * done at once: the longest row of operations that each wait for the one before. A barrier is
     * no step.
     *
     * The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
     * drawn.
     */
    public static long quantumCircuitDepth(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment depthNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_depth(circuitNative, depthNative));
            return depthNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
     * is read too, converted first as `qrace_convert_qasm2` converts one.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit quantumCircuitFromQasm(String qasm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_from_qasm(Memory.text(arena, qasm), circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
     * from beside it, and its statements are part of the circuit.
     *
     * `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
     * `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
     * line and column of the `include`, and its message names the file and the place in it. A
     * program that holds a zero byte, where a text of C ends, is refused.
     */
    public static QraceQuantumCircuit quantumCircuitFromQasmFile(String path) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_from_qasm_file(Memory.text(arena, path), circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
     * of their bits.
     */
    public static QraceRegister quantumCircuitGetCreg(QraceQuantumCircuit circuit, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment cregNative = arena.allocate(QraceRegister.SIZE, QraceRegister.ALIGNMENT);
            check(Native.qrace_quantum_circuit_get_creg(circuitNative, index, cregNative));
            return QraceRegister.read(cregNative, 0);
        }
    }

    /**
     * Writes to `*count` how many classical registers the circuit has.
     */
    public static long quantumCircuitGetCregCount(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_get_creg_count(circuitNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
     * the gates of `stdgates.inc`, and its angles are worked out.
     *
     * On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
     * null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
     * anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
     */
    public static QraceInstructions quantumCircuitGetInstructions(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment instructionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_get_instructions(circuitNative, instructionsNative));
            return new QraceInstructions(instructionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
     * order the program declares them.
     *
     * The name is zero-terminated text the circuit owns: do not free it. It is valid until the
     * circuit is freed.
     */
    public static String quantumCircuitGetParameter(QraceQuantumCircuit circuit, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment nameNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_get_parameter(circuitNative, index, nameNative));
            return Memory.readText(nameNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*count` how many parameters the circuit has: the inputs of its program that are
     * yet to be given a value, as `input float theta;`.
     */
    public static long quantumCircuitGetParameterCount(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_get_parameter_count(circuitNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
     * of their qubits: those of a program that names hardware qubits come first, `$0` and up.
     */
    public static QraceRegister quantumCircuitGetQreg(QraceQuantumCircuit circuit, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment qregNative = arena.allocate(QraceRegister.SIZE, QraceRegister.ALIGNMENT);
            check(Native.qrace_quantum_circuit_get_qreg(circuitNative, index, qregNative));
            return QraceRegister.read(qregNative, 0);
        }
    }

    /**
     * Writes to `*count` how many quantum registers the circuit has.
     */
    public static long quantumCircuitGetQregCount(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_get_qreg_count(circuitNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
     * measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
     *
     * On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
     * is null.
     */
    public static QraceQuantumCircuit quantumCircuitInverse(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment inverseNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_inverse(circuitNative, inverseNative));
            return new QraceQuantumCircuit(inverseNative.get(ADDRESS, 0));
        }
    }

    /**
     * Measures a qubit into a bit.
     */
    public static void quantumCircuitMeasure(QraceQuantumCircuit circuit, long qubit, long clbit) {
        try (Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            check(Native.qrace_quantum_circuit_measure(circuitNative, qubit, clbit));
        }
    }

    /**
     * Measures every qubit into a new register of bits, `meas`, after a barrier.
     */
    public static void quantumCircuitMeasureAll(QraceQuantumCircuit circuit) {
        try (Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            check(Native.qrace_quantum_circuit_measure_all(circuitNative));
        }
    }

    /**
     * Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
     * `c`, with the gates of `stdgates.inc`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
     */
    public static QraceQuantumCircuit quantumCircuitNew(long numQubits, long numClbits) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_new(numQubits, numClbits, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*num_clbits` how many bits the circuit has.
     */
    public static long quantumCircuitNumClbits(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment numClbitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_num_clbits(circuitNative, numClbitsNative));
            return numClbitsNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*num_qubits` how many qubits the circuit has.
     */
    public static long quantumCircuitNumQubits(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment numQubitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_num_qubits(circuitNative, numQubitsNative));
            return numQubitsNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
     * more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
     *
     * On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
     * is null.
     */
    public static QraceQuantumCircuit quantumCircuitPower(QraceQuantumCircuit circuit, int exponent) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment powerNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_power(circuitNative, exponent, powerNative));
            return new QraceQuantumCircuit(powerNative.get(ADDRESS, 0));
        }
    }

    /**
     * Puts a qubit back to 0.
     */
    public static void quantumCircuitReset(QraceQuantumCircuit circuit, long qubit) {
        try (Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            check(Native.qrace_quantum_circuit_reset(circuitNative, qubit));
        }
    }

    /**
     * Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
     * delays. The circuit is evaluated for it.
     */
    public static long quantumCircuitSize(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment sizeNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_size(circuitNative, sizeNative));
            return sizeNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes the circuit as the text of an OpenQASM 3 program.
     *
     * On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
     */
    public static String quantumCircuitToQasm(QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment qasmNative = arena.allocate(8L, 8L);
            check(Native.qrace_quantum_circuit_to_qasm(circuitNative, qasmNative));
            return takeText(qasmNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
     * again. It has real amplitudes only.
     *
     * Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
     * each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
     *
     * On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
     * null.
     */
    public static QraceQuantumCircuit realAmplitudes(long numQubits, QraceEntanglement entanglement, long reps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment circuitNative = arena.allocate(8L, 8L);
            check(Native.qrace_real_amplitudes(numQubits, entanglement.value, reps, circuitNative));
            return new QraceQuantumCircuit(circuitNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*count` how many requests there are.
     */
    public static long requestsGetCount(QraceRequests requests) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(requests)) {
            MemorySegment requestsNative = uses.getPointer(requests);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_requests_get_count(requestsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*request` the request at `index`, from 0.
     */
    public static QraceRequest requestsGetRequest(QraceRequests requests, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(requests)) {
            MemorySegment requestsNative = uses.getPointer(requests);
            MemorySegment requestNative = arena.allocate(QraceRequest.SIZE, QraceRequest.ALIGNMENT);
            check(Native.qrace_requests_get_request(requestsNative, index, requestNative));
            return QraceRequest.read(requestNative, 0);
        }
    }

    /**
     * Makes the options of a job: 1024 shots, of which the bits are sent.
     *
     * On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
     */
    public static QraceRunOptions runOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_run_options_new(optionsNative));
            return new QraceRunOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
     * called.
     */
    public static void runOptionsSetMeasLevel(QraceRunOptions options, QraceMeasLevel measLevel) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_run_options_set_meas_level(optionsNative, measLevel.value));
        }
    }

    /**
     * Sets whether the backend sends the points of each shot, as it does at
     * `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
     * `QRACE_MEAS_RAW`. Bits always come shot by shot.
     */
    public static void runOptionsSetMeasReturn(QraceRunOptions options, QraceMeasReturnType measReturn) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_run_options_set_meas_return(optionsNative, measReturn.value));
        }
    }

    /**
     * Sets the project whose time the job takes, by its id. A token that is for a project says it already,
     * and a runner has no projects.
     */
    public static void runOptionsSetProjectId(QraceRunOptions options, String projectId) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_run_options_set_project_id(optionsNative, Memory.text(arena, projectId)));
        }
    }

    /**
     * Sets how many times each circuit is run.
     */
    public static void runOptionsSetShots(QraceRunOptions options, long shots) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_run_options_set_shots(optionsNative, shots));
        }
    }

    /**
     * Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
     * its bits measured.
     *
     * `options` is null, or what is asked of the run. On success `*result` is a handle to free
     * with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
     * options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
     * times are not possible, is `QRACE_INVALID_INPUT`.
     */
    public static QraceSimulationResult simulate(QraceQuantumCircuit circuit, QraceSimulationOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, options)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment resultNative = arena.allocate(8L, 8L);
            check(Native.qrace_simulate(circuitNative, optionsNative, resultNative));
            return new QraceSimulationResult(resultNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
     * each run, at most 28 qubits, and no noise.
     *
     * On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
     * is null.
     */
    public static QraceSimulationOptions simulationOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_simulation_options_new(optionsNative));
            return new QraceSimulationOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
     * takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
     * is unless set are 4 GiB.
     */
    public static void simulationOptionsSetMaxQubits(QraceSimulationOptions options, long maxQubits) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_simulation_options_set_max_qubits(optionsNative, maxQubits));
        }
    }

    /**
     * Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
     * freed after. Gates are exact unless this is set.
     */
    public static void simulationOptionsSetNoise(QraceSimulationOptions options, QraceNoiseModel noise) {
        try (Memory.Uses uses = new Memory.Uses(options, noise)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment noiseNative = uses.getPointer(noise);
            check(Native.qrace_simulation_options_set_noise(optionsNative, noiseNative));
        }
    }

    /**
     * Sets what the random numbers start from: the same seed gives the same counts. Options whose
     * seed is not set give each run a seed of its own, which its result names.
     */
    public static void simulationOptionsSetSeed(QraceSimulationOptions options, long seed) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_simulation_options_set_seed(optionsNative, seed));
        }
    }

    /**
     * Sets how many times the circuit is run. A simulation with no shots is refused.
     */
    public static void simulationOptionsSetShots(QraceSimulationOptions options, long shots) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_simulation_options_set_shots(optionsNative, shots));
        }
    }

    /**
     * Gives how many shots measured each value of the bits, as counts of their own.
     *
     * On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
     * result; on failure it is null.
     */
    public static QraceCounts simulationResultGetCounts(QraceSimulationResult result) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment countsNative = arena.allocate(8L, 8L);
            check(Native.qrace_simulation_result_get_counts(resultNative, countsNative));
            return new QraceCounts(countsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*seed` the seed the run used: given again, it gives the same counts again.
     */
    public static long simulationResultGetSeed(QraceSimulationResult result) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment seedNative = arena.allocate(8L, 8L);
            check(Native.qrace_simulation_result_get_seed(resultNative, seedNative));
            return seedNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*shots` how many times the circuit was run.
     */
    public static long simulationResultGetShots(QraceSimulationResult result) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(result)) {
            MemorySegment resultNative = uses.getPointer(result);
            MemorySegment shotsNative = arena.allocate(8L, 8L);
            check(Native.qrace_simulation_result_get_shots(resultNative, shotsNative));
            return shotsNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Makes an observable that is the same as another, and apart from it: a gradient or an
     * expectation value may be worked out with one on a thread while the other is used, or freed.
     *
     * On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
     */
    public static QraceSparsePauliOp sparsePauliOpCopy(QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(observable)) {
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment copyNative = arena.allocate(8L, 8L);
            check(Native.qrace_sparse_pauli_op_copy(observableNative, copyNative));
            return new QraceSparsePauliOp(copyNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
     *
     * The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
     * handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
     */
    public static QraceSparsePauliOp sparsePauliOpFromList(String[] labels, double[] coefficients) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment labelsNative = Memory.allocate(arena, 8L, 8L, labels.length);
            for (int i = 0; i < labels.length; i++) {
                labelsNative.set(ADDRESS, i * 8L, Memory.text(arena, labels[i]));
            }
            long labelCountNative = Memory.length("label_count", labels.length);
            MemorySegment coefficientsNative = Memory.allocate(arena, 8L, 8L, coefficients.length);
            for (int i = 0; i < coefficients.length; i++) {
                coefficientsNative.set(JAVA_DOUBLE, i * 8L, coefficients[i]);
            }
            long coefficientCountNative = Memory.length("coefficient_count", coefficients.length);
            MemorySegment observableNative = arena.allocate(8L, 8L);
            check(Native.qrace_sparse_pauli_op_from_list(labelsNative, labelCountNative, coefficientsNative, coefficientCountNative, observableNative));
            return new QraceSparsePauliOp(observableNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
     * they were given in.
     */
    public static QracePauliTerm sparsePauliOpGetTerm(QraceSparsePauliOp observable, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(observable)) {
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment termNative = arena.allocate(QracePauliTerm.SIZE, QracePauliTerm.ALIGNMENT);
            check(Native.qrace_sparse_pauli_op_get_term(observableNative, index, termNative));
            return QracePauliTerm.read(termNative, 0);
        }
    }

    /**
     * Writes to `*count` how many Pauli strings the observable is the sum of.
     */
    public static long sparsePauliOpGetTermCount(QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(observable)) {
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_sparse_pauli_op_get_term_count(observableNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
     * strings has.
     */
    public static long sparsePauliOpNumQubits(QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(observable)) {
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment numQubitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_sparse_pauli_op_num_qubits(observableNative, numQubitsNative));
            return numQubitsNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Gives the state that the gates of a circuit leave of a state, which stays as it is.
     *
     * On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
     * circuit is on as many qubits as the state, and one that measures or resets a qubit is
     * `QRACE_INVALID_INPUT`.
     */
    public static QraceStatevector statevectorEvolve(QraceStatevector statevector, QraceQuantumCircuit circuit) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector, circuit)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment evolvedNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_evolve(statevectorNative, circuitNative, evolvedNative));
            return new QraceStatevector(evolvedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*value` what a state is expected to measure of an observable: its mean over many
     * shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
     */
    public static double statevectorExpectationValue(QraceStatevector statevector, QraceSparsePauliOp observable) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector, observable)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment observableNative = uses.getPointer(observable);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_expectation_value(statevectorNative, observableNative, valueNative));
            return valueNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
     * a 1, and `r` and `l` for those with an `s` after the `h`.
     *
     * On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
     * null.
     */
    public static QraceStatevector statevectorFromLabel(String label) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment statevectorNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_from_label(Memory.text(arena, label), statevectorNative));
            return new QraceStatevector(statevectorNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
     * `qrace_statevector_get_amplitudes` gives.
     *
     * An index past the last amplitude is `QRACE_INVALID_INPUT`.
     */
    public static QraceComplex statevectorGetAmplitude(QraceStatevector statevector, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment amplitudeNative = arena.allocate(QraceComplex.SIZE, QraceComplex.ALIGNMENT);
            check(Native.qrace_statevector_get_amplitude(statevectorNative, index, amplitudeNative));
            return QraceComplex.read(amplitudeNative, 0);
        }
    }

    /**
     * Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
     * there are: 2 to the power of the qubits.
     *
     * The amplitude at an index is that of the value of the qubits whose number the index is,
     * where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
     * state is freed. On a failure neither is written.
     */
    public static QraceComplex[] statevectorGetAmplitudes(QraceStatevector statevector) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment amplitudesNative = arena.allocate(8L, 8L);
            MemorySegment amplitudeCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_get_amplitudes(statevectorNative, amplitudesNative, amplitudeCountNative));
            QraceComplex[] amplitudesNativeRead = new QraceComplex[Memory.count(amplitudesNative.get(ADDRESS, 0), amplitudeCountNative.get(JAVA_LONG, 0))];
            MemorySegment amplitudesNativeReadView = Memory.view(amplitudesNative.get(ADDRESS, 0), amplitudesNativeRead.length * QraceComplex.SIZE);
            for (int i = 0; i < amplitudesNativeRead.length; i++) {
                amplitudesNativeRead[i] = QraceComplex.read(amplitudesNativeReadView, i * QraceComplex.SIZE);
            }
            return amplitudesNativeRead;
        }
    }

    /**
     * Gives how many bytes the amplitudes of the state take, or 0 if it is null.
     *
     * It is for a language whose garbage collector has to be told what a handle holds.
     */
    public static long statevectorGetMemorySize(QraceStatevector statevector) {
        try (Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            return Native.qrace_statevector_get_memory_size(statevectorNative);
        }
    }

    /**
     * Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
     * `*probabilities_count` how many there are: 2 to the power of the qubits.
     *
     * The probability at an index is that of the value whose number the index is, as with
     * `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
     * freed. The first call works it out, and takes half as much memory again as the state does.
     * On a failure neither is written.
     */
    public static double[] statevectorGetProbabilities(QraceStatevector statevector) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment probabilitiesNative = arena.allocate(8L, 8L);
            MemorySegment probabilitiesCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_get_probabilities(statevectorNative, probabilitiesNative, probabilitiesCountNative));
            double[] probabilitiesNativeRead = new double[Memory.count(probabilitiesNative.get(ADDRESS, 0), probabilitiesCountNative.get(JAVA_LONG, 0))];
            MemorySegment probabilitiesNativeReadView = Memory.view(probabilitiesNative.get(ADDRESS, 0), probabilitiesNativeRead.length * 8L);
            for (int i = 0; i < probabilitiesNativeRead.length; i++) {
                probabilitiesNativeRead[i] = probabilitiesNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            return probabilitiesNativeRead;
        }
    }

    /**
     * Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
     *
     * `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
     * with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
     * failure it is null.
     */
    public static QraceMeasuredState statevectorMeasure(QraceStatevector statevector, long[] qubits, Long seed) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment seedNative = MemorySegment.NULL;
            if (seed != null) {
                seedNative = arena.allocate(8L, 8L);
                seedNative.set(JAVA_LONG, 0, seed);
            }
            MemorySegment measuredNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_measure(statevectorNative, qubitsNative, qubitCountNative, seedNative, measuredNative));
            return new QraceMeasuredState(measuredNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*num_qubits` how many qubits the state is of.
     */
    public static long statevectorNumQubits(QraceStatevector statevector) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment numQubitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_num_qubits(statevectorNative, numQubitsNative));
            return numQubitsNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Measures every qubit of `shots` copies of a state, and counts what they were.
     *
     * `seed` is null, or what the random numbers start from: the same one gives the same counts. On
     * success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
     */
    public static QraceCounts statevectorSampleCounts(QraceStatevector statevector, long shots, Long seed) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(statevector)) {
            MemorySegment statevectorNative = uses.getPointer(statevector);
            MemorySegment seedNative = MemorySegment.NULL;
            if (seed != null) {
                seedNative = arena.allocate(8L, 8L);
                seedNative.set(JAVA_LONG, 0, seed);
            }
            MemorySegment countsNative = arena.allocate(8L, 8L);
            check(Native.qrace_statevector_sample_counts(statevectorNative, shots, seedNative, countsNative));
            return new QraceCounts(countsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
     * its own size, for a light page.
     *
     * On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
     * null.
     */
    public static QraceSvgOptions svgOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_svg_options_new(optionsNative));
            return new QraceSvgOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
     * marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
     */
    public static void svgOptionsSetFold(QraceSvgOptions options, int fold) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_svg_options_set_fold(optionsNative, fold));
        }
    }

    /**
     * Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
     * that is not above 0, or is above 1000, is refused.
     */
    public static void svgOptionsSetScale(QraceSvgOptions options, double scale) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_svg_options_set_scale(optionsNative, scale));
        }
    }

    /**
     * Sets whether the drawing is for a light page or a dark one.
     */
    public static void svgOptionsSetTheme(QraceSvgOptions options, QraceTheme theme) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_svg_options_set_theme(optionsNative, theme.value));
        }
    }

    /**
     * Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
     * below, as it does after the columns of the fold. A row has one column at least. A width that is
     * not above 0, or is no finite number, is refused.
     */
    public static void svgOptionsSetWidth(QraceSvgOptions options, double width) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_svg_options_set_width(optionsNative, width));
        }
    }

    /**
     * Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
     * on a thread while the other is used, or freed.
     *
     * On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
     */
    public static QraceTarget targetCopy(QraceTarget target) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(target)) {
            MemorySegment targetNative = uses.getPointer(target);
            MemorySegment copyNative = arena.allocate(8L, 8L);
            check(Native.qrace_target_copy(targetNative, copyNative));
            return new QraceTarget(copyNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the device a device configuration of qrace-control describes, from the text of its JSON or
     * YAML file. Qubits and couplings that are not calibrated are left out.
     *
     * On success `*target` is a handle to free with `qrace_target_free`; on failure it
     * is null.
     */
    public static QraceTarget targetFromDeviceConfig(String text) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment targetNative = arena.allocate(8L, 8L);
            check(Native.qrace_target_from_device_config(Memory.text(arena, text), targetNative));
            return new QraceTarget(targetNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*coupling` the coupling at an index.
     */
    public static QraceCoupling targetGetCoupling(QraceTarget target, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(target)) {
            MemorySegment targetNative = uses.getPointer(target);
            MemorySegment couplingNative = arena.allocate(QraceCoupling.SIZE, QraceCoupling.ALIGNMENT);
            check(Native.qrace_target_get_coupling(targetNative, index, couplingNative));
            return QraceCoupling.read(couplingNative, 0);
        }
    }

    /**
     * Writes to `*count` how many couplings the device has.
     */
    public static long targetGetCouplingCount(QraceTarget target) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(target)) {
            MemorySegment targetNative = uses.getPointer(target);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_target_get_coupling_count(targetNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
     * are. The array is the target's, and valid until the target is freed. On a failure neither is
     * written.
     */
    public static long[] targetGetQubits(QraceTarget target) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(target)) {
            MemorySegment targetNative = uses.getPointer(target);
            MemorySegment qubitsNative = arena.allocate(8L, 8L);
            MemorySegment qubitCountNative = arena.allocate(8L, 8L);
            check(Native.qrace_target_get_qubits(targetNative, qubitsNative, qubitCountNative));
            long[] qubitsNativeRead = new long[Memory.count(qubitsNative.get(ADDRESS, 0), qubitCountNative.get(JAVA_LONG, 0))];
            MemorySegment qubitsNativeReadView = Memory.view(qubitsNative.get(ADDRESS, 0), qubitsNativeRead.length * 8L);
            for (int i = 0; i < qubitsNativeRead.length; i++) {
                qubitsNativeRead[i] = qubitsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return qubitsNativeRead;
        }
    }

    /**
     * Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
     * has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
     *
     * On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
     */
    public static QraceTarget targetNew(long numQubits, QraceCoupling[] couplings, String[] basisGates) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment couplingsNative = Memory.allocate(arena, QraceCoupling.SIZE, QraceCoupling.ALIGNMENT, couplings.length);
            for (int i = 0; i < couplings.length; i++) {
                couplings[i].write(couplingsNative, i * QraceCoupling.SIZE, arena);
            }
            long couplingCountNative = Memory.length("coupling_count", couplings.length);
            MemorySegment basisGatesNative = Memory.allocate(arena, 8L, 8L, basisGates.length);
            for (int i = 0; i < basisGates.length; i++) {
                basisGatesNative.set(ADDRESS, i * 8L, Memory.text(arena, basisGates[i]));
            }
            long basisGateCountNative = Memory.length("basis_gate_count", basisGates.length);
            MemorySegment targetNative = arena.allocate(8L, 8L);
            check(Native.qrace_target_new(numQubits, couplingsNative, couplingCountNative, basisGatesNative, basisGateCountNative, targetNative));
            return new QraceTarget(targetNative.get(ADDRESS, 0));
        }
    }

    /**
     * Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
     * with the gates of the device only, on qubits it couples.
     *
     * `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
     * `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
     * `QRACE_INVALID_INPUT`.
     */
    public static QraceFittedCircuit transpile(QraceQuantumCircuit circuit, QraceTarget target, QraceTranspileOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(circuit, target, options)) {
            MemorySegment circuitNative = uses.getPointer(circuit);
            MemorySegment targetNative = uses.getPointer(target);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment fittedNative = arena.allocate(8L, 8L);
            check(Native.qrace_transpile(circuitNative, targetNative, optionsNative, fittedNative));
            return new QraceFittedCircuit(fittedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
     * layout that is chosen, and a reset of the qubits it uses at its start.
     *
     * On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
     * is null.
     */
    public static QraceTranspileOptions transpileOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.qrace_transpile_options_new(optionsNative));
            return new QraceTranspileOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
     */
    public static void transpileOptionsSetInitialLayout(QraceTranspileOptions options, long[] qubits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(JAVA_LONG, i * 8L, qubits[i]);
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            check(Native.qrace_transpile_options_set_initial_layout(optionsNative, qubitsNative, qubitCountNative));
        }
    }

    /**
     * Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
     * level.
     */
    public static void transpileOptionsSetOptimizationLevel(QraceTranspileOptions options, int level) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_transpile_options_set_optimization_level(optionsNative, Memory.toU8(level)));
        }
    }

    /**
     * Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
     * them as its last one left them.
     */
    public static void transpileOptionsSetShouldResetQubits(QraceTranspileOptions options, boolean shouldResetQubits) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.qrace_transpile_options_set_should_reset_qubits(optionsNative, shouldResetQubits));
        }
    }

    private static void check(int status) {
        if (status == 0) {
            return;
        }
        String message = Memory.readText(Native.qrace_last_error_message());
        long line = Integer.toUnsignedLong(Native.qrace_last_error_line());
        long column = Integer.toUnsignedLong(Native.qrace_last_error_column());
        String detail = null;
        throw new qrace.QraceException(QraceStatus.of(status), message == null ? "" : message, line, column, detail);
    }

    private static String takeText(MemorySegment text) {
        String read = Memory.readText(text);
        Native.qrace_free_string(text);
        return read;
    }
}
