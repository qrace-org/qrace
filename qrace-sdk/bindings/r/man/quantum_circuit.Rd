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

\name{quantum_circuit}
\alias{quantum_circuit}
\alias{quantum_circuit_from_qasm}
\alias{quantum_circuit_from_qasm_file}
\alias{print.alqontrol_quantum_circuit}
\title{A quantum circuit}
\description{
Makes a circuit, or reads one from an OpenQASM 3 program. Its methods, after \code{$}, have the names and the order of
arguments of Qiskit. Qubits and bits are numbered from 0, as in Qiskit, and not from 1.
}
\usage{
quantum_circuit(num_qubits = 0, num_clbits = 0)
quantum_circuit_from_qasm(text)
quantum_circuit_from_qasm_file(file)

\method{print}{alqontrol_quantum_circuit}(x, ...)
}
\arguments{
  \item{num_qubits, num_clbits}{How many qubits and bits the circuit has.}
  \item{text}{An OpenQASM 3 program.}
  \item{file}{The path of a file with one.}
  \item{x}{A circuit, which is printed as it is drawn.}
  \item{...}{Not used.}
}
\details{
What adds to a circuit changes it, and gives it back. A circuit is not copied when it is assigned or given to a
function, as a vector of R is: \code{copy()} makes one that is apart.
}
\value{
A circuit. What it has, and what its methods do:
\describe{
  \item{\code{num_qubits}, \code{num_clbits}, \code{parameters}}{How many it has, and the names of its parameters.}
  \item{\code{qregs}, \code{cregs}}{The size of each register, by its name.}
  \item{\code{h(qubit)}, \code{rz(phi, qubit)}, \code{cx(control, target)}, ...}{Add a gate: \code{names(circuit)} has
    all of them. An angle is a number, or the text of an expression, \code{"2 * theta"}: a name in it that the program
    does not have is a new parameter of the circuit.}
  \item{\code{append(name, params, qubits)}}{Adds a gate by its name.}
  \item{\code{measure(qubits, clbits)}, \code{measure_all()}}{Measure each qubit into the bit at its place, or all of
    them into bits of their own.}
  \item{\code{reset(qubit)}, \code{barrier(...)}, \code{delay(duration, qubits, unit)}}{Add what is no gate. The unit is
    \code{"ns"}, \code{"us"}, \code{"ms"} or \code{"s"}.}
  \item{\code{add_quantum_register(size, name)}, \code{add_classical_register(size, name)}}{Add qubits or bits.}
  \item{\code{assign_parameters(values)}}{A new circuit, with a number for each parameter named.}
  \item{\code{compose(other, qubits, clbits)}, \code{inverse()}, \code{control(num_ctrl_qubits)},
    \code{power(exponent)}, \code{copy()}}{A new circuit, made of this one.}
  \item{\code{depth()}, \code{size()}, \code{count_ops()}}{How long it is, and how many operations it has.}
  \item{\code{instructions()}}{What it does, with its loops run and its definitions opened: a list for each thing, with
    its \code{name}, \code{params}, \code{qubits} and \code{clbits}. An \code{"if_else"} also has a \code{condition}, the
    \code{clbits} it reads and the \code{values} of them that it holds for, an \code{if_block} and an
    \code{else_block}.}
  \item{\code{to_qasm()}}{Its OpenQASM 3 program.}
  \item{\code{draw(output, fold, scale, theme)}}{A drawing: \code{"text"}, \code{"svg"} or \code{"latex"}.}
}
}
\examples{
circuit <- quantum_circuit(2, 2)$h(0)$cx(0, 1)$measure(c(0, 1), c(0, 1))
circuit
cat(circuit$to_qasm())
}
