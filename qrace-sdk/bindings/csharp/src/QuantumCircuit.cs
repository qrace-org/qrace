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

using System.Collections.Immutable;
using Qrace.Generated;

namespace Qrace;

/// <summary>
/// A quantum circuit, built with Qiskit's methods. It is an OpenQASM 3 program underneath.
/// </summary>
/// <remarks>
/// A qubit is a number, from 0 in the order the qubits were added, and so is a bit. Angles are in
/// radians. The memory of a circuit is given back when it is disposed of, or some time after nothing
/// uses it any more.
/// </remarks>
public sealed class QuantumCircuit : IDisposable
{
    private readonly QraceQuantumCircuit handle;

    /// <summary>Makes a circuit of qubits in a register <c>q</c> and bits in a register <c>c</c>.</summary>
    public QuantumCircuit(int numQubits = 0, int numClbits = 0)
    {
        handle = QraceApi.QuantumCircuitNew(
            Arguments.CheckCount(numQubits, nameof(numQubits)),
            Arguments.CheckCount(numClbits, nameof(numClbits)));
    }

    internal QuantumCircuit(QraceQuantumCircuit handle)
    {
        this.handle = handle;
    }

    /// <summary>Reads an OpenQASM 3 program, or an OpenQASM 2 one. All of it is kept.</summary>
    public static QuantumCircuit FromQasm(string qasm)
    {
        return new QuantumCircuit(QraceApi.QuantumCircuitFromQasm(Arguments.CheckText(qasm, nameof(qasm))));
    }

    /// <summary>Reads the program in a file, with the files it includes, which are read from beside it.</summary>
    public static QuantumCircuit FromQasmFile(string path)
    {
        return new QuantumCircuit(QraceApi.QuantumCircuitFromQasmFile(Arguments.CheckText(path, nameof(path))));
    }

    /// <summary>How many qubits the circuit has.</summary>
    public int NumQubits => (int)QraceApi.QuantumCircuitNumQubits(Handle);

    /// <summary>How many bits the circuit has.</summary>
    public int NumClbits => (int)QraceApi.QuantumCircuitNumClbits(Handle);

    /// <summary>The registers of qubits, in the order of their qubits.</summary>
    public IReadOnlyList<Register> Qregs
    {
        get
        {
            var qregs = new List<Register>();
            var count = QraceApi.QuantumCircuitGetQregCount(Handle);
            for (nuint index = 0; index < count; index++)
            {
                var qreg = QraceApi.QuantumCircuitGetQreg(Handle, index);
                qregs.Add(new Register(qreg.Name!, (int)qreg.Size));
            }
            return qregs;
        }
    }

    /// <summary>The registers of bits, in the order of their bits.</summary>
    public IReadOnlyList<Register> Cregs
    {
        get
        {
            var cregs = new List<Register>();
            var count = QraceApi.QuantumCircuitGetCregCount(Handle);
            for (nuint index = 0; index < count; index++)
            {
                var creg = QraceApi.QuantumCircuitGetCreg(Handle, index);
                cregs.Add(new Register(creg.Name!, (int)creg.Size));
            }
            return cregs;
        }
    }

    /// <summary>The names of the parameters that have no value yet: the inputs of the program.</summary>
    public IReadOnlyList<string> Parameters
    {
        get
        {
            var names = new List<string>();
            var count = QraceApi.QuantumCircuitGetParameterCount(Handle);
            for (nuint index = 0; index < count; index++)
            {
                names.Add(QraceApi.QuantumCircuitGetParameter(Handle, index)!);
            }
            return names;
        }
    }

    internal QraceQuantumCircuit Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>Makes a circuit that is the same: a change to one is no change to the other.</summary>
    public QuantumCircuit Copy()
    {
        return new QuantumCircuit(QraceApi.QuantumCircuitCopy(Handle));
    }

    /// <summary>Adds qubits under a name, numbered after the ones there are.</summary>
    public void AddQuantumRegister(int size, string name)
    {
        var count = Arguments.CheckCount(size, nameof(size));
        QraceApi.QuantumCircuitAddQuantumRegister(Handle, count, Arguments.CheckText(name, nameof(name)));
    }

