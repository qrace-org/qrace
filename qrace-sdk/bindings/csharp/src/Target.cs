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

using Qrace.Generated;

namespace Qrace;

/// <summary>
/// A device, as a circuit is fitted to it: its qubits, its gates and which qubits are coupled.
/// </summary>
public sealed class Target : IDisposable
{
    private readonly QraceTarget handle;

    /// <summary>
    /// Makes a device of qubits counted from 0:
    /// <c>new Target(3, [(0, 1), (1, 2)], ["rx", "ry", "rz", "cz"])</c>.
    /// </summary>
    /// <param name="numQubits">How many qubits it has.</param>
    /// <param name="couplingMap">The pairs of qubits a gate can be on, either way round.</param>
    /// <param name="basisGates">Its gates, by the names <c>stdgates.inc</c> has for them.</param>
    public Target(int numQubits, IEnumerable<(int Qubit1, int Qubit2)> couplingMap, IEnumerable<string> basisGates)
    {
        ArgumentNullException.ThrowIfNull(couplingMap);
        ArgumentNullException.ThrowIfNull(basisGates);
        var couplings = new List<QraceCoupling>();
        foreach (var (qubit1, qubit2) in couplingMap)
        {
            var pair = Arguments.CheckCounts([qubit1, qubit2], nameof(couplingMap), "A qubit of a pair");
            couplings.Add(new QraceCoupling { Qubit1 = pair[0], Qubit2 = pair[1] });
        }
        var gates = new List<string>();
        foreach (var gate in basisGates)
        {
            gates.Add(Arguments.CheckText(gate, nameof(basisGates)));
        }
        handle = QraceApi.TargetNew(Arguments.CheckCount(numQubits, nameof(numQubits)), [.. couplings], [.. gates]);
    }

    internal Target(QraceTarget handle)
    {
        this.handle = handle;
    }

    /// <summary>
    /// Makes the device a device configuration of qrace-control describes, from the text of its JSON or YAML
    /// file. Qubits and couplings that are not calibrated are left out.
    /// </summary>
    public static Target FromDeviceConfig(string text)
    {
        return new Target(QraceApi.TargetFromDeviceConfig(Arguments.CheckText(text, nameof(text))));
    }

    /// <summary>The numbers of its qubits. One may be missing, as that of a qubit out of use.</summary>
    public IReadOnlyList<int> Qubits => Array.ConvertAll(QraceApi.TargetGetQubits(Handle), qubit => (int)qubit);

    /// <summary>The pairs of qubits a gate can be on, either way round.</summary>
    public IReadOnlyList<(int Qubit1, int Qubit2)> CouplingMap
    {
        get
        {
            var couplingMap = new List<(int, int)>();
            var count = QraceApi.TargetGetCouplingCount(Handle);
            for (nuint index = 0; index < count; index++)
            {
                var coupling = QraceApi.TargetGetCoupling(Handle, index);
                couplingMap.Add(((int)coupling.Qubit1, (int)coupling.Qubit2));
            }
            return couplingMap;
        }
    }

    internal QraceTarget Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>Gives the memory of the target back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
