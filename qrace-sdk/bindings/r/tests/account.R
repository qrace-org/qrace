# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

library(qrace)

source("utils/checks.R")
source("utils/circuits.R")
source("utils/stand_in.R")

stand_in <- start_stand_in()
server <- provider(stand_in$url, "app-token")
backend <- server$get_backend("sim_3q")

# An hour of 1 January 2100.
get_time <- function(hour) {
  as.POSIXct("2100-01-01", tz = "UTC") + hour * 3600
}

test("A backend is booked and the booking moved and cancelled", {
  id <- backend$create_booking(get_time(10), get_time(11))
  backend$change_booking(id, get_time(12), get_time(13))
  mine <- backend$my_bookings()
  all <- backend$bookings()
  backend$cancel_booking(id)

  stopifnot(length(mine) == 1, mine[[1]]$id == id, mine[[1]]$user_id == "ada")
  stopifnot(mine[[1]]$starts_at == get_time(12), mine[[1]]$ends_at == get_time(13))
  stopifnot(length(all) == 2, all[[1]]$user_id == "", all[[1]]$starts_at == get_time(9))
  stopifnot(length(backend$my_bookings()) == 0)
  # From 9 to 10, someone else has booked it.
  taken <- get_error(backend$create_booking(get_time(9), get_time(10)), "another booking is in the way")
  stopifnot(is_qrace_error(taken, "invalid_input"))
  get_error(backend$create_booking("9:00", "10:00"), "`starts_at` must be one time")
})

test("The rules for bookings are read", {
  rules <- backend$booking_rules()

  stopifnot(rules$min_length == 60, rules$max_length == 7200, rules$max_per_day == 4)
  stopifnot(rules$max_idle_time == 300, rules$max_days_ahead == 14)
})

test("The projects of a user are listed with the time left", {
  projects <- server$projects()

  stopifnot(length(projects) == 2, projects[[1]]$is_personal)
  shared <- projects[[2]]
  stopifnot(shared$id == "project-2", shared$name == "Qubit physics", shared$description == "Coherence of new chips")
  stopifnot(!shared$is_personal, !shared$is_active, shared$is_pulse_allowed, shared$qpu_seconds == -1.5)
})

test("Time is asked for and the answer read", {
  id <- server$create_time_request("project-2", 7200, "One more sweep")

  requests <- server$requests()
  stopifnot(length(requests) == 2)
  pending <- requests[[1]]
  stopifnot(pending$id == id, pending$reason == "One more sweep", pending$status == "pending")
  granted <- requests[[2]]
  stopifnot(granted$kind == "time", granted$project_name == "Qubit physics", granted$qpu_seconds == 3600)
  stopifnot(granted$status == "granted", granted$answer == "Half of it for now", granted$granted_qpu_seconds == 1800)
  stopifnot(granted$created_at == as.POSIXct("2026-12-28 10:00", tz = "UTC"))
})

test("A job takes the time of the project it names", {
  job <- backend$run(make_bell_pair(), project_id = "project-1")

  stopifnot(job$wait() == "done")
  get_error(backend$run(make_bell_pair(), project_id = "project-3"), "there is no such project")
})

close(stand_in$input)
