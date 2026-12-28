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

using System.Diagnostics;

namespace Alqontrol.Tests.Utils;

/// <summary>Checks of calls on more than one thread.</summary>
internal static class Threads
{
    /// <summary>
    /// Checks that one thread can use what a call on another thread is given, without a wait until the call is
    /// done. The call has to take long enough for a wait to show: some tenths of a second.
    /// </summary>
    internal static async Task AssertUsableDuring(Action call, Action use)
    {
        var cancellation = TestContext.Current.CancellationToken;
        var start = Stopwatch.GetTimestamp();
        call();
        var timeOfCall = Stopwatch.GetElapsedTime(start);

        var work = Task.Run(call, cancellation);
        var longestWait = TimeSpan.Zero;
        // Used until the call is done, so that it does not matter when the other thread begins.
        while (!work.IsCompleted)
        {
            var asked = Stopwatch.GetTimestamp();
            use();
            var wait = Stopwatch.GetElapsedTime(asked);
            longestWait = wait > longestWait ? wait : longestWait;
            await Task.Delay(1, cancellation);
        }

        await work;
        var times = $"waited {longestWait.TotalMilliseconds} ms for a call of {timeOfCall.TotalMilliseconds} ms";
        Assert.True(longestWait < timeOfCall / 2, times);
    }
}
