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

package qrace;

import qrace.generated.QraceApi;
import qrace.generated.QraceCounts;
import qrace.generated.QraceDrawOptions;
import qrace.generated.QraceLatexOptions;
import qrace.generated.QraceQuantumCircuit;
import qrace.generated.QraceRegister;
import qrace.generated.QraceSvgOptions;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.SortedMap;
import java.util.TreeMap;
import java.util.stream.IntStream;

/**
 * A quantum circuit, which is an OpenQASM 3 program that is built gate by gate or read from a text.
 *
 * <p>Its methods are named as Qiskit's are. It holds memory outside Java's, which {@code try} gives back.
 */
public final class QuantumCircuit implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceQuantumCircuit handle;

    /** Makes a circuit of no qubits and no bits, to add registers to. */
    public QuantumCircuit() {
        this(0, 0);
    }

    /** Makes a circuit of qubits in a register {@code q}. */
    public QuantumCircuit(int numQubits) {
        this(numQubits, 0);
    }

    /** Makes a circuit of qubits in a register {@code q} and bits in a register {@code c}. */
    public QuantumCircuit(int numQubits, int numClbits) {
        this(QraceApi.quantumCircuitNew(
            Arguments.checkCount(numQubits, "numQubits"),
            Arguments.checkCount(numClbits, "numClbits")));
    }

    QuantumCircuit(QraceQuantumCircuit handle) {
        this.handle = handle;
    }

    /** Reads an OpenQASM 3 program, or an OpenQASM 2 one. All of it is kept. */
    public static QuantumCircuit fromQasm(String qasm) {
        return new QuantumCircuit(QraceApi.quantumCircuitFromQasm(Arguments.checkText(qasm, "qasm")));
    }

    /** Reads the program in a file, with the files it includes, which are read from beside it. */
    public static QuantumCircuit fromQasmFile(Path path) {
        Objects.requireNonNull(path, "path");
        return new QuantumCircuit(QraceApi.quantumCircuitFromQasmFile(path.toString()));
    }

    /** How many qubits the circuit has. */
    public int numQubits() {
        return Math.toIntExact(QraceApi.quantumCircuitNumQubits(getHandle()));
    }

    /** How many bits the circuit has. */
    public int numClbits() {
        return Math.toIntExact(QraceApi.quantumCircuitNumClbits(getHandle()));
    }

    /** The registers of qubits, in the order of their qubits. */
    public List<Register> qregs() {
        List<Register> qregs = new ArrayList<>();
        long count = QraceApi.quantumCircuitGetQregCount(getHandle());
        for (long index = 0; index < count; index++) {
            qregs.add(toRegister(QraceApi.quantumCircuitGetQreg(getHandle(), index)));
        }
        return List.copyOf(qregs);
    }

    /** The registers of bits, in the order of their bits. */
    public List<Register> cregs() {
        List<Register> cregs = new ArrayList<>();
        long count = QraceApi.quantumCircuitGetCregCount(getHandle());
        for (long index = 0; index < count; index++) {
            cregs.add(toRegister(QraceApi.quantumCircuitGetCreg(getHandle(), index)));
        }
        return List.copyOf(cregs);
    }

    /** The names of the parameters that have no value yet: the inputs of the program. */
    public List<String> parameters() {
        List<String> names = new ArrayList<>();
        long count = QraceApi.quantumCircuitGetParameterCount(getHandle());
        for (long index = 0; index < count; index++) {
            names.add(QraceApi.quantumCircuitGetParameter(getHandle(), index));
        }
        return List.copyOf(names);
    }

    /** Makes a circuit that is the same: a change to one is no change to the other. */
    public QuantumCircuit copy() {
        return new QuantumCircuit(QraceApi.quantumCircuitCopy(getHandle()));
    }

    /** Adds qubits under a name, numbered after the ones there are. */
    public void addQuantumRegister(int size, String name) {
        int count = Arguments.checkCount(size, "size");
        QraceApi.quantumCircuitAddQuantumRegister(getHandle(), count, Arguments.checkText(name, "name"));
    }

    /** Adds bits under a name, numbered after the ones there are. */
    public void addClassicalRegister(int size, String name) {
        int count = Arguments.checkCount(size, "size");
        QraceApi.quantumCircuitAddClassicalRegister(getHandle(), count, Arguments.checkText(name, "name"));
    }

    /** Applies the Hadamard gate. */
    public void h(int qubit) {
        append("h", List.of(), List.of(qubit));
    }

    /** Applies the Pauli X gate: a bit flip. */
    public void x(int qubit) {
        append("x", List.of(), List.of(qubit));
    }

    /** Applies the Pauli Y gate. */
    public void y(int qubit) {
        append("y", List.of(), List.of(qubit));
    }

    /** Applies the Pauli Z gate: a phase flip. */
    public void z(int qubit) {
        append("z", List.of(), List.of(qubit));
    }

    /** Applies the square root of Z. */
    public void s(int qubit) {
        append("s", List.of(), List.of(qubit));
    }

    /** Applies the inverse of {@link #s(int) s}. */
    public void sdg(int qubit) {
        append("sdg", List.of(), List.of(qubit));
    }

    /** Applies the square root of {@link #s(int) s}. */
    public void t(int qubit) {
        append("t", List.of(), List.of(qubit));
    }

    /** Applies the inverse of {@link #t(int) t}. */
    public void tdg(int qubit) {
        append("tdg", List.of(), List.of(qubit));
    }

    /** Applies the square root of X. */
    public void sx(int qubit) {
        append("sx", List.of(), List.of(qubit));
    }

    /** Applies the gate that does nothing. */
    public void id(int qubit) {
        append("id", List.of(), List.of(qubit));
    }

    /** Applies a phase of {@code theta} on 1, and none on 0. */
    public void p(double theta, int qubit) {
        append("p", List.of(theta), List.of(qubit));
    }

    /** Applies {@link #p(double, int) p} with an expression for its angle, as {@link #appendExpressions} does. */
    public void p(String theta, int qubit) {
        appendExpressions("p", List.of(theta), List.of(qubit));
    }

    /** Rotates by {@code theta} about the x axis. */
    public void rx(double theta, int qubit) {
        append("rx", List.of(theta), List.of(qubit));
    }

    /** Applies {@link #rx(double, int) rx} with an expression for its angle, as {@link #appendExpressions} does. */
    public void rx(String theta, int qubit) {
        appendExpressions("rx", List.of(theta), List.of(qubit));
    }

    /** Rotates by {@code theta} about the y axis. */
    public void ry(double theta, int qubit) {
        append("ry", List.of(theta), List.of(qubit));
    }

    /** Applies {@link #ry(double, int) ry} with an expression for its angle, as {@link #appendExpressions} does. */
    public void ry(String theta, int qubit) {
        appendExpressions("ry", List.of(theta), List.of(qubit));
    }

    /** Rotates by {@code phi} about the z axis. */
    public void rz(double phi, int qubit) {
        append("rz", List.of(phi), List.of(qubit));
    }

    /** Applies {@link #rz(double, int) rz} with an expression for its angle, as {@link #appendExpressions} does. */
    public void rz(String phi, int qubit) {
        appendExpressions("rz", List.of(phi), List.of(qubit));
    }

    /** Applies any gate on one qubit, by its three angles: OpenQASM's {@code U}. */
    public void u(double theta, double phi, double lam, int qubit) {
        append("U", List.of(theta, phi, lam), List.of(qubit));
    }

    /** Applies X to the target if the control is 1: the CNOT gate. */
    public void cx(int control, int target) {
        append("cx", List.of(), List.of(control, target));
    }

    /** Applies Y to the target if the control is 1. */
    public void cy(int control, int target) {
        append("cy", List.of(), List.of(control, target));
    }

    /** Applies Z to the target if the control is 1. */
    public void cz(int control, int target) {
        append("cz", List.of(), List.of(control, target));
    }

    /** Applies the Hadamard gate to the target if the control is 1. */
    public void ch(int control, int target) {
        append("ch", List.of(), List.of(control, target));
    }

    /** Applies {@link #p(double, int) p} to the target if the control is 1. */
    public void cp(double theta, int control, int target) {
        append("cp", List.of(theta), List.of(control, target));
    }

    /** Applies {@code cp} with an expression for its angle, as {@link #appendExpressions} does. */
    public void cp(String theta, int control, int target) {
        appendExpressions("cp", List.of(theta), List.of(control, target));
    }

    /** Applies {@link #rx(double, int) rx} to the target if the control is 1. */
    public void crx(double theta, int control, int target) {
        append("crx", List.of(theta), List.of(control, target));
    }

    /** Applies {@code crx} with an expression for its angle, as {@link #appendExpressions} does. */
    public void crx(String theta, int control, int target) {
        appendExpressions("crx", List.of(theta), List.of(control, target));
    }

    /** Applies {@link #ry(double, int) ry} to the target if the control is 1. */
    public void cry(double theta, int control, int target) {
        append("cry", List.of(theta), List.of(control, target));
    }

    /** Applies {@code cry} with an expression for its angle, as {@link #appendExpressions} does. */
    public void cry(String theta, int control, int target) {
        appendExpressions("cry", List.of(theta), List.of(control, target));
    }

    /** Applies {@link #rz(double, int) rz} to the target if the control is 1. */
    public void crz(double theta, int control, int target) {
        append("crz", List.of(theta), List.of(control, target));
    }

    /** Applies {@code crz} with an expression for its angle, as {@link #appendExpressions} does. */
    public void crz(String theta, int control, int target) {
        appendExpressions("crz", List.of(theta), List.of(control, target));
    }

    /** Applies Qiskit's {@code u} to the target, with a phase of {@code gamma} more, if the control is 1. */
    public void cu(double theta, double phi, double lam, double gamma, int control, int target) {
        append("cu", List.of(theta, phi, lam, gamma), List.of(control, target));
    }

    /** Makes two qubits change places. */
    public void swap(int qubit1, int qubit2) {
        append("swap", List.of(), List.of(qubit1, qubit2));
    }

    /** Applies X to the target if both controls are 1: the Toffoli gate. */
    public void ccx(int control1, int control2, int target) {
        append("ccx", List.of(), List.of(control1, control2, target));
    }

    /** Makes two targets change places if the control is 1: the Fredkin gate. */
    public void cswap(int control, int target1, int target2) {
        append("cswap", List.of(), List.of(control, target1, target2));
    }

    /** Applies a gate by its name: any above, another of {@code stdgates.inc}, or one the program defines. */
    public void append(String name, List<Double> angles, List<Integer> qubits) {
        String gate = Arguments.checkText(name, "name");
        double[] params = Arguments.checkNumbers(angles, "angles");
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit of '" + gate + "'");
        QraceApi.quantumCircuitAppend(getHandle(), gate, params, places);
    }

    /**
     * Applies a gate by its name, with angles written as OpenQASM 3 writes them: {@code theta}, or
     * {@code 2 * theta + pi / 2}. A name in them that the program does not have is a new parameter of the circuit.
     */
    public void appendExpressions(String name, List<String> angles, List<Integer> qubits) {
        String gate = Arguments.checkText(name, "name");
        String[] params = List.copyOf(angles).toArray(new String[0]);
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit of '" + gate + "'");
        QraceApi.quantumCircuitAppendExpressions(getHandle(), gate, params, places);
    }

    /** Measures a qubit into a bit. */
    public void measure(int qubit, int clbit) {
        QraceApi.quantumCircuitMeasure(
            getHandle(),
            Arguments.checkCount(qubit, "qubit"),
            Arguments.checkCount(clbit, "clbit"));
    }

    /**
     * Measures each qubit of a list into the bit at its place in the other:
     * {@code measure(List.of(0, 1), List.of(0, 1))}. If one of a list cannot be measured, those before it are.
     */
    public void measure(List<Integer> qubits, List<Integer> clbits) {
        QraceQuantumCircuit circuit = getHandle();
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit to measure");
        long[] bits = Arguments.checkCounts(clbits, "clbits", "a bit to measure into");
        if (places.length != bits.length) {
            String message = "invalid input: " + places.length + " qubits cannot be measured into "
                + bits.length + " bits";
            throw new QraceException(message, ErrorKind.INVALID_INPUT, 0, 0);
        }
        for (int index = 0; index < places.length; index++) {
            QraceApi.quantumCircuitMeasure(circuit, places[index], bits[index]);
        }
    }

    /** Measures every qubit into a new register of bits, {@code meas}, after a barrier. */
    public void measureAll() {
        QraceApi.quantumCircuitMeasureAll(getHandle());
    }

    /** Puts a qubit back to 0. */
    public void reset(int qubit) {
        QraceApi.quantumCircuitReset(getHandle(), Arguments.checkCount(qubit, "qubit"));
    }

    /** Puts a barrier on every qubit. */
    public void barrier() {
        barrier(List.of());
    }

    /** Puts a barrier on these qubits: {@code barrier(0, 1)}. */
    public void barrier(int... qubits) {
        Objects.requireNonNull(qubits, "qubits");
        barrier(IntStream.of(qubits).boxed().toList());
    }

    /** Puts a barrier on the qubits of a list, or on all of them for an empty list. */
    public void barrier(List<Integer> qubits) {
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit of a barrier");
        QraceApi.quantumCircuitBarrier(getHandle(), places);
    }

    /** Makes a qubit wait. A unit is {@code ns}, {@code us}, {@code ms} or {@code s}. */
    public void delay(double duration, int qubit, String unit) {
        delay(duration, List.of(qubit), unit);
    }

    /**
     * Makes each qubit of a list wait, or all of them for an empty list. A unit is {@code ns}, {@code us},
     * {@code ms} or {@code s}.
     */
    public void delay(double duration, List<Integer> qubits, String unit) {
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit of a delay");
        QraceApi.quantumCircuitDelay(getHandle(), duration, places, Arguments.checkText(unit, "unit"));
    }

    /**
     * Makes a circuit with these parameters given values. The others stay parameters, and this circuit is
     * not changed.
     */
    public QuantumCircuit assignParameters(Map<String, Double> values) {
        Arguments.NamedNumbers assigned = Arguments.checkNamedNumbers(values, "values");
        return new QuantumCircuit(
            QraceApi.quantumCircuitAssignParameters(getHandle(), assigned.names(), assigned.numbers()));
    }

    /** Makes a circuit of this one with another after it, on the first qubits and bits of this one. */
    public QuantumCircuit compose(QuantumCircuit other) {
        return compose(other, List.of(), List.of());
    }

    /**
     * Makes a circuit of this one with another after it, whose qubit n is the n-th of {@code qubits}:
     * {@code compose(other, List.of(2, 0))}. Its bits are the first of this one's.
     */
    public QuantumCircuit compose(QuantumCircuit other, List<Integer> qubits) {
        return compose(other, qubits, List.of());
    }

    /**
     * Makes a circuit of this one with another after it. Qubit n of the other is the n-th of {@code qubits},
     * and its bit n the n-th of {@code clbits}. For an empty list, they are the first of this one's.
     */
    public QuantumCircuit compose(QuantumCircuit other, List<Integer> qubits, List<Integer> clbits) {
        Objects.requireNonNull(other, "other");
        long[] places = Arguments.checkCounts(qubits, "qubits", "a qubit to compose on");
        long[] bits = Arguments.checkCounts(clbits, "clbits", "a bit to compose on");
        return new QuantumCircuit(QraceApi.quantumCircuitCompose(getHandle(), other.getHandle(), places, bits));
    }

    /** Makes the circuit that undoes this one: the inverse of each gate, the last first. */
    public QuantumCircuit inverse() {
        return new QuantumCircuit(QraceApi.quantumCircuitInverse(getHandle()));
    }

    /** Makes the circuit that does what this one does where one more qubit is 1. */
    public QuantumCircuit control() {
        return control(1);
    }

    /**
     * Makes the circuit that does what this one does where {@code numCtrlQubits} more qubits are all 1.
     * They are its first qubits, in a register {@code control}.
     */
    public QuantumCircuit control(int numCtrlQubits) {
        int count = Arguments.checkCount(numCtrlQubits, "numCtrlQubits");
        return new QuantumCircuit(QraceApi.quantumCircuitControl(getHandle(), count));
    }

    /**
     * Makes the circuit that does this one {@code exponent} times, or its inverse if that is below 0.
     */
    public QuantumCircuit power(int exponent) {
        return new QuantumCircuit(QraceApi.quantumCircuitPower(getHandle(), exponent));
    }

    /** Counts the steps the circuit takes if operations on different qubits are done at once. */
    public int depth() {
        return Math.toIntExact(QraceApi.quantumCircuitDepth(getHandle()));
    }

    /** Counts the gates, measurements, resets and delays of the circuit. */
    public int size() {
        return Math.toIntExact(QraceApi.quantumCircuitSize(getHandle()));
    }

    /** Counts each operation of the circuit, by name. The map cannot be changed. */
    public SortedMap<String, Integer> countOps() {
        SortedMap<String, Integer> operations = new TreeMap<>();
        try (QraceCounts counts = QraceApi.quantumCircuitCountOps(getHandle())) {
            Counts.read(counts).forEach((name, count) -> operations.put(name, Math.toIntExact(count)));
        }
        return Collections.unmodifiableSortedMap(operations);
    }

    /** Lists what the circuit does: its loops are run, and its definitions opened down to the gates. */
    public List<Instruction> instructions() {
        return Instruction.readAll(QraceApi.quantumCircuitGetInstructions(getHandle()));
    }

    /** Writes the circuit as the text of an OpenQASM 3 program. */
    public String toQasm() {
        return QraceApi.quantumCircuitToQasm(getHandle());
    }

    /** Draws the circuit as text, for a terminal. */
    public String draw() {
        return draw(new DrawOptions());
    }

    /** Draws the circuit as text, for a terminal. */
    public String draw(DrawOptions options) {
        Objects.requireNonNull(options, "options");
        try (QraceDrawOptions handleOfOptions = QraceApi.drawOptionsNew()) {
            if (options.fold() != null) {
                QraceApi.drawOptionsSetFold(handleOfOptions, options.fold());
            }
            return QraceApi.draw(getHandle(), handleOfOptions);
        }
    }

    /** Draws the circuit as the text of an SVG file, for a page. */
    public String drawSvg() {
        return drawSvg(new SvgOptions());
    }

    /** Draws the circuit as the text of an SVG file, for a page. */
    public String drawSvg(SvgOptions options) {
        Objects.requireNonNull(options, "options");
        try (QraceSvgOptions handleOfOptions = QraceApi.svgOptionsNew()) {
            if (options.fold() != null) {
                QraceApi.svgOptionsSetFold(handleOfOptions, options.fold());
            }
            if (options.width() != null) {
                QraceApi.svgOptionsSetWidth(handleOfOptions, options.width());
            }
            if (options.scale() != null) {
                QraceApi.svgOptionsSetScale(handleOfOptions, options.scale());
            }
            if (options.theme() != null) {
                QraceApi.svgOptionsSetTheme(handleOfOptions, options.theme().nativeTheme);
            }
            return QraceApi.drawSvg(getHandle(), handleOfOptions);
        }
    }

    /** Draws the circuit as the text of a LaTeX file, for a paper. */
    public String drawLatex() {
        return drawLatex(new LatexOptions());
    }

    /** Draws the circuit as the text of a LaTeX file, for a paper. */
    public String drawLatex(LatexOptions options) {
        Objects.requireNonNull(options, "options");
        try (QraceLatexOptions handleOfOptions = QraceApi.latexOptionsNew()) {
            if (options.fold() != null) {
                QraceApi.latexOptionsSetFold(handleOfOptions, options.fold());
            }
            return QraceApi.drawLatex(getHandle(), handleOfOptions);
        }
    }

    /** Gives the memory of the circuit back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceQuantumCircuit getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the circuit is closed");
        }
        return handle;
    }

    private static Register toRegister(QraceRegister register) {
        return new Register(register.name(), Math.toIntExact(register.size()));
    }
}
