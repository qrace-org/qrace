// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

package alqontrol;

import alqontrol.generated.AlqApi;
import alqontrol.generated.AlqCoupling;
import alqontrol.generated.AlqTarget;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.stream.LongStream;

/** A device to fit circuits to: its qubits, which of them are coupled, and its gates. */
public final class Target implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final AlqTarget handle;

    /**
     * Makes a device of qubits counted from 0:
     * {@code new Target(2, List.of(new Coupling(0, 1)), List.of("rx", "ry", "rz", "cz"))}.
     *
     * @param numQubits How many qubits it has.
     * @param couplingMap The pairs of qubits a gate can be on, either way round.
     * @param basisGates Its gates, by the names {@code stdgates.inc} has for them.
     */
    public Target(int numQubits, List<Coupling> couplingMap, List<String> basisGates) {
        Objects.requireNonNull(couplingMap, "couplingMap");
        Objects.requireNonNull(basisGates, "basisGates");
        List<AlqCoupling> couplings = new ArrayList<>();
        for (Coupling coupling : couplingMap) {
            Objects.requireNonNull(coupling, "couplingMap");
            List<Integer> pair = List.of(coupling.qubit1(), coupling.qubit2());
            long[] qubits = Arguments.checkCounts(pair, "couplingMap", "a qubit of a pair");
            couplings.add(new AlqCoupling(qubits[0], qubits[1]));
        }
        List<String> gates = new ArrayList<>();
        for (String gate : basisGates) {
            gates.add(Arguments.checkText(gate, "basisGates"));
        }
        handle = AlqApi.targetNew(
            Arguments.checkCount(numQubits, "numQubits"),
            couplings.toArray(AlqCoupling[]::new),
            gates.toArray(String[]::new));
    }

    private Target(AlqTarget handle) {
        this.handle = handle;
    }

    /**
     * Makes the device a device configuration of rfqontrol describes, from the text of its JSON or YAML
     * file. Qubits and couplings that are not calibrated are left out.
     */
    public static Target fromDeviceConfig(String text) {
        return new Target(AlqApi.targetFromDeviceConfig(Arguments.checkText(text, "text")));
    }

    /** The numbers of its qubits. One may be missing, as that of a qubit out of use. */
    public List<Integer> qubits() {
        return toList(AlqApi.targetGetQubits(getHandle()));
    }

    /** The pairs of qubits a gate can be on, either way round. */
    public List<Coupling> couplingMap() {
        List<Coupling> couplingMap = new ArrayList<>();
        long count = AlqApi.targetGetCouplingCount(getHandle());
        for (long index = 0; index < count; index++) {
            AlqCoupling coupling = AlqApi.targetGetCoupling(getHandle(), index);
            couplingMap.add(new Coupling(
                Math.toIntExact(coupling.qubit1()),
                Math.toIntExact(coupling.qubit2())));
        }
        return List.copyOf(couplingMap);
    }

    /** Gives the memory of the target back now. */
    @Override
    public void close() {
        handle.close();
    }

    AlqTarget getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the target is closed");
        }
        return handle;
    }

    /** The numbers of qubits the library gives, as a list that cannot be changed. */
    static List<Integer> toList(long[] qubits) {
        return LongStream.of(qubits).mapToObj(Math::toIntExact).toList();
    }
}
