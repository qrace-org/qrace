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

namespace Alqontrol;

/// <summary>
/// Checks of arguments before they reach the library, which has no negative counts and stops reading a
/// text at a zero character. Each gives the argument as the library takes it, or throws an exception that
/// names it.
/// </summary>
internal static class Arguments
{
    /// <summary>How many there are, or which one: a number from 0.</summary>
    internal static nuint CheckCount(int count, string name)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(count, name);
        return (nuint)count;
    }

    /// <summary>
    /// The numbers from 0 of a list. <paramref name="itemName"/> is what a message calls one of them.
    /// </summary>
    internal static nuint[] CheckCounts(IEnumerable<int> counts, string name, string itemName)
    {
        ArgumentNullException.ThrowIfNull(counts, name);
        var checkedCounts = new List<nuint>();
        foreach (var count in counts)
        {
            if (count < 0)
            {
                throw new ArgumentOutOfRangeException(name, count, $"{itemName} is a number from 0.");
            }
            checkedCounts.Add((nuint)count);
        }
        return [.. checkedCounts];
    }

    /// <summary>The names and the numbers of a dictionary, such as the values of parameters.</summary>
    internal static (string[] Names, double[] Numbers) CheckNamedNumbers(
        IReadOnlyDictionary<string, double> values,
        string name)
    {
        ArgumentNullException.ThrowIfNull(values, name);
        var names = new List<string>();
        var numbers = new List<double>();
        foreach (var (itemName, number) in values)
        {
            names.Add(CheckText(itemName, name));
            numbers.Add(number);
        }
        return ([.. names], [.. numbers]);
    }

    /// <summary>A text without a zero character.</summary>
    internal static string CheckText(string text, string name)
    {
        ArgumentNullException.ThrowIfNull(text, name);
        if (text.Contains('\0'))
        {
            throw new ArgumentException("The text has a zero character in it.", name);
        }
        return text;
    }
}
