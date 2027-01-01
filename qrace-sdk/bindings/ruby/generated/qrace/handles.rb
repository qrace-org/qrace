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
#
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

require_relative 'native'
require_relative 'runtime'

module QraceLayer
  # A quantum computer that a server knows.
  class Backend < NativeHandle
    FREE = Native::BACKEND_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The quantum computers a server knew when it was asked.
  class Backends < NativeHandle
    FREE = Native::BACKENDS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The bookings a quantum computer had when it was asked.
  class Bookings < NativeHandle
    FREE = Native::BOOKINGS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # Circuits to be sent as one job.
  class Circuits < NativeHandle
    FREE = Native::CIRCUITS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A count for each key, in the order of the keys as text: how many shots measured each value
  # of the bits, or how many of each operation a circuit has.
  class Counts < NativeHandle
    FREE = Native::COUNTS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How a circuit is drawn.
  #
  # Each option is set by a function of its own, so that an option added later is one more
  # function, and a caller of the ones there are is not changed.
  class DrawOptions < NativeHandle
    FREE = Native::DRAW_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A circuit fitted to a device, and where its qubits are.
  class FittedCircuit < NativeHandle
    FREE = Native::FITTED_CIRCUIT_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How fast the value of an observable grows with each parameter of a circuit: a number a
  # parameter.
  class Gradient < NativeHandle
    FREE = Native::GRADIENT_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How counts are drawn as SVG. Each option is set by a function of its own.
  class HistogramOptions < NativeHandle
    FREE = Native::HISTOGRAM_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What several runs counted, each with its name, to be drawn in one chart.
  class HistogramRuns < NativeHandle
    FREE = Native::HISTOGRAM_RUNS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # The instructions of a circuit, or of one side of an `if`, in the order they are done.
  class Instructions < NativeHandle
    FREE = Native::INSTRUCTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # Circuits that were sent to a quantum computer.
  class Job < NativeHandle
    FREE = Native::JOB_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # All that a job measured, whatever its level: a point in the IQ plane of each shot, or the
  # signal itself.
  class JobData < NativeHandle
    FREE = Native::JOB_DATA_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # What the circuits of a job measured.
  class JobResult < NativeHandle
    FREE = Native::JOB_RESULT_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How a circuit is drawn as LaTeX. Each option is set by a function of its own.
  class LatexOptions < NativeHandle
    FREE = Native::LATEX_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What each bit of a circuit was measured as in every shot, by the name of the bit.
  class MeasuredBits < NativeHandle
    FREE = Native::MEASURED_BITS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What some qubits of a state were measured as, and the state after that.
  class MeasuredState < NativeHandle
    FREE = Native::MEASURED_STATE_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
  # own.
  #
  # A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
  class NoiseModel < NativeHandle
    FREE = Native::NOISE_MODEL_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # The projects a user had when the cloud was asked.
  class Projects < NativeHandle
    FREE = Native::PROJECTS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A server that knows some quantum computers, and the token or the key it is asked with.
  class Provider < NativeHandle
    FREE = Native::PROVIDER_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A quantum circuit: an OpenQASM 3 program, and what is added to it.
  #
  # A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
  # of its place among the bits.
  class QuantumCircuit < NativeHandle
    FREE = Native::QUANTUM_CIRCUIT_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What a user had asked a cloud for when it was asked.
  class Requests < NativeHandle
    FREE = Native::REQUESTS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How the circuits of a job are run.
  class RunOptions < NativeHandle
    FREE = Native::RUN_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What is asked of a simulation.
  #
  # Each option is set by a function of its own, so that an option added later is one more
  # function, and a caller of the ones there are is not changed.
  class SimulationOptions < NativeHandle
    FREE = Native::SIMULATION_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What a simulation gives: its counts, and the shots and the seed it ran with.
  class SimulationResult < NativeHandle
    FREE = Native::SIMULATION_RESULT_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
  #
  # A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
  # count's key are and as Qiskit writes one.
  class SparsePauliOp < NativeHandle
    FREE = Native::SPARSE_PAULI_OP_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The state of the qubits of a circuit: an amplitude for each value they can have.
  class Statevector < NativeHandle
    FREE = Native::STATEVECTOR_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How a circuit is drawn as SVG. Each option is set by a function of its own.
  class SvgOptions < NativeHandle
    FREE = Native::SVG_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A device, as the transpiler sees it.
  class Target < NativeHandle
    FREE = Native::TARGET_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How a circuit is fitted to a device. Each option is set by a function of its own.
  class TranspileOptions < NativeHandle
    FREE = Native::TRANSPILE_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end
end
