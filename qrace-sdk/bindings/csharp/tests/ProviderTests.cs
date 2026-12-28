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
using Alqontrol.Tests.Utils;

namespace Alqontrol.Tests;

public sealed class ProviderTests(StandIn standIn) : IClassFixture<StandIn>, IDisposable
{
    private const string AppToken = "app-token";

    private static readonly Dictionary<string, long> TenShotsOfABellPair = new() { ["00"] = 5, ["11"] = 5 };

    private static CancellationToken Cancellation => TestContext.Current.CancellationToken;

    private readonly Provider provider = new(standIn.Url, AppToken);

    public void Dispose()
    {
        provider.Dispose();
    }

    [Fact]
    public void The_backends_of_a_server_are_listed()
    {
        var backends = provider.Backends();

        Assert.Equal(["sim_3q", "offline"], backends.Select(backend => backend.Name));
        Assert.Equal([true, false], backends.Select(backend => backend.IsOnline));
        var simulator = backends[0];
        Assert.Equal((3, true), (simulator.NumQubits, simulator.IsSimulator));
        Assert.Equal(("2026.12.0", "Three qubits in a row"), (simulator.Version, simulator.Description));
    }

    [Fact]
    public void A_circuit_is_fitted_to_a_backend_run_and_counted()
    {
        using var backend = provider.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();
        using var target = backend.Target();
        var fitted = Transpiler.Transpile(circuit, target);

        using var job = backend.Run(fitted.Circuit, new RunOptions { Shots = 100 });

        Assert.Equal(JobStatus.Done, job.Wait(cancellationToken: Cancellation));
        var result = job.Result(Cancellation);
        Assert.Equal(100, result.Shots);
        Assert.Equal(new Dictionary<string, long> { ["00"] = 50, ["11"] = 50 }, result.GetCounts());
    }

    [Fact]
    public void Several_circuits_are_one_job()
    {
        using var backend = provider.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();
        using var measuredTwice = Circuits.NewBellPair();
        measuredTwice.MeasureAll();

        using var job = backend.Run([circuit, measuredTwice]);
        var result = job.Result(Cancellation);

        Assert.Equal(1024, result.Shots);
        Assert.Equal(new Dictionary<string, long> { ["00 00"] = 512, ["11 11"] = 512 }, result.GetCounts(1));
        Assert.Throws<ArgumentOutOfRangeException>(() => result.GetCounts(2));
    }

    [Fact]
    public void A_job_is_found_by_its_id()
    {
        using var backend = provider.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();
        using var sent = backend.Run(circuit, new RunOptions { Shots = 10 });

        using var found = provider.Job(sent.JobId);

        Assert.Equal(TenShotsOfABellPair, found.Result(Cancellation).GetCounts());
    }

    [Fact]
    public void A_job_is_cancelled()
    {
        using var backend = provider.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();
        using var job = backend.Run(circuit);

        job.Cancel();

        Assert.Equal(JobStatus.Cancelled, job.Status());
        Assert.True(JobStatus.Cancelled.IsFinal());
        var error = Assert.Throws<AlqontrolException>(() => job.Result(Cancellation));
        Assert.Equal(ErrorKind.BackendError, error.Kind);
        Assert.Contains("was cancelled", error.Message);
    }

    [Fact]
    public void A_job_that_does_not_end_is_waited_for_no_longer_than_asked()
    {
        using var job = provider.Job("queued-job");

        Assert.Equal(JobStatus.Queued, job.Wait(TimeSpan.FromMilliseconds(10), Cancellation));
        Assert.Equal(JobStatus.Queued, job.Wait(TimeSpan.Zero, Cancellation));
    }

    [Fact]
    public void Waiting_for_a_job_is_cancelled()
    {
        using var job = provider.Job("queued-job");
        using var cancellation = new CancellationTokenSource(TimeSpan.FromMilliseconds(200));
        var waited = Stopwatch.StartNew();

        Assert.Throws<OperationCanceledException>(() => job.Result(cancellation.Token));

        Assert.True(waited.Elapsed < TimeSpan.FromSeconds(10));
    }

    [Fact]
    public void A_timeout_below_zero_is_refused()
    {
        using var job = provider.Job("queued-job");

        Assert.Throws<ArgumentOutOfRangeException>("timeout", () => job.Wait(TimeSpan.FromSeconds(-1), Cancellation));
    }

    [Fact]
    public void A_provider_that_is_disposed_of_is_refused()
    {
        var disposed = new Provider(standIn.Url, AppToken);

        disposed.Dispose();

        Assert.Throws<ObjectDisposedException>(() => disposed.Backends());
    }

    [Fact]
    public void What_goes_wrong_has_a_kind_of_its_own()
    {
        using var failed = provider.Job("failed-job");
        AssertRefused(ErrorKind.BackendError, "qubit 0 is not calibrated", () => failed.Result(Cancellation));

        using var backend = provider.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();
        var tooMany = new RunOptions { Shots = 1_000_001 };
        AssertRefused(ErrorKind.InvalidInput, "at most 1000000 shots", () => backend.Run(circuit, tooMany));

        using var unknown = new Provider(standIn.Url, "another");
        AssertRefused(ErrorKind.InvalidInput, "the token is not valid", () => unknown.Backends());

        // Nothing listens on port 1.
        using var unreachable = new Provider("http://127.0.0.1:1");
        AssertRefused(ErrorKind.ConnectionError, "", () => unreachable.Backends());
    }

    private static void AssertRefused(ErrorKind kind, string message, Func<object> call)
    {
        var error = Assert.Throws<AlqontrolException>(call);
        Assert.Equal(kind, error.Kind);
        Assert.Contains(message, error.Message);
    }

    [Fact]
    public void A_client_with_a_key_sends_jobs_for_its_users()
    {
        using var backendItself = Provider.WithKey(standIn.Url, "lab", StandIn.ClientKey);
        using var ofAda = backendItself.ForUser("ada");
        using var ofBob = backendItself.ForUser("bob");
        using var backend = ofAda.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();

        using var job = backend.Run(circuit, new RunOptions { Shots = 10 });

        using var found = ofAda.Job(job.JobId);
        Assert.Equal(TenShotsOfABellPair, found.Result(Cancellation).GetCounts());
        Assert.Throws<AlqontrolException>(() => ofBob.Job(job.JobId));
    }

    [Fact]
    public void A_key_that_cannot_be_read_is_refused()
    {
        var refused = Assert.Throws<AlqontrolException>(
            () => Provider.WithKey(standIn.Url, "lab", "missing.key"));

        Assert.Equal(ErrorKind.InvalidInput, refused.Kind);
        Assert.Contains("missing.key", refused.Message);
    }
}