    /// <summary>Adds bits under a name, numbered after the ones there are.</summary>
    public void AddClassicalRegister(int size, string name)
    {
        var count = Arguments.CheckCount(size, nameof(size));
        QraceApi.QuantumCircuitAddClassicalRegister(Handle, count, Arguments.CheckText(name, nameof(name)));
    }

    /// <summary>Applies the Hadamard gate.</summary>
    public void H(int qubit)
    {
        Append("h", [], [qubit]);
    }

    /// <summary>Applies the Pauli X gate: a bit flip.</summary>
    public void X(int qubit)
    {
        Append("x", [], [qubit]);
    }

    /// <summary>Applies the Pauli Y gate.</summary>
    public void Y(int qubit)
    {
        Append("y", [], [qubit]);
    }

    /// <summary>Applies the Pauli Z gate: a phase flip.</summary>
    public void Z(int qubit)
    {
        Append("z", [], [qubit]);
    }

    /// <summary>Applies the square root of Z.</summary>
    public void S(int qubit)
    {
        Append("s", [], [qubit]);
    }

    /// <summary>Applies the inverse of <see cref="S"/>.</summary>
    public void Sdg(int qubit)
    {
        Append("sdg", [], [qubit]);
    }

    /// <summary>Applies the square root of <see cref="S"/>.</summary>
    public void T(int qubit)
    {
        Append("t", [], [qubit]);
    }

    /// <summary>Applies the inverse of <see cref="T"/>.</summary>
    public void Tdg(int qubit)
    {
        Append("tdg", [], [qubit]);
    }

    /// <summary>Applies the square root of X.</summary>
    public void Sx(int qubit)
    {
        Append("sx", [], [qubit]);
    }

    /// <summary>Applies the gate that does nothing.</summary>
    public void Id(int qubit)
    {
        Append("id", [], [qubit]);
    }

    /// <summary>Applies a phase of <paramref name="theta"/> on 1, and none on 0.</summary>
    public void P(double theta, int qubit)
    {
        Append("p", [theta], [qubit]);
    }

    /// <summary>
    /// Applies <c>p</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void P(string theta, int qubit)
    {
        AppendExpressions("p", [theta], [qubit]);
    }

    /// <summary>Rotates by <paramref name="theta"/> about the x axis.</summary>
    public void Rx(double theta, int qubit)
    {
        Append("rx", [theta], [qubit]);
    }

    /// <summary>
    /// Applies <c>rx</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Rx(string theta, int qubit)
    {
        AppendExpressions("rx", [theta], [qubit]);
    }

    /// <summary>Rotates by <paramref name="theta"/> about the y axis.</summary>
    public void Ry(double theta, int qubit)
    {
        Append("ry", [theta], [qubit]);
    }

    /// <summary>
    /// Applies <c>ry</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Ry(string theta, int qubit)
    {
        AppendExpressions("ry", [theta], [qubit]);
    }

    /// <summary>Rotates by <paramref name="phi"/> about the z axis.</summary>
    public void Rz(double phi, int qubit)
    {
        Append("rz", [phi], [qubit]);
    }

    /// <summary>
    /// Applies <c>rz</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Rz(string phi, int qubit)
    {
        AppendExpressions("rz", [phi], [qubit]);
    }

    /// <summary>Applies any gate on one qubit, by its three angles: OpenQASM's <c>U</c>.</summary>
    public void U(double theta, double phi, double lam, int qubit)
    {
        Append("U", [theta, phi, lam], [qubit]);
    }

    /// <summary>Applies X to the target if the control is 1: the CNOT gate.</summary>
    public void Cx(int control, int target)
    {
        Append("cx", [], [control, target]);
    }

    /// <summary>Applies Y to the target if the control is 1.</summary>
    public void Cy(int control, int target)
    {
        Append("cy", [], [control, target]);
    }

    /// <summary>Applies Z to the target if the control is 1.</summary>
    public void Cz(int control, int target)
    {
        Append("cz", [], [control, target]);
    }

