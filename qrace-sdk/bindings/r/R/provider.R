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

# A job can take hours, and R heeds an interrupt only between two calls of the library.
WAIT_SECONDS <- 1

# What the library calls each measurement level of Qiskit's, from 0, and each kind of return.
MEAS_LEVELS <- c("raw", "kerneled", "classified")
MEAS_RETURNS <- c(single = "single", avg = "average")

provider <- function(url, token) {
  new_object("provider", qrace_provider_new(url, token), list(), provider_methods)
}

provider_with_key <- function(url, client, key_file) {
  handle <- qrace_provider_new_with_key(url, client, path.expand(key_file))
  new_object("provider", handle, list(), provider_methods)
}

is_final_status <- function(status) {
  status %in% c("done", "cancelled", "failed")
}

read_job_data <- function(file) {
  new_job_data(qrace_job_data_read(path.expand(file)))
}

print.qrace_backend <- function(x, ...) {
  cat("<qrace backend ", x$name, ">\n", sep = "")
  invisible(x)
}

print.qrace_job <- function(x, ...) {
  cat("<qrace job ", x$job_id, ">\n", sep = "")
  invisible(x)
}

# Makes a backend of what the library has for one, with what the server said of it.
new_backend <- function(handle) {
  info <- qrace_backend_get_info(handle)
  backend <- new_object("backend", handle, backend_fields, backend_methods)
  backend[["info"]] <- info
  backend
}

new_job <- function(handle) {
  job <- new_object("job", handle, job_fields, job_methods)
  job[["id"]] <- qrace_job_get_id(handle)
  job
}

new_job_data <- function(handle) {
  data <- new_object("job_data", handle, job_data_fields, list())
  data[["info"]] <- qrace_job_data_get_info(handle)
  data
}

# Makes the measurement at an index, from 0, of a job's data. It holds the data, which have its points.
new_measurement <- function(data, index) {
  measurement <- new_object("measurement", data[["handle"]], measurement_fields, measurement_methods)
  measurement[["index"]] <- index
  measurement[["info"]] <- qrace_job_data_get_measurement(data[["handle"]], index)
  measurement[["is_signal"]] <- data$meas_level == 0
  measurement
}

# Sets how a job is measured, by Qiskit's numbers and names.
set_measurement <- function(options, meas_level, meas_return) {
  if (!(is_plain(meas_level) && length(meas_level) == 1 && meas_level %in% c(0, 1, 2))) {
    stop("`meas_level` must be 0, 1 or 2", call. = FALSE)
  }
  qrace_run_options_set_meas_level(options, MEAS_LEVELS[[meas_level + 1]])
  if (is.null(meas_return)) {
    return(invisible())
  }
  if (!(is.character(meas_return) && length(meas_return) == 1 && meas_return %in% names(MEAS_RETURNS))) {
    stop("`meas_return` must be \"single\" or \"avg\"", call. = FALSE)
  }
  qrace_run_options_set_meas_return(options, MEAS_RETURNS[[meas_return]])
}

# The bookings that the library has, which are freed.
read_bookings <- function(list) {
  bookings <- read_each(qrace_bookings_get_count(list), function(index) {
    booking <- qrace_bookings_get_booking(list, index)
    booking$starts_at <- read_time(booking$starts_at)
    booking$ends_at <- read_time(booking$ends_at)
    booking
  })
  qrace_bookings_free(list)
  bookings
}

read_time <- function(seconds) {
  as.POSIXct(seconds, origin = "1970-01-01", tz = "UTC")
}

# The seconds from 1970 to a time.
get_seconds <- function(time, name) {
  if (!(inherits(time, "POSIXct") && length(time) == 1 && !is.na(time))) {
    stop("`", name, "` must be one time, as `as.POSIXct` gives it", call. = FALSE)
  }
  as.numeric(time)
}

# The number that Qiskit has for a measurement level of the library.
get_level_number <- function(name) {
  match(name, MEAS_LEVELS) - 1
}

