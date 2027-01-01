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
//

package qrace_test

import (
	"testing"
	"time"

	qrace "github.com/qrace-org/qrace-go/sdk"
	. "github.com/qrace-org/qrace-go/sdk/internal/testutils"
)

// When someone else has booked the backend, for an hour.
var nine = time.Date(2100, time.January, 1, 9, 0, 0, 0, time.UTC)

func TestABackendIsBookedAndTheBookingMovedAndCancelled(t *testing.T) {
	backend := getSimulator(t)

	id := Must(backend.CreateBooking(t.Context(), nine.Add(time.Hour), nine.Add(2*time.Hour)))
	changed := backend.ChangeBooking(t.Context(), id, nine.Add(3*time.Hour), nine.Add(4*time.Hour))
	mine := Must(backend.MyBookings(t.Context()))
	all := Must(backend.Bookings(t.Context()))
	cancelled := backend.CancelBooking(t.Context(), id)

	RequireEqual(t, changed, nil)
	RequireEqual(t, cancelled, nil)
	moved := qrace.Booking{ID: id, UserID: "ada", StartsAt: nine.Add(3 * time.Hour), EndsAt: nine.Add(4 * time.Hour)}
	RequireEqual(t, len(mine), 1)
	RequireEqual(t, mine[0], moved)
	RequireEqual(t, len(all), 2)
	RequireEqual(t, all[0].UserID, "")
	RequireEqual(t, all[0].StartsAt, nine)
	RequireEqual(t, len(Must(backend.MyBookings(t.Context()))), 0)
	_, taken := backend.CreateBooking(t.Context(), nine, nine.Add(time.Hour))
	RequireRefused(t, taken, qrace.InvalidInput, "another booking is in the way")
}

func TestTheRulesForBookingsAreRead(t *testing.T) {
	rules := Must(getSimulator(t).BookingRules(t.Context()))

	RequireEqual(t, rules, qrace.BookingRules{
		MinLength:    time.Minute,
		MaxLength:    2 * time.Hour,
		MaxPerDay:    4,
		MaxIdleTime:  5 * time.Minute,
		MaxDaysAhead: 14,
	})
}

func TestTheProjectsOfAUserAreListedWithTheTimeLeft(t *testing.T) {
	projects := Must(makeProvider(StandInToken).Projects(t.Context()))

	RequireEqual(t, len(projects), 2)
	RequireEqual(t, projects[0].IsPersonal, true)
	RequireEqual(t, projects[1], qrace.Project{
		ID:             "project-2",
		Name:           "Qubit physics",
		Description:    "Coherence of new chips",
		IsPulseAllowed: true,
		QPUSeconds:     -1.5,
	})
}

func TestTimeIsAskedForAndTheAnswerRead(t *testing.T) {
	provider := makeProvider(StandInToken)

	id := Must(provider.CreateTimeRequest(t.Context(), "project-2", 7200, "One more sweep"))

	requests := Must(provider.Requests(t.Context()))
	RequireEqual(t, len(requests), 2)
	RequireEqual(t, requests[0].ID, id)
	RequireEqual(t, requests[0].Reason, "One more sweep")
	RequireEqual(t, requests[0].Status.String(), "pending")
	RequireEqual(t, requests[1], qrace.Request{
		ID:                "granted-request",
		Kind:              "time",
		ProjectName:       "Qubit physics",
		QPUSeconds:        3600,
		Reason:            "A sweep of all couplers",
		Status:            qrace.RequestStatusGranted,
		Answer:            "Half of it for now",
		GrantedQPUSeconds: 1800,
		CreatedAt:         time.Date(2026, time.December, 28, 10, 0, 0, 0, time.UTC),
	})
}

func TestAJobTakesTheTimeOfTheProjectItNames(t *testing.T) {
	backend := getSimulator(t)

	job := Must(backend.Run(t.Context(), makeBellPairs(), &qrace.RunOptions{ProjectID: "project-1"}))
	_, refused := backend.Run(t.Context(), makeBellPairs(), &qrace.RunOptions{ProjectID: "project-3"})

	RequireEqual(t, Must(job.Wait(t.Context(), nil)), qrace.JobStatusDone)
	RequireRefused(t, refused, qrace.InvalidInput, "there is no such project")
}
