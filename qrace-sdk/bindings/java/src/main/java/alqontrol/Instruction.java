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

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

import alqontrol.generated.AlqApi;
import alqontrol.generated.AlqInstructions;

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
    static List<Instruction> readAll(AlqInstructions handle) {
        try (handle) {
            List<Instruction> instructions = new ArrayList<>();
            long count = AlqApi.instructionsGetCount(handle);
            for (long index = 0; index < count; index++) {
                instructions.add(read(handle, index));
            }
            return List.copyOf(instructions);
        }
    }

    private static Instruction read(AlqInstructions handle, long index) {
        return new Instruction(
            AlqApi.instructionsGetName(handle, index),
            Arrays.stream(AlqApi.instructionsGetParams(handle, index)).boxed().toList(),
            toIntegers(AlqApi.instructionsGetQubits(handle, index)),
            toIntegers(AlqApi.instructionsGetClbits(handle, index)),
            readCondition(handle, index),
            readAll(AlqApi.instructionsGetIfBlock(handle, index)),
            readAll(AlqApi.instructionsGetElseBlock(handle, index)));
    }

    private static Condition readCondition(AlqInstructions handle, long index) {
        List<Integer> clbits = toIntegers(AlqApi.instructionsGetConditionClbits(handle, index));
        if (clbits.isEmpty()) {
            return null;
        }
        return new Condition(clbits, toIntegers(AlqApi.instructionsGetConditionValues(handle, index)));
    }

    private static List<Integer> toIntegers(long[] numbers) {
        return Arrays.stream(numbers).mapToObj(Math::toIntExact).toList();
    }
}