# The index in the library, from 0, of a circuit of a result, which R counts from 1.
get_circuit_index <- function(handle, circuit) {
  count <- qrace_job_result_get_circuit_count(handle)
  if (!(is_plain(circuit) && length(circuit) == 1 && circuit %in% seq_len(count))) {
    stop("`circuit` must be a number from 1 to ", count, call. = FALSE)
  }
  circuit - 1
}

# Waits for a job in short turns, between which the user can interrupt.
wait_for_job <- function(handle, timeout) {
  deadline <- read_clock() + if (is.null(timeout)) Inf else timeout
  repeat {
    status <- qrace_job_wait(handle, max(0, min(WAIT_SECONDS, deadline - read_clock())))
    if (is_final_status(status) || read_clock() >= deadline) {
      return(status)
    }
    .Call(C_check_interrupt)
  }
}

# The seconds that have passed since R started.
read_clock <- function() {
  proc.time()[["elapsed"]]
}

provider_methods <- list(
  backends = function(self) {
    list <- qrace_provider_get_backends(self[["handle"]])
    backends <- read_each(qrace_backends_get_count(list), function(index) {
      new_backend(qrace_backends_get_backend(list, index))
    })
    qrace_backends_free(list)
    backends
  },
  get_backend = function(self, name) {
    new_backend(qrace_provider_get_backend(self[["handle"]], name))
  },
  job = function(self, job_id) {
    new_job(qrace_provider_get_job(self[["handle"]], job_id))
  },
  projects = function(self) {
    list <- qrace_provider_get_projects(self[["handle"]])
    projects <- read_each(qrace_projects_get_count(list), function(index) qrace_projects_get_project(list, index))
    qrace_projects_free(list)
    projects
  },
  requests = function(self) {
    list <- qrace_provider_get_requests(self[["handle"]])
    requests <- read_each(qrace_requests_get_count(list), function(index) {
      request <- qrace_requests_get_request(list, index)
      request$created_at <- read_time(request$created_at)
      request
    })
    qrace_requests_free(list)
    requests
  },
  create_time_request = function(self, project_id, qpu_seconds, reason) {
    qrace_provider_create_time_request(self[["handle"]], project_id, qpu_seconds, reason)
  },
  for_user = function(self, user) {
    new_object("provider", qrace_provider_get_for_user(self[["handle"]], user), list(), provider_methods)
  }
)

backend_fields <- list(
  name = function(self) self[["info"]]$name,
  version = function(self) self[["info"]]$version,
  description = function(self) self[["info"]]$description,
  num_qubits = function(self) self[["info"]]$num_qubits,
  is_online = function(self) self[["info"]]$is_online,
  is_simulator = function(self) self[["info"]]$is_simulator
)

backend_methods <- list(
  target = function(self) new_target(qrace_backend_get_target(self[["handle"]])),
  run = function(self, circuits, shots = 1024, meas_level = 2, meas_return = NULL, project_id = NULL) {
    if (inherits(circuits, "qrace_quantum_circuit")) {
      circuits <- list(circuits)
    }
    options <- qrace_run_options_new()
    qrace_run_options_set_shots(options, shots)
    set_measurement(options, meas_level, meas_return)
    if (!is.null(project_id)) {
      qrace_run_options_set_project_id(options, project_id)
    }
    list <- qrace_circuits_new()
    for (circuit in circuits) {
      qrace_circuits_add(list, get_handle(circuit, "quantum_circuit", "circuits"))
    }
    job <- new_job(qrace_backend_run(self[["handle"]], list, options))
    qrace_circuits_free(list)
    job
  },
  booking_rules = function(self) qrace_backend_get_booking_rules(self[["handle"]]),
  bookings = function(self) read_bookings(qrace_backend_get_bookings(self[["handle"]])),
  my_bookings = function(self) read_bookings(qrace_backend_get_my_bookings(self[["handle"]])),
  create_booking = function(self, starts_at, ends_at) {
    starts_at <- get_seconds(starts_at, "starts_at")
    qrace_backend_create_booking(self[["handle"]], starts_at, get_seconds(ends_at, "ends_at"))
  },
  change_booking = function(self, booking_id, starts_at, ends_at) {
    starts_at <- get_seconds(starts_at, "starts_at")
    ends_at <- get_seconds(ends_at, "ends_at")
    invisible(qrace_backend_change_booking(self[["handle"]], booking_id, starts_at, ends_at))
  },
  cancel_booking = function(self, booking_id) {
    invisible(qrace_backend_cancel_booking(self[["handle"]], booking_id))
  }
)