    /// <summary>Applies the Hadamard gate to the target if the control is 1.</summary>
    public void Ch(int control, int target)
    {
        Append("ch", [], [control, target]);
    }

    /// <summary>Applies <see cref="P(double, int)"/> to the target if the control is 1.</summary>
    public void Cp(double theta, int control, int target)
    {
        Append("cp", [theta], [control, target]);
    }

    /// <summary>
    /// Applies <c>cp</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Cp(string theta, int control, int target)
    {
        AppendExpressions("cp", [theta], [control, target]);
    }

    /// <summary>Applies <see cref="Rx(double, int)"/> to the target if the control is 1.</summary>
    public void Crx(double theta, int control, int target)
    {
        Append("crx", [theta], [control, target]);
    }

    /// <summary>
    /// Applies <c>crx</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Crx(string theta, int control, int target)
    {
        AppendExpressions("crx", [theta], [control, target]);
    }

    /// <summary>Applies <see cref="Ry(double, int)"/> to the target if the control is 1.</summary>
    public void Cry(double theta, int control, int target)
    {
        Append("cry", [theta], [control, target]);
    }

    /// <summary>
    /// Applies <c>cry</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Cry(string theta, int control, int target)
    {
        AppendExpressions("cry", [theta], [control, target]);
    }

    /// <summary>Applies <see cref="Rz(double, int)"/> to the target if the control is 1.</summary>
    public void Crz(double theta, int control, int target)
    {
        Append("crz", [theta], [control, target]);
    }

    /// <summary>
    /// Applies <c>crz</c> with an expression for its angle, as <see cref="AppendExpressions"/> does.
    /// </summary>
    public void Crz(string theta, int control, int target)
    {
        AppendExpressions("crz", [theta], [control, target]);
    }

    /// <summary>
    /// Applies Qiskit's <c>u</c> to the target, with a phase of <paramref name="gamma"/> more, if the
    /// control is 1.
    /// </summary>
    public void Cu(double theta, double phi, double lam, double gamma, int control, int target)
    {
        Append("cu", [theta, phi, lam, gamma], [control, target]);
    }

    /// <summary>Makes two qubits change places.</summary>
    public void Swap(int qubit1, int qubit2)
    {
        Append("swap", [], [qubit1, qubit2]);
    }

    /// <summary>Applies X to the target if both controls are 1: the Toffoli gate.</summary>
    public void Ccx(int control1, int control2, int target)
    {
        Append("ccx", [], [control1, control2, target]);
    }

    /// <summary>Makes two targets change places if the control is 1: the Fredkin gate.</summary>
    public void Cswap(int control, int target1, int target2)
    {
        Append("cswap", [], [control, target1, target2]);
    }

    /// <summary>
    /// Applies a gate by its name: any above, another of <c>stdgates.inc</c>, or one the program defines.
    /// </summary>
    public void Append(string name, IEnumerable<double> angles, IEnumerable<int> qubits)
    {
        var gate = Arguments.CheckText(name, nameof(name));
        ArgumentNullException.ThrowIfNull(angles);
        var places = Arguments.CheckCounts(qubits, nameof(qubits), $"A qubit of '{gate}'");
        QraceApi.QuantumCircuitAppend(Handle, gate, [.. angles], places);
    }

    /// <summary>
    /// Applies a gate by its name, with angles written as OpenQASM 3 writes them: <c>theta</c>, or
    /// <c>2 * theta + pi / 2</c>. A name in them that the program does not have is a new parameter of the circuit.
    /// </summary>
    public void AppendExpressions(string name, IEnumerable<string> angles, IEnumerable<int> qubits)
    {
        var gate = Arguments.CheckText(name, nameof(name));
        ArgumentNullException.ThrowIfNull(angles);
        var places = Arguments.CheckCounts(qubits, nameof(qubits), $"A qubit of '{gate}'");
        QraceApi.QuantumCircuitAppendExpressions(Handle, gate, [.. angles], places);
    }

