# This code is part of alqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

library(alqontrol)

source("utils/checks.R")
source("utils/circuits.R")
source("utils/stand_in.R")

stand_in <- start_stand_in()
server <- provider(stand_in$url, "app-token")
backend <- server$get_backend("sim_3q")

# The seconds that a call takes to be left by an interrupt, which this process is sent shortly after it starts.
time_interrupted <- function(call) {
  system(paste("(sleep 0.3; kill -INT", Sys.getpid(), ") &"))
  started <- Sys.time()
  tryCatch(
    {
      force(call)
      stop("it was not interrupted")
    },
    interrupt = function(condition) as.numeric(Sys.time() - started, units = "secs")
  )
}

test("The backends are listed with what they are", {
  backends <- server$backends()

  stopifnot(identical(vapply(backends, function(listed) listed$name, ""), c("sim_3q", "offline")))
  stopifnot(identical(vapply(backends, function(listed) listed$is_online, NA), c(TRUE, FALSE)))
  simulator <- backends[[1]]
  stopifnot(simulator$num_qubits == 3, simulator$is_simulator)
  stopifnot(simulator$version == "2026.12.0", simulator$description == "Three qubits in a row")
  stopifnot(identical(capture.output(print(simulator)), "<alqontrol backend sim_3q>"))
})

test("A client with a key sends jobs for its users", {
  backend_itself <- provider_with_key(stand_in$url, "lab", "../../../crates/remote/stand-in/client_key.pem")
  of_ada <- backend_itself$for_user("ada")

  job <- of_ada$get_backend("sim_3q")$run(make_bell_pair(), shots = 10)

  stopifnot(identical(of_ada$job(job$job_id)$result()$get_counts(), c("00" = 5, "11" = 5)))
  get_error(backend_itself$for_user("bob")$job(job$job_id), job$job_id)
  get_error(provider_with_key(stand_in$url, "lab", "missing.key"), "missing.key")
})

test("A circuit fitted to a backend is run on it", {
  fitted <- transpile(make_bell_pair(), backend$target())

  job <- backend$run(fitted$circuit, shots = 100)

  stopifnot(job$wait() == "done")
  result <- job$result()
  stopifnot(result$shots == 100, identical(result$get_counts(), c("00" = 50, "11" = 50)))
})

test("The circuits of a job have counts of their own", {
  result <- backend$run(list(make_bell_pair(), make_bell_pair()$measure_all()))$result()

  stopifnot(result$shots == 1024, identical(result$get_counts(2), c("00 00" = 512, "11 11" = 512)))
  for (circuit in list(0, 3, 1.5, "1")) {
    get_error(result$get_counts(circuit), "`circuit` must be a number from 1 to 2")
  }
})

test("A job is found by its id", {
  sent <- backend$run(make_bell_pair(), shots = 10)

  found <- server$job(sent$job_id)

  stopifnot(identical(found$result()$get_counts(), c("00" = 5, "11" = 5)))
  stopifnot(identical(capture.output(print(found)), paste0("<alqontrol job ", sent$job_id, ">")))
})

test("A cancelled job has no result", {
  job <- backend$run(make_bell_pair())

  job$cancel()

  stopifnot(job$status() == "cancelled")
  stopifnot(is_alqontrol_error(get_error(job$result(), "was cancelled"), "backend_error"))
})

test("A status is final once the job has ended", {
  statuses <- c("queued", "running", "done", "cancelled", "failed")

  stopifnot(identical(is_final_status(statuses), c(FALSE, FALSE, TRUE, TRUE, TRUE)))
})

test("Waiting ends at its timeout", {
  stopifnot(server$job("queued-job")$wait(timeout = 0.01) == "queued")
  stopifnot(server$job("queued-job")$wait(timeout = 0) == "queued")
})

test("Waiting is cut short by an interrupt", {
  stopifnot(time_interrupted(server$job("queued-job")$wait()) < 10)
  stopifnot(time_interrupted(server$job("queued-job")$result()) < 10)
})

test("A timeout that is no time is refused", {
  job <- server$job("queued-job")

  for (timeout in list(-1, NaN, NA_real_, "1", c(1, 2))) {
    get_error(job$wait(timeout = timeout), "`timeout` must be one number of seconds")
  }
})

test("What the server refuses is an error of its kind", {
  refused <- function(call, kind, text) stopifnot(is_alqontrol_error(get_error(call, text), kind))

  refused(server$job("failed-job")$result(), "backend_error", "qubit 0 is not calibrated")
  refused(backend$run(make_bell_pair(), shots = 1000001), "invalid_input", "at most 1000000 shots")
  refused(provider(stand_in$url, "another")$backends(), "invalid_input", "the token is not valid")
  refused(provider("http://127.0.0.1:1")$backends(), "connection_error", "")
})

test("A backend that is closed is refused", {
  closed <- server$get_backend("sim_3q")

  close(closed)

  get_error(closed$target())
})

close(stand_in$input)
