% This code is part of alqontrol.
%
% (C) Copyright Chalmers Next Labs 2026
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
\title{Running on a backend}
\description{
A provider is a server that runs circuits on quantum computers, its backends. A circuit is sent to a backend as a job,
which is waited for and gives what it measured.
}
\usage{
provider(url, token = NULL)
provider_with_key(url, client, key_file)
is_final_status(status)
}
\arguments{
  \item{url}{Where the server is, such as \code{"http://localhost:8002"}.}
  \item{token}{The app token of an account on the server, or \code{NULL} for a server that asks for none.}
  \item{client}{The name that the admin of a backend registered this program's public key under.}
  \item{key_file}{The PEM file of the private key, which signs each request and is never sent.}
  \item{status}{How far a job is: \code{"queued"}, \code{"running"}, \code{"done"}, \code{"cancelled"} or
    \code{"failed"}.}
}
\value{
\code{provider} gives a provider. \code{provider_with_key} gives one of the backend at \code{url} itself, with no
frontend in between. The methods of both are
\describe{
  \item{\code{backends()}}{A list of the backends the server knows.}
  \item{\code{get_backend(name)}}{The backend of a name.}
  \item{\code{job(job_id)}}{A job that was sent before.}
  \item{\code{for_user(user)}}{The same backend for one of the client's own users, whose jobs no other user sees. The
    provider must have a key.}
}
A backend has its \code{name}, \code{version}, \code{description}, \code{num_qubits}, \code{is_online} and
\code{is_simulator}, as the server said when it was asked for it, and the methods
\describe{
  \item{\code{target()}}{Its gates and couplings, asked of the server: see \code{\link{transpile}}.}
  \item{\code{run(circuits, shots = 1024)}}{Sends one circuit or a list of them as one job, without waiting for it.}
}
A job has its \code{job_id} and the methods
\describe{
  \item{\code{status()}}{How far it is, asked of the server.}
  \item{\code{wait(timeout = NULL)}}{Waits until it has ended, or for \code{timeout} seconds, and gives how far it is
    then. The user can interrupt it, and the job goes on.}
  \item{\code{result()}}{Waits until it has ended, and gives its result. A job that failed or was cancelled is an error
    with the reason.}
  \item{\code{cancel()}}{Asks the backend to cancel it.}
}
A result has its \code{shots}, and \code{get_counts(circuit = 1)}: how many shots of a circuit measured each value of
its bits, as a simulation counts them.

\code{is_final_status} gives whether a job of the status has ended, and stays as it is.
}
\examples{
is_final_status("queued")
\dontrun{
backend <- provider("http://localhost:8002", "my-app-token")$get_backend("sim_2q")
circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
job <- backend$run(transpile(circuit, backend$target())$circuit, shots = 1000)
job$result()$get_counts()
}
}
