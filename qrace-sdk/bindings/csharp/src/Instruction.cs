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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>One thing a circuit does.</summary>
/// <param name="Name">
/// The name of a gate, or <c>gphase</c>, <c>measure</c>, <c>reset</c>, <c>barrier</c>, <c>delay</c>, <c>set_bit</c> or
/// <c>if_else</c>.
/// </param>
/// <param name="Params">The angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to.</param>
/// <param name="Qubits">The qubits it is on: the controls of a gate and then its targets.</param>
/// <param name="Clbits">The bits it writes, after those that an <c>if_else</c> reads.</param>
/// <param name="Condition">What an <c>if_else</c> is decided by, and null for any other instruction.</param>
/// <param name="IfBlock">What an <c>if_else</c> does if its condition holds.</param>
/// <param name="ElseBlock">What it does if not.</param>
public sealed record Instruction(
    string Name,
    IReadOnlyList<double> Params,
    IReadOnlyList<int> Qubits,
    IReadOnlyList<int> Clbits,
    Condition? Condition,
    IReadOnlyList<Instruction> IfBlock,
    IReadOnlyList<Instruction> ElseBlock)
{
    /// <summary>Whether another has the same values: a record compares lists by which list they are.</summary>
    public bool Equals(Instruction? other)
    {
        return other is not null
            && Name == other.Name
            && Params.SequenceEqual(other.Params)
            && Qubits.SequenceEqual(other.Qubits)
            && Clbits.SequenceEqual(other.Clbits)
            && Condition == other.Condition
            && IfBlock.SequenceEqual(other.IfBlock)
            && ElseBlock.SequenceEqual(other.ElseBlock);
    }

    /// <summary>A number that is the same for instructions that are equal.</summary>
    public override int GetHashCode()
    {
        return HashCode.Combine(Name, Params.Count, Qubits.Count, Clbits.Count);
    }

    /// <summary>Copies instructions out of the library, and frees what it has for them.</summary>
    internal static IReadOnlyList<Instruction> ReadAll(AlqInstructions handle)
    {
        using (handle)
        {
            var instructions = new List<Instruction>();
            var count = AlqApi.InstructionsGetCount(handle);
            for (nuint index = 0; index < count; index++)
            {
                instructions.Add(Read(handle, index));
            }
            return instructions;
        }
    }

    private static Instruction Read(AlqInstructions handle, nuint index)
    {
        return new Instruction(
            AlqApi.InstructionsGetName(handle, index)!,
            AlqApi.InstructionsGetParams(handle, index),
            ToIntegers(AlqApi.InstructionsGetQubits(handle, index)),
            ToIntegers(AlqApi.InstructionsGetClbits(handle, index)),
            ReadCondition(handle, index),
            ReadAll(AlqApi.InstructionsGetIfBlock(handle, index)),
            ReadAll(AlqApi.InstructionsGetElseBlock(handle, index)));
    }

    private static Condition? ReadCondition(AlqInstructions handle, nuint index)
    {
        var clbits = AlqApi.InstructionsGetConditionClbits(handle, index);
        if (clbits.Length == 0)
        {
            return null;
        }
        var values = AlqApi.InstructionsGetConditionValues(handle, index);
        return new Condition(ToIntegers(clbits), Array.ConvertAll(values, value => (int)value));
    }

    private static int[] ToIntegers(nuint[] numbers)
    {
        return Array.ConvertAll(numbers, number => (int)number);
    }
}