    /// <summary>Measures a qubit into a bit.</summary>
    public void Measure(int qubit, int clbit)
    {
        QraceApi.QuantumCircuitMeasure(
            Handle,
            Arguments.CheckCount(qubit, nameof(qubit)),
            Arguments.CheckCount(clbit, nameof(clbit)));
    }

    /// <summary>
    /// Measures each qubit of a list into the bit at its place in the other: <c>Measure([0, 1], [0, 1])</c>.
    /// If one of a list cannot be measured, those before it are.
    /// </summary>
    public void Measure(IEnumerable<int> qubits, IEnumerable<int> clbits)
    {
        var circuit = Handle;
        var places = Arguments.CheckCounts(qubits, nameof(qubits), "A qubit to measure");
        var bits = Arguments.CheckCounts(clbits, nameof(clbits), "A bit to measure into");
        if (places.Length != bits.Length)
        {
            var message = $"invalid input: {places.Length} qubits cannot be measured into {bits.Length} bits";
            throw new QraceException(message, ErrorKind.InvalidInput);
        }
        foreach (var (qubit, clbit) in places.Zip(bits))
        {
            QraceApi.QuantumCircuitMeasure(circuit, qubit, clbit);
        }
    }

    /// <summary>Measures every qubit into a new register of bits, <c>meas</c>, after a barrier.</summary>
    public void MeasureAll()
    {
        QraceApi.QuantumCircuitMeasureAll(Handle);
    }

    /// <summary>Puts a qubit back to 0.</summary>
    public void Reset(int qubit)
    {
        QraceApi.QuantumCircuitReset(Handle, Arguments.CheckCount(qubit, nameof(qubit)));
    }

    /// <summary>Puts a barrier on these qubits, or on all of them if none is given.</summary>
    public void Barrier(params int[] qubits)
    {
        QraceApi.QuantumCircuitBarrier(Handle, Arguments.CheckCounts(qubits, nameof(qubits), "A qubit of a barrier"));
    }

    /// <summary>Makes a qubit wait. A unit is <c>ns</c>, <c>us</c>, <c>ms</c> or <c>s</c>.</summary>
    public void Delay(double duration, int qubit, string unit)
    {
        Delay(duration, [qubit], unit);
    }

    /// <summary>
    /// Makes each qubit of a list wait, or all of them for an empty list. A unit is <c>ns</c>, <c>us</c>,
    /// <c>ms</c> or <c>s</c>.
    /// </summary>
    public void Delay(double duration, IEnumerable<int> qubits, string unit)
    {
        var places = Arguments.CheckCounts(qubits, nameof(qubits), "A qubit of a delay");
        QraceApi.QuantumCircuitDelay(Handle, duration, places, Arguments.CheckText(unit, nameof(unit)));
    }

    /// <summary>
    /// Makes a circuit with these parameters given values. The others stay parameters, and this circuit
    /// is not changed.
    /// </summary>
    public QuantumCircuit AssignParameters(IReadOnlyDictionary<string, double> values)
    {
        var (names, numbers) = Arguments.CheckNamedNumbers(values, nameof(values));
        return new QuantumCircuit(QraceApi.QuantumCircuitAssignParameters(Handle, names, numbers));
    }

    /// <summary>
    /// Makes a circuit of this one with another after it. Qubit n of the other is the n-th of
    /// <paramref name="qubits"/>, and its bit n the n-th of <paramref name="clbits"/>:
    /// <c>Compose(other, [2, 0])</c>. With none given, they are the first of this circuit's.
    /// </summary>
    public QuantumCircuit Compose(
        QuantumCircuit other,
        IEnumerable<int>? qubits = null,
        IEnumerable<int>? clbits = null)
    {
        ArgumentNullException.ThrowIfNull(other);
        var places = Arguments.CheckCounts(qubits ?? [], nameof(qubits), "A qubit to compose on");
        var bits = Arguments.CheckCounts(clbits ?? [], nameof(clbits), "A bit to compose on");
        return new QuantumCircuit(QraceApi.QuantumCircuitCompose(Handle, other.Handle, places, bits));
    }

