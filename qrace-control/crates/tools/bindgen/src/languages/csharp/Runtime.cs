// This code is part of rfqontrol.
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

#nullable enable

namespace __NAMESPACE__;

using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

/// <summary>A failure the library reported.</summary>
public sealed class __PREFIX__Exception : Exception
{
    internal __PREFIX__Exception(__STATUS__ kind, string message, uint line, uint column, string? detail)
        : base(message)
    {
        Kind = kind;
        Line = line;
        Column = column;
        Detail = detail;
    }

    /// <summary>What kind of failure it is.</summary>
    public __STATUS__ Kind { get; }

    /// <summary>The line of a program's text the failure is at, from 1, or 0 if it is at none.</summary>
    public uint Line { get; }

    /// <summary>The column of a program's text the failure is at, from 1, or 0 if it is at none.</summary>
    public uint Column { get; }

    /// <summary>What a program is refused for, as JSON, or null.</summary>
    public string? Detail { get; }
}

/// <summary>
/// Something the library keeps for its caller. It is freed when it is disposed of, or when
/// the garbage collector finds it unused. One call uses it at a time: a call on another
/// thread waits its turn.
/// </summary>
public abstract class __PREFIX__Handle : SafeHandle
{
    private protected __PREFIX__Handle(nint pointer)
        : base(0, ownsHandle: true)
    {
        SetHandle(pointer);
    }

    /// <inheritdoc/>
    public override bool IsInvalid => handle == 0;

    /// <inheritdoc/>
    protected override bool ReleaseHandle()
    {
        Free(handle);
        return true;
    }

    private protected abstract void Free(nint pointer);

    /// <summary>Entered by the thread whose call is using the handle, which the library lets one do.</summary>
    internal object Turn { get; } = new();
}

/// <summary>
/// The turn of one call to use a handle: no other thread uses it, and it is not freed, until
/// this is disposed of.
/// </summary>
internal ref struct HandleUse
{
    private readonly __PREFIX__Handle? handle;
    private bool isHeld;
    private bool isEntered;

    internal HandleUse(__PREFIX__Handle? handle)
    {
        this.handle = handle;
        isHeld = false;
        isEntered = false;
        if (handle is null)
        {
            return;
        }
        Monitor.Enter(handle.Turn, ref isEntered);
        try
        {
            handle.DangerousAddRef(ref isHeld);
        }
        catch
        {
            Dispose();
            throw;
        }
    }

    internal readonly nint Pointer => handle is null ? 0 : handle.DangerousGetHandle();

    public void Dispose()
    {
        if (isHeld)
        {
            handle!.DangerousRelease();
            isHeld = false;
        }
        if (isEntered)
        {
            Monitor.Exit(handle!.Turn);
            isEntered = false;
        }
    }
}

/// <summary>The memory a call's arguments are copied to, freed when the call is over.</summary>
internal sealed unsafe class Arena : IDisposable
{
    private readonly List<nint> blocks = [];

    /// <summary>Memory for <paramref name="count"/> values, zeroed, or null for none.</summary>
    internal T* Allocate<T>(int count)
        where T : unmanaged
    {
        if (count == 0)
        {
            return null;
        }
        var block = NativeMemory.AllocZeroed((nuint)count, (nuint)sizeof(T));
        blocks.Add((nint)block);
        return (T*)block;
    }

    internal T* Value<T>(T value)
        where T : unmanaged
    {
        var block = Allocate<T>(1);
        *block = value;
        return block;
    }

    internal T* Copy<T>(T[] values)
        where T : unmanaged
    {
        var block = Allocate<T>(values.Length);
        values.AsSpan().CopyTo(new Span<T>(block, values.Length));
        return block;
    }

    internal byte* Bools(bool[] values)
    {
        var block = Allocate<byte>(values.Length);
        for (var i = 0; i < values.Length; i++)
        {
            block[i] = (byte)(values[i] ? 1 : 0);
        }
        return block;
    }

    /// <summary>The text as zero-terminated UTF-8, or null for null.</summary>
    internal byte* Text(string? text)
    {
        if (text is null)
        {
            return null;
        }
        var length = Encoding.UTF8.GetByteCount(text);
        var block = Allocate<byte>(length + 1);
        Encoding.UTF8.GetBytes(text, new Span<byte>(block, length));
        return block;
    }

    internal byte** Texts(string?[] texts)
    {
        var block = (byte**)Allocate<nint>(texts.Length);
        for (var i = 0; i < texts.Length; i++)
        {
            block[i] = Text(texts[i]);
        }
        return block;
    }

    internal static string? ReadText(byte* text)
    {
        return Marshal.PtrToStringUTF8((nint)text);
    }

    internal static T[] ReadArray<T>(T* values, nuint count)
        where T : unmanaged
    {
        return values == null ? [] : new ReadOnlySpan<T>(values, checked((int)count)).ToArray();
    }

    internal static bool[] ReadBools(byte* values, nuint count)
    {
        var bools = new bool[values == null ? 0 : checked((int)count)];
        for (var i = 0; i < bools.Length; i++)
        {
            bools[i] = values[i] != 0;
        }
        return bools;
    }

    internal static string?[] ReadTexts(byte** texts, nuint count)
    {
        var read = new string?[texts == null ? 0 : checked((int)count)];
        for (var i = 0; i < read.Length; i++)
        {
            read[i] = ReadText(texts[i]);
        }
        return read;
    }

    /// <summary>The value, if its enum has it: the library must not be given one it has not.</summary>
    internal static T Checked<T>(T value)
        where T : struct, Enum
    {
        if (!Enum.IsDefined(value))
        {
            throw new ArgumentOutOfRangeException(nameof(value), value, $"{typeof(T).Name} has no variant {value}");
        }
        return value;
    }

    /// <summary>
    /// The length the arrays share. An array that is empty is passed as null, so it may be
    /// beside one that is not; two that are not empty must be as long as each other.
    /// </summary>
    internal static nuint Length(string name, params int[] lengths)
    {
        var shared = 0;
        foreach (var length in lengths)
        {
            if (length != 0 && shared != 0 && length != shared)
            {
                throw new ArgumentException($"the arrays that '{name}' counts differ in length: {shared} and {length}");
            }
            shared = Math.Max(shared, length);
        }
        return (nuint)shared;
    }

    /// <summary>Checks that an array fits the <paramref name="size"/> values C keeps in place.</summary>
    internal static void CheckSize(string name, int length, int size, bool isExact)
    {
        if (length > size || (isExact && length != size))
        {
            throw new ArgumentException($"'{name}' holds {length} values, and takes {(isExact ? "" : "at most ")}{size}");
        }
    }

    public void Dispose()
    {
        foreach (var block in blocks)
        {
            NativeMemory.Free((void*)block);
        }
        blocks.Clear();
    }
}
