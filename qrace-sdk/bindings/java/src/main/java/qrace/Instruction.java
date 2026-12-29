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

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

import qrace.generated.QraceApi;
import qrace.generated.QraceInstructions;

/**
 * One thing a circuit does.
 *
 * @param name The name of a gate, or {@code gphase}, {@code measure}, {@code reset}, {@code barrier},
 *     {@code delay}, {@code set_bit} or {@code if_else}.
 * @param params The angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to.
 * @param qubits The qubits it is on: the controls of a gate and then its targets.
 * @param clbits The bits it writes, after those that an {@code if_else} reads.
 * @param condition What an {@code if_else} is decided by, and null for any other instruction.
 * @param ifBlock What an {@code if_else} does if its condition holds.
 * @param elseBlock What it does if not.
 */
public record Instruction(
    String name,
    List<Double> params,
    List<Integer> qubits,
    List<Integer> clbits,
    Condition condition,
    List<Instruction> ifBlock,
    List<Instruction> elseBlock) {
    /** Copies instructions out of the library, and frees what it has for them. */
    static List<Instruction> readAll(QraceInstructions handle) {
        try (handle) {
            List<Instruction> instructions = new ArrayList<>();
            long count = QraceApi.instructionsGetCount(handle);
            for (long index = 0; index < count; index++) {
                instructions.add(read(handle, index));
            }
            return List.copyOf(instructions);
        }
    }

    private static Instruction read(QraceInstructions handle, long index) {
        return new Instruction(
            QraceApi.instructionsGetName(handle, index),
            Arrays.stream(QraceApi.instructionsGetParams(handle, index)).boxed().toList(),
            toIntegers(QraceApi.instructionsGetQubits(handle, index)),
            toIntegers(QraceApi.instructionsGetClbits(handle, index)),
            readCondition(handle, index),
            readAll(QraceApi.instructionsGetIfBlock(handle, index)),
            readAll(QraceApi.instructionsGetElseBlock(handle, index)));
    }

    private static Condition readCondition(QraceInstructions handle, long index) {
        List<Integer> clbits = toIntegers(QraceApi.instructionsGetConditionClbits(handle, index));
        if (clbits.isEmpty()) {
            return null;
        }
        return new Condition(clbits, toIntegers(QraceApi.instructionsGetConditionValues(handle, index)));
    }

    private static List<Integer> toIntegers(long[] numbers) {
        return Arrays.stream(numbers).mapToObj(Math::toIntExact).toList();
    }
}