    /// <summary>Makes the circuit that undoes this one: the inverse of each gate, the last first.</summary>
    public QuantumCircuit Inverse()
    {
        return new QuantumCircuit(QraceApi.QuantumCircuitInverse(Handle));
    }

    /// <summary>
    /// Makes the circuit that does what this one does where <paramref name="numCtrlQubits"/> more qubits
    /// are all 1. They are its first qubits, in a register <c>control</c>.
    /// </summary>
    public QuantumCircuit Control(int numCtrlQubits = 1)
    {
        var count = Arguments.CheckCount(numCtrlQubits, nameof(numCtrlQubits));
        return new QuantumCircuit(QraceApi.QuantumCircuitControl(Handle, count));
    }

    /// <summary>
    /// Makes the circuit that does this one <paramref name="exponent"/> times, or its inverse if that is
    /// below 0.
    /// </summary>
    public QuantumCircuit Power(int exponent)
    {
        return new QuantumCircuit(QraceApi.QuantumCircuitPower(Handle, exponent));
    }

    /// <summary>Counts the steps the circuit takes if operations on different qubits are done at once.</summary>
    public int Depth()
    {
        return (int)QraceApi.QuantumCircuitDepth(Handle);
    }

    /// <summary>Counts the gates, measurements, resets and delays of the circuit.</summary>
    public int Size()
    {
        return (int)QraceApi.QuantumCircuitSize(Handle);
    }

    /// <summary>Counts each operation of the circuit, by name.</summary>
    public IReadOnlyDictionary<string, int> CountOps()
    {
        using var counts = QraceApi.QuantumCircuitCountOps(Handle);
        return Counts.Read(counts).ToImmutableSortedDictionary(
            entry => entry.Key,
            entry => (int)entry.Value,
            StringComparer.Ordinal);
    }

    /// <summary>
    /// Lists what the circuit does: its loops are run, and its definitions opened down to the gates.
    /// </summary>
    public IReadOnlyList<Instruction> Instructions()
    {
        return Instruction.ReadAll(QraceApi.QuantumCircuitGetInstructions(Handle));
    }

    /// <summary>Writes the circuit as the text of an OpenQASM 3 program.</summary>
    public string ToQasm()
    {
        return QraceApi.QuantumCircuitToQasm(Handle)!;
    }

    /// <summary>Draws the circuit as text, for a terminal.</summary>
    public string Draw(DrawOptions? options = null)
    {
        using var handleOfOptions = QraceApi.DrawOptionsNew();
        if (options?.Fold is int fold)
        {
            QraceApi.DrawOptionsSetFold(handleOfOptions, fold);
        }
        return QraceApi.Draw(Handle, handleOfOptions)!;
    }

    /// <summary>Draws the circuit as the text of an SVG file, for a page.</summary>
    public string DrawSvg(SvgOptions? options = null)
    {
        using var handleOfOptions = QraceApi.SvgOptionsNew();
        if (options?.Fold is int fold)
        {
            QraceApi.SvgOptionsSetFold(handleOfOptions, fold);
        }
        if (options?.Width is double width)
        {
            QraceApi.SvgOptionsSetWidth(handleOfOptions, width);
        }
        if (options?.Scale is double scale)
        {
            QraceApi.SvgOptionsSetScale(handleOfOptions, scale);
        }
        if (options?.Theme is Theme theme)
        {
            QraceApi.SvgOptionsSetTheme(handleOfOptions, theme.ToNative());
        }
        return QraceApi.DrawSvg(Handle, handleOfOptions)!;
    }

    /// <summary>
    /// Draws the circuit as the text of a LaTeX file, for a paper. It uses the package quantikz.
    /// </summary>
    public string DrawLatex(LatexOptions? options = null)
    {
        using var handleOfOptions = QraceApi.LatexOptionsNew();
        if (options?.Fold is int fold)
        {
            QraceApi.LatexOptionsSetFold(handleOfOptions, fold);
        }
        return QraceApi.DrawLatex(Handle, handleOfOptions)!;
    }

    /// <summary>Gives the memory of the circuit back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
