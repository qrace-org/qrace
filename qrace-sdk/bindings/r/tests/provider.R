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
  stopifnot(simulator$version == "2027.1.0-rc.5", simulator$description == "Three qubits in a row")
  stopifnot(identical(capture.output(print(simulator)), "<qrace backend sim_3q>"))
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

test("The bits of each shot come in order", {
  result <- backend$run(make_bell_pair(), shots = 3)$result()

  stopifnot(result$meas_level == 2, identical(result$get_memory(), c("00", "11", "00")))
  stopifnot(is_qrace_error(get_error(result$get_points(), "levels 0 and 1 only"), "invalid_input"))
})

test("The points of each measured bit are read", {
  single <- backend$run(make_bell_pair(), shots = 2, meas_level = 1)$result()
  average <- backend$run(make_bell_pair(), shots = 2, meas_level = 1, meas_return = "avg")$result()

  points <- list(c(-1 + 0.5i, 1 + 0.5i), c(-1 + 1.5i, 1 + 1.5i))
  stopifnot(single$meas_level == 1, identical(single$get_points(), points))
  stopifnot(identical(average$get_points(), list(0.5i, 1.5i)))
  stopifnot(is_qrace_error(get_error(single$get_counts(), "level 2 only"), "invalid_input"))
})

test("The signal is read", {
  result <- backend$run(make_bell_pair(), shots = 2, meas_level = 0)$result()

  stopifnot(result$meas_level == 0, identical(result$get_points(), list(0:3 + 0.5i, 0:3 + 1.5i)))
})

test("The data of a job are saved and read", {
  file <- tempfile(fileext = ".npz")
  job <- backend$run(make_bell_pair(), shots = 2, meas_level = 0)

  job$save_data(file)
  saved <- read_job_data(file)
  unlink(file)

  for (data in list(saved, job$data())) {
    stopifnot(data$job_id == job$job_id, data$shots == 2, data$meas_level == 0, data$meas_return == "avg")
    stopifnot(length(data$measurements) == 2)
    second <- data$measurements[[2]]
    stopifnot(second$circuit == 1, second$qubit == 7, second$clbit == 1)
    stopifnot(second$frequency == 50e6, second$start == 2e-6)
    stopifnot(identical(second$points(), 0:3 + 1.5i))
  }
})

test("The points behind the bits are in the data", {
  data <- backend$run(make_bell_pair(), shots = 2)$data()

  first <- data$measurements[[1]]
  stopifnot(data$meas_level == 2, identical(first$points(), c(-1 + 0.5i, 1 + 0.5i)))
  stopifnot(is.null(first$frequency), is.null(first$start))
})

test("A level or a file that there is not is refused", {
  for (level in list(3, 0.5, "1", c(0, 1), NULL)) {
    get_error(backend$run(make_bell_pair(), meas_level = level), "`meas_level` must be 0, 1 or 2")
  }
  get_error(backend$run(make_bell_pair(), meas_level = 1, meas_return = "mean"), "`meas_return` must be")
  get_error(backend$run(make_bell_pair(), meas_level = 0, meas_return = "single"), "mean")
  get_error(read_job_data("nowhere.npz"), "nowhere.npz")
})

test("A result and data that are closed are refused", {
  job <- backend$run(make_bell_pair(), shots = 2)
  result <- job$result()
  data <- job$data()
  first <- data$measurements[[1]]

  close(result)
  close(data)

  get_error(result$get_counts())
  get_error(first$points(), "is closed")
  get_error(close(first), "closed with the data")
})

test("A job is found by its id", {
  sent <- backend$run(make_bell_pair(), shots = 10)

  found <- server$job(sent$job_id)

  stopifnot(identical(found$result()$get_counts(), c("00" = 5, "11" = 5)))
  stopifnot(identical(capture.output(print(found)), paste0("<qrace job ", sent$job_id, ">")))
})

test("A cancelled job has no result", {
  job <- backend$run(make_bell_pair())

  job$cancel()

  stopifnot(job$status() == "cancelled")
  stopifnot(is_qrace_error(get_error(job$result(), "was cancelled"), "backend_error"))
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
  refused <- function(call, kind, text) stopifnot(is_qrace_error(get_error(call, text), kind))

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
