% This code is part of qrace.
%
% (C) Copyright Chalmers Next Labs AB 2026
%
% This code is licensed under the Apache License, Version 2.0. You may
% obtain a copy of this license in the LICENSE file in the root directory
% of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
%
% Any modifications or derivative works of this code must retain this
% copyright notice, and modified files need to carry a notice indicating
% that they have been altered from the originals.

\name{provider}
\alias{provider}
\alias{provider_with_key}
\alias{is_final_status}
\alias{read_job_data}
\title{Running on a backend}
\description{
A provider is a server that runs circuits on quantum computers, its backends. A circuit is sent to a backend as a job,
which is waited for and gives what it measured.
}
\usage{
provider(url, token)
provider_with_key(url, client, key_file)
is_final_status(status)
read_job_data(file)
}
\arguments{
  \item{url}{Where the cloud is, such as \code{"https://cloud.example.com/api/v1"}, or the runner.}
  \item{token}{One that the cloud's page Tokens gave.}
  \item{client}{The name that the admin of a runner registered this program's public key under.}
  \item{key_file}{The PEM file of the private key, which signs each request and is never sent.}
  \item{status}{How far a job is: \code{"queued"}, \code{"running"}, \code{"done"}, \code{"cancelled"} or
    \code{"failed"}.}
  \item{file}{The file that \code{save_data} of a job saved.}
}
\value{
\code{provider} gives a provider of a cloud. \code{provider_with_key} gives one of the runner at \code{url} itself, with
no cloud in between. The methods of both are
\describe{
  \item{\code{backends()}}{A list of the backends the server knows.}
  \item{\code{get_backend(name)}}{The backend of a name.}
  \item{\code{job(job_id)}}{A job that was sent before.}
  \item{\code{projects()}}{A list of the projects of the token's user, by name. Each has its \code{id}, \code{name},
    \code{description}, \code{is_personal}, \code{is_active}, \code{is_pulse_allowed} and \code{qpu_seconds}, the time
    left on the backends.}
  \item{\code{requests()}}{A list of what the token's user asked for, the newest first. Each has its \code{id},
    \code{kind}, \code{project_name}, \code{qpu_seconds}, \code{reason}, \code{status}, \code{answer},
    \code{granted_qpu_seconds} and \code{created_at}. The status is \code{"pending"}, \code{"granted"},
    \code{"declined"} or \code{"withdrawn"}.}
  \item{\code{create_time_request(project_id, qpu_seconds, reason)}}{Asks the administrators for more time for a
    project, and gives the id of the request.}
  \item{\code{for_user(user)}}{The same runner for one of the client's own users, whose jobs no other user sees. The
    provider must have a key.}
}
A backend has its \code{name}, \code{version}, \code{description}, \code{num_qubits}, \code{is_online} and
\code{is_simulator}, as the server said when it was asked for it, and the methods
\describe{
  \item{\code{target()}}{Its gates and couplings, asked of the server: see \code{\link{transpile}}.}
  \item{\code{run(circuits, shots = 1024, meas_level = 2, meas_return = NULL, project_id = NULL)}}{Sends one circuit
    or a list of them as one job, without waiting for it. \code{meas_level} is 2 for the bits of each shot, 1 for their points in the IQ
    plane, and 0 for the signal itself. \code{meas_return} is \code{"single"} for each shot or \code{"avg"} for their
    mean. Points come of each shot if it is left out. The signal comes as the mean only, and bits of each shot only.
    \code{project_id} is the project whose time the job takes. A token that is for a project says it already.}
  \item{\code{booking_rules()}}{What the backend allows in a booking: its \code{min_length} and \code{max_length} in
    seconds, \code{max_per_day}, \code{max_idle_time} in seconds, after which jobs of others are run meanwhile, and
    \code{max_days_ahead}.}
  \item{\code{bookings()}, \code{my_bookings()}}{A list of the bookings that have not ended, or of the token's user's
    own, by when they start. Each has its \code{id}, \code{user_id}, \code{starts_at} and \code{ends_at}. The user is
    told only to themselves and to administrators.}
  \item{\code{create_booking(starts_at, ends_at)}}{Books the backend, and gives the id of the booking. Meanwhile it runs
    only the jobs of the token's user. The times are as \code{\link{as.POSIXct}} gives them.}
  \item{\code{change_booking(booking_id, starts_at, ends_at)}}{Moves a booking that has not started.}
  \item{\code{cancel_booking(booking_id)}}{Cancels a booking that has not started.}
}
Projects, requests and changes of bookings need a token that is for no project.

A job has its \code{job_id} and the methods
\describe{
  \item{\code{status()}}{How far it is, asked of the server.}
  \item{\code{wait(timeout = NULL)}}{Waits until it has ended, or for \code{timeout} seconds, and gives how far it is
    then. The user can interrupt it, and the job goes on.}
  \item{\code{result()}}{Waits until it has ended, and gives its result. A job that failed or was cancelled is an error
    with the reason.}
  \item{\code{data()}}{Waits until it has ended, and gets all that it measured: also at level 2, the points behind the
    bits.}
  \item{\code{save_data(file)}}{Waits until it has ended, and saves the same to a \code{.npz} file, over any file
    there.}
  \item{\code{cancel()}}{Asks the backend to cancel it.}
}
A result has its \code{shots} and its \code{meas_level}, and the methods
\describe{
  \item{\code{get_counts(circuit = 1)}}{How many shots of a circuit measured each value of its bits, as a simulation
    counts them, at level 2.}
  \item{\code{get_memory(circuit = 1)}}{The value of its bits in each shot, in the order they were run, at level 2.}
  \item{\code{get_points(circuit = 1)}}{A list with a complex vector for each measured bit, the lowest first, at levels
    1 and 0: a point for each shot, or only their mean, or the signal at each nanosecond.}
}
The data of a job, which \code{read_job_data} reads from a file, have its \code{job_id}, \code{shots},
\code{meas_level} and \code{meas_return}, and a list of its \code{measurements}: those of the first circuit in the order
they were made, then those of the second. Each has
\describe{
  \item{\code{circuit}}{The place of the circuit in the job, from 1.}
  \item{\code{qubit}}{The number that the backend's owners know the qubit by, as 12 of \code{q12}.}
  \item{\code{clbit}}{The bit of the circuit that it was measured into, from 0.}
  \item{\code{frequency}, \code{start}}{At level 0, the frequency that the signal is still at, in Hz, and the seconds
    from where the phase of that frequency is zero to the first point. \code{NULL} at the others.}
  \item{\code{points()}}{A complex vector of a point for each shot, or only their mean, or the signal at each
    nanosecond. The data must not have been closed.}
}

\code{is_final_status} gives whether a job of the status has ended, and stays as it is.
}
\examples{
is_final_status("queued")
\dontrun{
backend <- provider("https://cloud.example.com/api/v1", "my-token")$get_backend("sim_2q")
circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
job <- backend$run(transpile(circuit, backend$target())$circuit, shots = 1000)
job$result()$get_counts()
}
}
