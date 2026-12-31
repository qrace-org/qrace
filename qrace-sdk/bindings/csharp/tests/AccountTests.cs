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

using Qrace.Tests.Utils;

namespace Qrace.Tests;

public sealed class AccountTests(StandIn standIn) : IClassFixture<StandIn>, IDisposable
{
    // When someone else has booked the backend, for an hour.
    private static readonly DateTimeOffset Nine = new(2100, 1, 1, 9, 0, 0, TimeSpan.Zero);

    private readonly Provider provider = new(standIn.Url, "app-token");

    public void Dispose()
    {
        provider.Dispose();
    }

    [Fact]
    public void A_backend_is_booked_and_the_booking_moved_and_cancelled()
    {
        using var backend = provider.GetBackend("sim_3q");

        var id = backend.CreateBooking(Nine.AddHours(1), Nine.AddHours(2));
        backend.ChangeBooking(id, Nine.AddHours(3), Nine.AddHours(4));
        var mine = Assert.Single(backend.MyBookings());
        var all = backend.Bookings();
        backend.CancelBooking(id);

        Assert.Equal((id, "ada"), (mine.Id, mine.UserId));
        Assert.Equal((Nine.AddHours(3), Nine.AddHours(4)), (mine.StartsAt, mine.EndsAt));
        Assert.Equal(2, all.Count);
        Assert.Equal(("", Nine), (all[0].UserId, all[0].StartsAt));
        Assert.Empty(backend.MyBookings());
        var taken = Assert.Throws<QraceException>(() => backend.CreateBooking(Nine, Nine.AddHours(1)));
        Assert.Equal(ErrorKind.InvalidInput, taken.Kind);
        Assert.Contains("another booking is in the way", taken.Message);
    }

    [Fact]
    public void The_rules_for_bookings_are_read()
    {
        using var backend = provider.GetBackend("sim_3q");

        var expected = new BookingRules
        {
            MinLength = TimeSpan.FromMinutes(1),
            MaxLength = TimeSpan.FromHours(2),
            MaxPerDay = 4,
            MaxIdleTime = TimeSpan.FromMinutes(5),
            MaxDaysAhead = 14,
        };
        Assert.Equal(expected, backend.BookingRules());
    }

    [Fact]
    public void The_projects_of_a_user_are_listed_with_the_time_left()
    {
        var projects = provider.Projects();

        var expected = new Project
        {
            Id = "project-2",
            Name = "Qubit physics",
            Description = "Coherence of new chips",
            IsPersonal = false,
            IsActive = false,
            IsPulseAllowed = true,
            QpuSeconds = -1.5,
        };
        Assert.Equal(2, projects.Count);
        Assert.True(projects[0].IsPersonal);
        Assert.Equal(expected, projects[1]);
    }

    [Fact]
    public void Time_is_asked_for_and_the_answer_read()
    {
        var id = provider.CreateTimeRequest("project-2", 7200, "One more sweep");

        var requests = provider.Requests();
        var expected = new Request
        {
            Id = "granted-request",
            Kind = "time",
            ProjectName = "Qubit physics",
            QpuSeconds = 3600,
            Reason = "A sweep of all couplers",
            Status = RequestStatus.Granted,
            Answer = "Half of it for now",
            GrantedQpuSeconds = 1800,
            CreatedAt = new DateTimeOffset(2026, 12, 28, 10, 0, 0, TimeSpan.Zero),
        };
        Assert.Equal(2, requests.Count);
        Assert.Equal((id, "One more sweep"), (requests[0].Id, requests[0].Reason));
        Assert.Equal(RequestStatus.Pending, requests[0].Status);
        Assert.Equal(expected, requests[1]);
    }

    [Fact]
    public void A_job_takes_the_time_of_the_project_it_names()
    {
        using var backend = provider.GetBackend("sim_3q");
        using var circuit = Circuits.NewBellPair();

        using var job = backend.Run(circuit, new RunOptions { ProjectId = "project-1" });

        Assert.Equal(JobStatus.Done, job.Wait(cancellationToken: TestContext.Current.CancellationToken));
        var refused = Assert.Throws<QraceException>(
            () => backend.Run(circuit, new RunOptions { ProjectId = "project-3" }));
        Assert.Contains("there is no such project", refused.Message);
    }
}
