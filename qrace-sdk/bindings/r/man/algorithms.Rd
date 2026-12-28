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

\name{algorithms}
\alias{algorithms}
\alias{qft}
\alias{phase_estimation}
\alias{grover_oracle}
\alias{grover_operator}
\alias{optimal_num_iterations}
\alias{real_amplitudes}
\alias{efficient_su2}
\alias{qaoa_ansatz}
\alias{adder}
\alias{multiplier}
\alias{prepare_state}
\title{Ready-made circuits}
\description{
Circuits that programs are often made of, with the names of Qiskit.
}
\usage{
qft(num_qubits)
phase_estimation(num_evaluation_qubits, unitary)
grover_oracle(marked_states)
grover_operator(oracle, state_preparation = NULL)
optimal_num_iterations(num_solutions, num_qubits)
real_amplitudes(num_qubits, entanglement = "reverse_linear", reps = 3)
efficient_su2(num_qubits, entanglement = "reverse_linear", reps = 3)
qaoa_ansatz(cost_operator, reps = 1)
adder(num_state_qubits)
multiplier(num_state_qubits)
prepare_state(amplitudes)
}
\arguments{
  \item{num_qubits, num_state_qubits}{How many qubits it is for, or each of its numbers has.}
  \item{num_evaluation_qubits}{How many qubits the phase is written to.}
  \item{unitary}{The circuit whose phase is estimated.}
  \item{marked_states}{The values that are searched for, as names of counts are.}
  \item{oracle}{A circuit that marks values, as \code{grover_oracle} makes.}
  \item{state_preparation}{A circuit that makes the start of the search, or \code{NULL} for every value alike.}
  \item{num_solutions}{How many values are marked.}
  \item{entanglement}{\code{"reverse_linear"}, \code{"linear"}, \code{"circular"} or \code{"full"}.}
  \item{reps}{How many layers it has.}
  \item{cost_operator}{An observable, as \code{\link{sparse_pauli_op}} makes.}
  \item{amplitudes}{The numbers of the state, complex or not.}
}
\value{
A circuit. \code{optimal_num_iterations} gives a number.
}
\examples{
qft(3)
real_amplitudes(3, "linear", 1)$parameters
}