job_fields <- list(
  job_id = function(self) self[["id"]]
)

job_methods <- list(
  status = function(self) qrace_job_get_status(self[["handle"]]),
  wait = function(self, timeout = NULL) {
    is_time <- is_plain(timeout) && length(timeout) == 1 && !is.na(timeout) && timeout >= 0
    if (!is.null(timeout) && !is_time) {
      stop("`timeout` must be one number of seconds, 0 or more", call. = FALSE)
    }
    wait_for_job(self[["handle"]], timeout)
  },
  result = function(self) {
    # Let us not be weary in doing good, for we will reap in due season, if we don't give up.
    # (Galatians 6:9)
    wait_for_job(self[["handle"]], NULL)
    new_object("job_result", qrace_job_get_result(self[["handle"]]), job_result_fields, job_result_methods)
  },
  data = function(self) {
    wait_for_job(self[["handle"]], NULL)
    new_job_data(qrace_job_get_data(self[["handle"]]))
  },
  save_data = function(self, file) {
    file <- path.expand(file)
    wait_for_job(self[["handle"]], NULL)
    invisible(qrace_job_save_data(self[["handle"]], file))
  },
  cancel = function(self) invisible(qrace_job_cancel(self[["handle"]]))
)

job_result_fields <- list(
  shots = function(self) qrace_job_result_get_shots(self[["handle"]]),
  meas_level = function(self) get_level_number(qrace_job_result_get_meas_level(self[["handle"]]))
)

job_result_methods <- list(
  get_counts = function(self, circuit = 1) {
    handle <- self[["handle"]]
    read_counts(qrace_job_result_get_counts(handle, get_circuit_index(handle, circuit)))
  },
  get_memory = function(self, circuit = 1) {
    handle <- self[["handle"]]
    memory <- qrace_job_result_get_memory(handle, get_circuit_index(handle, circuit))
    strsplit(memory, "\n", fixed = TRUE)[[1]]
  },
  get_points = function(self, circuit = 1) {
    handle <- self[["handle"]]
    index <- get_circuit_index(handle, circuit)
    read_each(qrace_job_result_get_measured_bit_count(handle, index), function(bit) {
      .Call(C_copy_points_of_result, handle, index, bit)
    })
  }
)

job_data_fields <- list(
  job_id = function(self) self[["info"]]$job_id,
  meas_level = function(self) get_level_number(self[["info"]]$meas_level),
  meas_return = function(self) names(MEAS_RETURNS)[[match(self[["info"]]$meas_return, MEAS_RETURNS)]],
  shots = function(self) self[["info"]]$shots,
  measurements = function(self) {
    read_each(self[["info"]]$measurement_count, function(index) new_measurement(self, index))
  }
)

measurement_fields <- list(
  circuit = function(self) self[["info"]]$circuit + 1,
  qubit = function(self) self[["info"]]$qubit,
  clbit = function(self) self[["info"]]$clbit,
  frequency = function(self) if (self[["is_signal"]]) self[["info"]]$frequency,
  start = function(self) if (self[["is_signal"]]) self[["info"]]$start
)

measurement_methods <- list(
  points = function(self) .Call(C_copy_points_of_data, self[["handle"]], self[["index"]])
)
