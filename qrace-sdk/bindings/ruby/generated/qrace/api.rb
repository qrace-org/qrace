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

require_relative 'enums'
require_relative 'handles'
require_relative 'native'
require_relative 'runtime'
require_relative 'structs'

module QraceLayer
  # The version of the library this was generated from.
  VERSION = '2027.1.9'

  # Raises the error of a call, if it failed.
  def self.check(status)
    return if status.zero?

    raise Qrace::Error.new(
      get_choice(STATUS, status),
      read_text(Native::LAST_ERROR_MESSAGE.call.to_i),
      Native::LAST_ERROR_LINE.call,
      Native::LAST_ERROR_COLUMN.call,
      nil
    )
  end

  # Reads a text the library gave away, and frees it.
  def self.take_text(address)
    read_text(address)
  ensure
    Native::FREE_STRING.call(address)
  end

  # Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
  # inverse subtracts.
  #
  # The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
  # `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
  # qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
  # `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.adder(num_state_qubits)
    call([]) do |arena|
      num_state_qubits_native = check_range(num_state_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_state_qubits')
      circuit_native = arena.allocate(8)
      check(Native::ADDER.call(num_state_qubits_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Cancels a booking of the backend that has not started.
  def self.backend_cancel_booking(backend, booking_id)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      booking_id_native = arena.copy_text(booking_id)
      check(Native::BACKEND_CANCEL_BOOKING.call(backend_native, booking_id_native))
      nil
    end
  end

  # Moves a booking of the backend that has not started to other times, in seconds since 1970, in
  # UTC. One that cannot be moved there stays as it is.
  def self.backend_change_booking(backend, booking_id, starts_at, ends_at)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      booking_id_native = arena.copy_text(booking_id)
      starts_at_native = check_number(starts_at, 'starts_at')
      ends_at_native = check_number(ends_at, 'ends_at')
      check(Native::BACKEND_CHANGE_BOOKING.call(backend_native, booking_id_native, starts_at_native, ends_at_native))
      nil
    end
  end

  # Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
  # only the jobs of the token's user. The token must be for no project.
  #
  # On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
  # failure it is null.
  def self.backend_create_booking(backend, starts_at, ends_at)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      starts_at_native = check_number(starts_at, 'starts_at')
      ends_at_native = check_number(ends_at, 'ends_at')
      booking_id_native = arena.allocate(8)
      check(Native::BACKEND_CREATE_BOOKING.call(backend_native, starts_at_native, ends_at_native, booking_id_native))
      take_text(read_numbers(booking_id_native, 1, 8, 'J').first)
    end
  end

  # Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
  def self.backend_get_booking_rules(backend)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      rules_native = arena.allocate(40)
      check(Native::BACKEND_GET_BOOKING_RULES.call(backend_native, rules_native))
      read_booking_rules(read_bytes(rules_native, 40))
    end
  end

  # Asks the cloud for the bookings of the backend that have not ended, by when they start.
  #
  # On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
  def self.backend_get_bookings(backend)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      bookings_native = arena.allocate(8)
      check(Native::BACKEND_GET_BOOKINGS.call(backend_native, bookings_native))
      Bookings.new(read_numbers(bookings_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*info` what the server said of the backend when it was asked for it.
  def self.backend_get_info(backend)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      info_native = arena.allocate(40)
      check(Native::BACKEND_GET_INFO.call(backend_native, info_native))
      read_backend_info(read_bytes(info_native, 40))
    end
  end

  # Asks the cloud for those bookings of the backend that are the token's user's own and have not
  # ended, by when they start.
  #
  # On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
  def self.backend_get_my_bookings(backend)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      bookings_native = arena.allocate(8)
      check(Native::BACKEND_GET_MY_BOOKINGS.call(backend_native, bookings_native))
      Bookings.new(read_numbers(bookings_native, 1, 8, 'J').first)
    end
  end

  # Asks the server for the gates of the backend and the qubits it couples, as its latest
  # calibration has them: what to transpile a circuit to before it is run.
  #
  # On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
  def self.backend_get_target(backend)
    call([check_handle(backend, Backend)]) do |arena|
      backend_native = (backend&.address || 0)
      target_native = arena.allocate(8)
      check(Native::BACKEND_GET_TARGET.call(backend_native, target_native))
      Target.new(read_numbers(target_native, 1, 8, 'J').first)
    end
  end

  # Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
  # default ones.
  #
  # Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
  # not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
  #
  # On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
  def self.backend_run(backend, circuits, options)
    call([check_handle(backend, Backend), check_handle(circuits, Circuits), check_handle(options, RunOptions)]) do |arena|
      backend_native = (backend&.address || 0)
      circuits_native = (circuits&.address || 0)
      options_native = (options&.address || 0)
      job_native = arena.allocate(8)
      check(Native::BACKEND_RUN.call(backend_native, circuits_native, options_native, job_native))
      Job.new(read_numbers(job_native, 1, 8, 'J').first)
    end
  end

  # Gives the backend at `index`, from 0, as a handle of its own.
  #
  # On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
  def self.backends_get_backend(backends, index)
    call([check_handle(backends, Backends)]) do |arena|
      backends_native = (backends&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      backend_native = arena.allocate(8)
      check(Native::BACKENDS_GET_BACKEND.call(backends_native, index_native, backend_native))
      Backend.new(read_numbers(backend_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*count` how many backends there are.
  def self.backends_get_count(backends)
    call([check_handle(backends, Backends)]) do |arena|
      backends_native = (backends&.address || 0)
      count_native = arena.allocate(8)
      check(Native::BACKENDS_GET_COUNT.call(backends_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*booking` the booking at `index`, from 0.
  def self.bookings_get_booking(bookings, index)
    call([check_handle(bookings, Bookings)]) do |arena|
      bookings_native = (bookings&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      booking_native = arena.allocate(32)
      check(Native::BOOKINGS_GET_BOOKING.call(bookings_native, index_native, booking_native))
      read_booking(read_bytes(booking_native, 32))
    end
  end

  # Writes to `*count` how many bookings there are.
  def self.bookings_get_count(bookings)
    call([check_handle(bookings, Bookings)]) do |arena|
      bookings_native = (bookings&.address || 0)
      count_native = arena.allocate(8)
      check(Native::BOOKINGS_GET_COUNT.call(bookings_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Adds a copy of a circuit to the end of the list.
  def self.circuits_add(circuits, circuit)
    call([check_handle(circuits, Circuits), check_handle(circuit, QuantumCircuit)]) do
      circuits_native = (circuits&.address || 0)
      circuit_native = (circuit&.address || 0)
      check(Native::CIRCUITS_ADD.call(circuits_native, circuit_native))
      nil
    end
  end

  # Makes a list of circuits, empty, to be sent as one job.
  #
  # On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
  def self.circuits_new
    call([]) do |arena|
      circuits_native = arena.allocate(8)
      check(Native::CIRCUITS_NEW.call(circuits_native))
      Circuits.new(read_numbers(circuits_native, 1, 8, 'J').first)
    end
  end

  # Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
  # becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
  # lacks and the program uses.
  #
  # On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
  # program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
  # gate `QRACE_UNSUPPORTED`.
  def self.convert_qasm2(qasm)
    call([]) do |arena|
      qasm_native = arena.copy_text(qasm)
      converted_native = arena.allocate(8)
      check(Native::CONVERT_QASM2.call(qasm_native, converted_native))
      take_text(read_numbers(converted_native, 1, 8, 'J').first)
    end
  end

  # Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
  # `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
  #
  # On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
  # and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
  def self.counts_from_list(keys, values)
    call([]) do |arena|
      keys_native = arena.copy_numbers(keys, 'J') { |value| arena.copy_text(value) }
      key_count_native = get_length('key_count', keys)
      values_native = arena.copy_numbers(values, 'Q') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'values') }
      value_count_native = get_length('value_count', values)
      counts_native = arena.allocate(8)
      check(Native::COUNTS_FROM_LIST.call(keys_native, key_count_native, values_native, value_count_native, counts_native))
      Counts.new(read_numbers(counts_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
  # as text: `00` before `01`.
  def self.counts_get(counts, index)
    call([check_handle(counts, Counts)]) do |arena|
      counts_native = (counts&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      entry_native = arena.allocate(16)
      check(Native::COUNTS_GET.call(counts_native, index_native, entry_native))
      read_count(read_bytes(entry_native, 16))
    end
  end

  # Writes to `*count` how many keys the counts have: how many values of the bits were
  # measured, or how many operations of different names a circuit has.
  def self.counts_get_count(counts)
    call([check_handle(counts, Counts)]) do |arena|
      counts_native = (counts&.address || 0)
      count_native = arena.allocate(8)
      check(Native::COUNTS_GET_COUNT.call(counts_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
  # a register of bits. Each line ends with a line break.
  #
  # `options` is null, or how to draw it. On success `*drawing` is text to free with
  # `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
  # with both its sides.
  def self.draw(circuit, options)
    call([check_handle(circuit, QuantumCircuit), check_handle(options, DrawOptions)]) do |arena|
      circuit_native = (circuit&.address || 0)
      options_native = (options&.address || 0)
      drawing_native = arena.allocate(8)
      check(Native::DRAW.call(circuit_native, options_native, drawing_native))
      take_text(read_numbers(drawing_native, 1, 8, 'J').first)
    end
  end

  # Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
  # run side by side, in the colour that the name of the run has above the chart.
  #
  # `options` is null, or how to draw it. On success `*svg` is text to free with
  # `qrace_free_string`; on failure it is null.
  def self.draw_histogram_of_runs_svg(runs, options)
    call([check_handle(runs, HistogramRuns), check_handle(options, HistogramOptions)]) do |arena|
      runs_native = (runs&.address || 0)
      options_native = (options&.address || 0)
      svg_native = arena.allocate(8)
      check(Native::DRAW_HISTOGRAM_OF_RUNS_SVG.call(runs_native, options_native, svg_native))
      take_text(read_numbers(svg_native, 1, 8, 'J').first)
    end
  end

  # Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
  # high as its count. It is one `<svg>` element that needs no other file.
  #
  # `options` is null, or how to draw it. On success `*svg` is text to free with
  # `qrace_free_string`; on failure it is null.
  def self.draw_histogram_svg(counts, options)
    call([check_handle(counts, Counts), check_handle(options, HistogramOptions)]) do |arena|
      counts_native = (counts&.address || 0)
      options_native = (options&.address || 0)
      svg_native = arena.allocate(8)
      check(Native::DRAW_HISTOGRAM_SVG.call(counts_native, options_native, svg_native))
      take_text(read_numbers(svg_native, 1, 8, 'J').first)
    end
  end

  # Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
  # has in it. It uses the package quantikz, of version 1 or later.
  #
  # `options` is null, or how to draw it. On success `*latex` is text to free with
  # `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
  # sides.
  def self.draw_latex(circuit, options)
    call([check_handle(circuit, QuantumCircuit), check_handle(options, LatexOptions)]) do |arena|
      circuit_native = (circuit&.address || 0)
      options_native = (options&.address || 0)
      latex_native = arena.allocate(8)
      check(Native::DRAW_LATEX.call(circuit_native, options_native, latex_native))
      take_text(read_numbers(latex_native, 1, 8, 'J').first)
    end
  end

  # Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
  #
  # On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
  # null.
  def self.draw_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::DRAW_OPTIONS_NEW.call(options_native))
      DrawOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
  # `«`. A `fold` of -1 is for lines as long as the circuit.
  def self.draw_options_set_fold(options, fold)
    call([check_handle(options, DrawOptions)]) do
      options_native = (options&.address || 0)
      fold_native = check_range(fold, -0x8000_0000, 0x7FFF_FFFF, 'fold')
      check(Native::DRAW_OPTIONS_SET_FOLD.call(options_native, fold_native))
      nil
    end
  end

  # Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
  # other file, with in each column what `qrace_draw` has in it.
  #
  # `options` is null, or how to draw it. On success `*svg` is text to free with
  # `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
  # with both its sides.
  def self.draw_svg(circuit, options)
    call([check_handle(circuit, QuantumCircuit), check_handle(options, SvgOptions)]) do |arena|
      circuit_native = (circuit&.address || 0)
      options_native = (options&.address || 0)
      svg_native = arena.allocate(8)
      check(Native::DRAW_SVG.call(circuit_native, options_native, svg_native))
      take_text(read_numbers(svg_native, 1, 8, 'J').first)
    end
  end

  # Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
  # of `ry`: `2 * (reps + 1)` parameters for each qubit.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.efficient_su2(num_qubits, entanglement, reps)
    call([]) do |arena|
      num_qubits_native = check_range(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_qubits')
      entanglement_native = get_number(ENTANGLEMENT, entanglement, 'entanglement')
      reps_native = check_range(reps, 0, 0xFFFF_FFFF_FFFF_FFFF, 'reps')
      circuit_native = arena.allocate(8)
      check(Native::EFFICIENT_SU2.call(num_qubits_native, entanglement_native, reps_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
  # noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
  # they are many.
  #
  # `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
  # what it leaves is then the state after that. The observable is on every qubit of the circuit.
  def self.estimate_expectation_value(circuit, observable, options)
    call([check_handle(circuit, QuantumCircuit), check_handle(observable, SparsePauliOp), check_handle(options, SimulationOptions)]) do |arena|
      circuit_native = (circuit&.address || 0)
      observable_native = (observable&.address || 0)
      options_native = (options&.address || 0)
      value_native = arena.allocate(8)
      check(Native::ESTIMATE_EXPECTATION_VALUE.call(circuit_native, observable_native, options_native, value_native))
      read_numbers(value_native, 1, 8, 'd').first
    end
  end

  # Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
  # is null. It may outlive the fitted circuit.
  def self.fitted_circuit_get_circuit(fitted)
    call([check_handle(fitted, FittedCircuit)]) do |arena|
      fitted_native = (fitted&.address || 0)
      circuit_native = arena.allocate(8)
      check(Native::FITTED_CIRCUIT_GET_CIRCUIT.call(fitted_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
  # and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
  # is freed. On a failure neither is written.
  def self.fitted_circuit_get_final_layout(fitted)
    call([check_handle(fitted, FittedCircuit)]) do |arena|
      fitted_native = (fitted&.address || 0)
      qubits_native = arena.allocate(8)
      qubit_count_native = arena.allocate(8)
      check(Native::FITTED_CIRCUIT_GET_FINAL_LAYOUT.call(fitted_native, qubits_native, qubit_count_native))
      read_numbers(read_numbers(qubits_native, 1, 8, 'J').first, read_numbers(qubit_count_native, 1, 8, 'J').first, 8, 'J')
    end
  end

  # Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
  # `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
  # freed. On a failure neither is written.
  def self.fitted_circuit_get_initial_layout(fitted)
    call([check_handle(fitted, FittedCircuit)]) do |arena|
      fitted_native = (fitted&.address || 0)
      qubits_native = arena.allocate(8)
      qubit_count_native = arena.allocate(8)
      check(Native::FITTED_CIRCUIT_GET_INITIAL_LAYOUT.call(fitted_native, qubits_native, qubit_count_native))
      read_numbers(read_numbers(qubits_native, 1, 8, 'J').first, read_numbers(qubit_count_native, 1, 8, 'J').first, 8, 'J')
    end
  end

  # Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
  # indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
  # OpenQASM 3.
  #
  # On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
  def self.format_qasm(qasm)
    call([]) do |arena|
      qasm_native = arena.copy_text(qasm)
      formatted_native = arena.allocate(8)
      check(Native::FORMAT_QASM.call(qasm_native, formatted_native))
      take_text(read_numbers(formatted_native, 1, 8, 'J').first)
    end
  end

  # Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
  # counts them under. The circuit is the one that ran: that of a fitted circuit.
  #
  # On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
  # that is measured into and has no values, or not as many as the others, is
  # `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
  # measures is `QRACE_UNSUPPORTED`.
  def self.get_counts_of_shots(circuit, measured)
    call([check_handle(circuit, QuantumCircuit), check_handle(measured, MeasuredBits)]) do |arena|
      circuit_native = (circuit&.address || 0)
      measured_native = (measured&.address || 0)
      counts_native = arena.allocate(8)
      check(Native::GET_COUNTS_OF_SHOTS.call(circuit_native, measured_native, counts_native))
      Counts.new(read_numbers(counts_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
  # mean over many shots, exactly.
  #
  # The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
  # and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
  def self.get_expectation_value(circuit, observable)
    call([check_handle(circuit, QuantumCircuit), check_handle(observable, SparsePauliOp)]) do |arena|
      circuit_native = (circuit&.address || 0)
      observable_native = (observable&.address || 0)
      value_native = arena.allocate(8)
      check(Native::GET_EXPECTATION_VALUE.call(circuit_native, observable_native, value_native))
      read_numbers(value_native, 1, 8, 'd').first
    end
  end

  # Writes to `*value` the mean of an observable over the shots that were counted.
  #
  # The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
  # its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
  # the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
  def self.get_expectation_value_of_counts(counts, observable)
    call([check_handle(counts, Counts), check_handle(observable, SparsePauliOp)]) do |arena|
      counts_native = (counts&.address || 0)
      observable_native = (observable&.address || 0)
      value_native = arena.allocate(8)
      check(Native::GET_EXPECTATION_VALUE_OF_COUNTS.call(counts_native, observable_native, value_native))
      read_numbers(value_native, 1, 8, 'd').first
    end
  end

  # Works out how fast the value of an observable that a circuit is expected to measure grows with
  # each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
  # parameter is given one.
  #
  # The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
  # parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
  # the number of its parameters. On success `*gradient` is a handle to free with
  # `qrace_gradient_free`; on failure it is null.
  def self.get_gradient(circuit, names, values, observable)
    call([check_handle(circuit, QuantumCircuit), check_handle(observable, SparsePauliOp)]) do |arena|
      circuit_native = (circuit&.address || 0)
      names_native = arena.copy_numbers(names, 'J') { |value| arena.copy_text(value) }
      name_count_native = get_length('name_count', names)
      values_native = arena.copy_numbers(values, 'd') { |value| check_number(value, 'values') }
      value_count_native = get_length('value_count', values)
      observable_native = (observable&.address || 0)
      gradient_native = arena.allocate(8)
      check(Native::GET_GRADIENT.call(circuit_native, names_native, name_count_native, values_native, value_count_native, observable_native, gradient_native))
      Gradient.new(read_numbers(gradient_native, 1, 8, 'J').first)
    end
  end

  # Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
  #
  # On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
  # null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
  # state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
  def self.get_statevector(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      statevector_native = arena.allocate(8)
      check(Native::GET_STATEVECTOR.call(circuit_native, statevector_native))
      Statevector.new(read_numbers(statevector_native, 1, 8, 'J').first)
    end
  end

  # The version of the library that is loaded, as `2027.1.9`. It may be another than the one a
  # program was compiled with.
  #
  # On success `*version` is text to free with `qrace_free_string`; on failure it is null.
  def self.get_version
    call([]) do |arena|
      version_native = arena.allocate(8)
      check(Native::GET_VERSION.call(version_native))
      take_text(read_numbers(version_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
  # `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
  # freed. On a failure neither is written.
  def self.gradient_get_values(gradient)
    call([check_handle(gradient, Gradient)]) do |arena|
      gradient_native = (gradient&.address || 0)
      values_native = arena.allocate(8)
      value_count_native = arena.allocate(8)
      check(Native::GRADIENT_GET_VALUES.call(gradient_native, values_native, value_count_native))
      read_numbers(read_numbers(values_native, 1, 8, 'J').first, read_numbers(value_count_native, 1, 8, 'J').first, 8, 'd')
    end
  end

  # Makes one step of a search: `oracle`, and then what turns the state about the one the search
  # starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
  # it is null.
  #
  # The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
  # says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.grover_operator(oracle, state_preparation)
    call([check_handle(oracle, QuantumCircuit), check_handle(state_preparation, QuantumCircuit)]) do |arena|
      oracle_native = (oracle&.address || 0)
      state_preparation_native = (state_preparation&.address || 0)
      circuit_native = arena.allocate(8)
      check(Native::GROVER_OPERATOR.call(oracle_native, state_preparation_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Makes the circuit that turns the sign of the amplitude of each marked value, and of no
  # other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
  # 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.grover_oracle(marked_states)
    call([]) do |arena|
      marked_states_native = arena.copy_numbers(marked_states, 'J') { |value| arena.copy_text(value) }
      marked_state_count_native = get_length('marked_state_count', marked_states)
      circuit_native = arena.allocate(8)
      check(Native::GROVER_ORACLE.call(marked_states_native, marked_state_count_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Makes the options a histogram has unless told otherwise: its own size, for a light page.
  #
  # On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
  # is null.
  def self.histogram_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::HISTOGRAM_OPTIONS_NEW.call(options_native))
      HistogramOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
  # is not above 0, or is above 1000, is refused.
  def self.histogram_options_set_scale(options, scale)
    call([check_handle(options, HistogramOptions)]) do
      options_native = (options&.address || 0)
      scale_native = check_number(scale, 'scale')
      check(Native::HISTOGRAM_OPTIONS_SET_SCALE.call(options_native, scale_native))
      nil
    end
  end

  # Sets whether a bar is as high as the part of the shots that had its key, and not as their
  # count.
  def self.histogram_options_set_should_show_probabilities(options, should_show_probabilities)
    call([check_handle(options, HistogramOptions)]) do
      options_native = (options&.address || 0)
      should_show_probabilities_native = (should_show_probabilities ? 1 : 0)
      check(Native::HISTOGRAM_OPTIONS_SET_SHOULD_SHOW_PROBABILITIES.call(options_native, should_show_probabilities_native))
      nil
    end
  end

  # Sets whether the chart is for a light page or a dark one.
  def self.histogram_options_set_theme(options, theme)
    call([check_handle(options, HistogramOptions)]) do
      options_native = (options&.address || 0)
      theme_native = get_number(THEME, theme, 'theme')
      check(Native::HISTOGRAM_OPTIONS_SET_THEME.call(options_native, theme_native))
      nil
    end
  end

  # Adds a copy of what a run counted to the end of the list, with the name it has in the chart.
  def self.histogram_runs_add(runs, name_, counts)
    call([check_handle(runs, HistogramRuns), check_handle(counts, Counts)]) do |arena|
      runs_native = (runs&.address || 0)
      name_native = arena.copy_text(name_)
      counts_native = (counts&.address || 0)
      check(Native::HISTOGRAM_RUNS_ADD.call(runs_native, name_native, counts_native))
      nil
    end
  end

  # Makes a list of runs, empty, to be drawn in one chart.
  #
  # On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
  def self.histogram_runs_new
    call([]) do |arena|
      runs_native = arena.allocate(8)
      check(Native::HISTOGRAM_RUNS_NEW.call(runs_native))
      HistogramRuns.new(read_numbers(runs_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
  # many there are. Those an `if_else` reads come before them, and one may come twice.
  #
  # The array is the instructions', valid until they are freed.
  def self.instructions_get_clbits(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      clbits_native = arena.allocate(8)
      clbit_count_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_CLBITS.call(instructions_native, index_native, clbits_native, clbit_count_native))
      read_numbers(read_numbers(clbits_native, 1, 8, 'J').first, read_numbers(clbit_count_native, 1, 8, 'J').first, 8, 'J')
    end
  end

  # Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
  # how many there are: none for any other instruction.
  #
  # The array is the instructions', valid until they are freed.
  def self.instructions_get_condition_clbits(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      clbits_native = arena.allocate(8)
      clbit_count_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_CONDITION_CLBITS.call(instructions_native, index_native, clbits_native, clbit_count_native))
      read_numbers(read_numbers(clbits_native, 1, 8, 'J').first, read_numbers(clbit_count_native, 1, 8, 'J').first, 8, 'J')
    end
  end

  # Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
  # `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
  # number. For any other number the `else` is done.
  #
  # The array is the instructions', valid until they are freed.
  def self.instructions_get_condition_values(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      values_native = arena.allocate(8)
      value_count_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_CONDITION_VALUES.call(instructions_native, index_native, values_native, value_count_native))
      read_numbers(read_numbers(values_native, 1, 8, 'J').first, read_numbers(value_count_native, 1, 8, 'J').first, 8, 'Q')
    end
  end

  # Writes to `*count` how many instructions there are.
  def self.instructions_get_count(instructions)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      count_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_COUNT.call(instructions_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
  # without an `else`, or for one that is no `if_else`.
  #
  # On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
  # is null.
  def self.instructions_get_else_block(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      block_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_ELSE_BLOCK.call(instructions_native, index_native, block_native))
      Instructions.new(read_numbers(block_native, 1, 8, 'J').first)
    end
  end

  # Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
  # no `if_else`.
  #
  # On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
  # is null.
  def self.instructions_get_if_block(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      block_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_IF_BLOCK.call(instructions_native, index_native, block_native))
      Instructions.new(read_numbers(block_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
  # `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
  #
  # It is zero-terminated text the instructions own, valid until they are freed.
  def self.instructions_get_name(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      name_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_NAME.call(instructions_native, index_native, name_native))
      read_text(read_numbers(name_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
  # there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
  # `set_bit` gives a bit.
  #
  # The array is the instructions', valid until they are freed.
  def self.instructions_get_params(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      params_native = arena.allocate(8)
      param_count_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_PARAMS.call(instructions_native, index_native, params_native, param_count_native))
      read_numbers(read_numbers(params_native, 1, 8, 'J').first, read_numbers(param_count_native, 1, 8, 'J').first, 8, 'd')
    end
  end

  # Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
  # many there are. The controls of a gate come first, and one of an `if_else` may come twice.
  #
  # The array is the instructions', valid until they are freed.
  def self.instructions_get_qubits(instructions, index)
    call([check_handle(instructions, Instructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      qubits_native = arena.allocate(8)
      qubit_count_native = arena.allocate(8)
      check(Native::INSTRUCTIONS_GET_QUBITS.call(instructions_native, index_native, qubits_native, qubit_count_native))
      read_numbers(read_numbers(qubits_native, 1, 8, 'J').first, read_numbers(qubit_count_native, 1, 8, 'J').first, 8, 'J')
    end
  end

  # Asks the backend to cancel the job.
  def self.job_cancel(job)
    call([check_handle(job, Job)]) do
      job_native = (job&.address || 0)
      check(Native::JOB_CANCEL.call(job_native))
      nil
    end
  end

  # Writes to `*info` how the job was measured.
  def self.job_data_get_info(data)
    call([check_handle(data, JobData)]) do |arena|
      data_native = (data&.address || 0)
      info_native = arena.allocate(32)
      check(Native::JOB_DATA_GET_INFO.call(data_native, info_native))
      read_job_data_info(read_bytes(info_native, 32))
    end
  end

  # Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
  # circuit come first, in the order they were made.
  def self.job_data_get_measurement(data, index)
    call([check_handle(data, JobData)]) do |arena|
      data_native = (data&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      measurement_native = arena.allocate(40)
      check(Native::JOB_DATA_GET_MEASUREMENT.call(data_native, index_native, measurement_native))
      read_measurement(read_bytes(measurement_native, 40))
    end
  end

  # Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
  # at `QRACE_MEAS_RAW`, the signal at each nanosecond.
  #
  # `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
  # the data are freed.
  def self.job_data_get_points(data, index)
    call([check_handle(data, JobData)]) do |arena|
      data_native = (data&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      points_native = arena.allocate(8)
      point_count_native = arena.allocate(8)
      check(Native::JOB_DATA_GET_POINTS.call(data_native, index_native, points_native, point_count_native))
      read_structs(read_numbers(points_native, 1, 8, 'J').first, read_numbers(point_count_native, 1, 8, 'J').first, 16).map { |value| read_complex(value) }
    end
  end

  # Reads a file that `qrace_job_save_data` wrote.
  #
  # On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
  def self.job_data_read(path)
    call([]) do |arena|
      path_native = arena.copy_text(path)
      data_native = arena.allocate(8)
      check(Native::JOB_DATA_READ.call(path_native, data_native))
      JobData.new(read_numbers(data_native, 1, 8, 'J').first)
    end
  end

  # Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
  # the points that the bits were worked out from.
  #
  # On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
  def self.job_get_data(job)
    call([check_handle(job, Job)]) do |arena|
      job_native = (job&.address || 0)
      data_native = arena.allocate(8)
      check(Native::JOB_GET_DATA.call(job_native, data_native))
      JobData.new(read_numbers(data_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
  #
  # It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
  def self.job_get_id(job)
    call([check_handle(job, Job)]) do |arena|
      job_native = (job&.address || 0)
      job_id_native = arena.allocate(8)
      check(Native::JOB_GET_ID.call(job_native, job_id_native))
      read_text(read_numbers(job_id_native, 1, 8, 'J').first)
    end
  end

  # Waits until the job has ended, and gives what its circuits measured. A job that failed or was
  # cancelled is refused with the reason.
  #
  # On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
  def self.job_get_result(job)
    call([check_handle(job, Job)]) do |arena|
      job_native = (job&.address || 0)
      result_native = arena.allocate(8)
      check(Native::JOB_GET_RESULT.call(job_native, result_native))
      JobResult.new(read_numbers(result_native, 1, 8, 'J').first)
    end
  end

  # Asks the server how far the job is, and writes it to `*job_status`.
  def self.job_get_status(job)
    call([check_handle(job, Job)]) do |arena|
      job_native = (job&.address || 0)
      job_status_native = arena.allocate(4)
      check(Native::JOB_GET_STATUS.call(job_native, job_status_native))
      get_choice(JOB_STATUS, read_numbers(job_status_native, 1, 4, 'l').first)
    end
  end

  # Writes to `*count` how many circuits the job had.
  def self.job_result_get_circuit_count(result)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      count_native = arena.allocate(8)
      check(Native::JOB_RESULT_GET_CIRCUIT_COUNT.call(result_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
  # counts at `QRACE_MEAS_CLASSIFIED` only.
  #
  # On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
  def self.job_result_get_counts(result, index)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      counts_native = arena.allocate(8)
      check(Native::JOB_RESULT_GET_COUNTS.call(result_native, index_native, counts_native))
      Counts.new(read_numbers(counts_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*meas_level` how far the backend worked out what it measured.
  def self.job_result_get_meas_level(result)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      meas_level_native = arena.allocate(4)
      check(Native::JOB_RESULT_GET_MEAS_LEVEL.call(result_native, meas_level_native))
      get_choice(MEAS_LEVEL, read_numbers(meas_level_native, 1, 4, 'l').first)
    end
  end

  # Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
  # measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
  def self.job_result_get_measured_bit_count(result, index)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      count_native = arena.allocate(8)
      check(Native::JOB_RESULT_GET_MEASURED_BIT_COUNT.call(result_native, index_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
  # for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
  #
  # On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
  def self.job_result_get_memory(result, index)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      memory_native = arena.allocate(8)
      check(Native::JOB_RESULT_GET_MEMORY.call(result_native, index_native, memory_native))
      take_text(read_numbers(memory_native, 1, 8, 'J').first)
    end
  end

  # Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
  # at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
  # signal at each nanosecond.
  #
  # `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
  # until the result is freed.
  def self.job_result_get_points(result, index, measured_bit)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      measured_bit_native = check_range(measured_bit, 0, 0xFFFF_FFFF_FFFF_FFFF, 'measured_bit')
      points_native = arena.allocate(8)
      point_count_native = arena.allocate(8)
      check(Native::JOB_RESULT_GET_POINTS.call(result_native, index_native, measured_bit_native, points_native, point_count_native))
      read_structs(read_numbers(points_native, 1, 8, 'J').first, read_numbers(point_count_native, 1, 8, 'J').first, 16).map { |value| read_complex(value) }
    end
  end

  # Writes to `*shots` how many times each circuit was run.
  def self.job_result_get_shots(result)
    call([check_handle(result, JobResult)]) do |arena|
      result_native = (result&.address || 0)
      shots_native = arena.allocate(8)
      check(Native::JOB_RESULT_GET_SHOTS.call(result_native, shots_native))
      read_numbers(shots_native, 1, 8, 'Q').first
    end
  end

  # Waits until the job has ended, and saves the file of all that it measured, over any file at
  # `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
  def self.job_save_data(job, path)
    call([check_handle(job, Job)]) do |arena|
      job_native = (job&.address || 0)
      path_native = arena.copy_text(path)
      check(Native::JOB_SAVE_DATA.call(job_native, path_native))
      nil
    end
  end

  # Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
  # is then. A job that has not ended is no failure: it may be waited for again.
  def self.job_wait(job, timeout)
    call([check_handle(job, Job)]) do |arena|
      job_native = (job&.address || 0)
      timeout_native = check_number(timeout, 'timeout')
      job_status_native = arena.allocate(4)
      check(Native::JOB_WAIT.call(job_native, timeout_native, job_status_native))
      get_choice(JOB_STATUS, read_numbers(job_status_native, 1, 4, 'l').first)
    end
  end

  # Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
  #
  # On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
  # null.
  def self.latex_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::LATEX_OPTIONS_NEW.call(options_native))
      LatexOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
  # marked with `…`. A `fold` of -1 is for one row as long as the circuit.
  def self.latex_options_set_fold(options, fold)
    call([check_handle(options, LatexOptions)]) do
      options_native = (options&.address || 0)
      fold_native = check_range(fold, -0x8000_0000, 0x7FFF_FFFF, 'fold')
      check(Native::LATEX_OPTIONS_SET_FOLD.call(options_native, fold_native))
      nil
    end
  end

  # Makes measured bits with no bit in them.
  #
  # On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
  # is null.
  def self.measured_bits_new
    call([]) do |arena|
      measured_native = arena.allocate(8)
      check(Native::MEASURED_BITS_NEW.call(measured_native))
      MeasuredBits.new(read_numbers(measured_native, 1, 8, 'J').first)
    end
  end

  # Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
  # it, shot by shot, as qrace-control gives it. The bits take a copy.
  def self.measured_bits_set(measured, name_, values)
    call([check_handle(measured, MeasuredBits)]) do |arena|
      measured_native = (measured&.address || 0)
      name_native = arena.copy_text(name_)
      values_native = arena.copy_numbers(values, 'd') { |value| check_number(value, 'values') }
      value_count_native = get_length('value_count', values)
      check(Native::MEASURED_BITS_SET.call(measured_native, name_native, values_native, value_count_native))
      nil
    end
  end

  # Gives the state after the measurement, as one of its own.
  #
  # On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
  # measured state; on failure it is null.
  def self.measured_state_get_statevector(measured)
    call([check_handle(measured, MeasuredState)]) do |arena|
      measured_native = (measured&.address || 0)
      statevector_native = arena.allocate(8)
      check(Native::MEASURED_STATE_GET_STATEVECTOR.call(measured_native, statevector_native))
      Statevector.new(read_numbers(statevector_native, 1, 8, 'J').first)
    end
  end

  # Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
  # the last character. On failure `*value` is null.
  def self.measured_state_get_value(measured)
    call([check_handle(measured, MeasuredState)]) do |arena|
      measured_native = (measured&.address || 0)
      value_native = arena.allocate(8)
      check(Native::MEASURED_STATE_GET_VALUE.call(measured_native, value_native))
      take_text(read_numbers(value_native, 1, 8, 'J').first)
    end
  end

  # Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
  # stay.
  #
  # The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
  # `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
  # is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.multiplier(num_state_qubits)
    call([]) do |arena|
      num_state_qubits_native = check_range(num_state_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_state_qubits')
      circuit_native = arena.allocate(8)
      check(Native::MULTIPLIER.call(num_state_qubits_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
  # the one added last counts.
  #
  # `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
  # that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
  # for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
  # no local noise of its own.
  def self.noise_model_add_local(noise, gate, qubits, local)
    call([check_handle(noise, NoiseModel), check_handle(local, NoiseModel)]) do |arena|
      noise_native = (noise&.address || 0)
      gate_native = arena.copy_text(gate)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      local_native = (local&.address || 0)
      check(Native::NOISE_MODEL_ADD_LOCAL.call(noise_native, gate_native, qubits_native, qubit_count_native, local_native))
      nil
    end
  end

  # Makes a noise model without noise, to set the noise of.
  #
  # On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
  def self.noise_model_new
    call([]) do |arena|
      noise_native = arena.allocate(8)
      check(Native::NOISE_MODEL_NEW.call(noise_native))
      NoiseModel.new(read_numbers(noise_native, 1, 8, 'J').first)
    end
  end

  # Sets the chance that a gate flips a qubit it is on: an X after it.
  def self.noise_model_set_bit_flip(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_BIT_FLIP.call(noise_native, chance_native))
      nil
    end
  end

  # Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
  def self.noise_model_set_depolarizing(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_DEPOLARIZING.call(noise_native, chance_native))
      nil
    end
  end

  # Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
  # nothing on each, and not nothing on both. Each of these 15 is as likely.
  def self.noise_model_set_depolarizing_pair(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_DEPOLARIZING_PAIR.call(noise_native, chance_native))
      nil
    end
  end

  # Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
  # for each of its qubits.
  def self.noise_model_set_depolarizing_two_qubit(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_DEPOLARIZING_TWO_QUBIT.call(noise_native, chance_native))
      nil
    end
  end

  # Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
  def self.noise_model_set_phase_flip(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_PHASE_FLIP.call(noise_native, chance_native))
      nil
    end
  end

  # Sets the chance that a qubit at 0 is read as 1.
  def self.noise_model_set_readout_0_as_1(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_READOUT_0_AS_1.call(noise_native, chance_native))
      nil
    end
  end

  # Sets the chance that a qubit at 1 is read as 0.
  def self.noise_model_set_readout_1_as_0(noise, chance)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      chance_native = check_number(chance, 'chance')
      check(Native::NOISE_MODEL_SET_READOUT_1_AS_0.call(noise_native, chance_native))
      nil
    end
  end

  # Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
  # three times are in seconds.
  #
  # `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
  # the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
  # long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
  def self.noise_model_set_relaxation(noise, t1, t2, gate_seconds)
    call([check_handle(noise, NoiseModel)]) do
      noise_native = (noise&.address || 0)
      t1_native = check_number(t1, 't1')
      t2_native = check_number(t2, 't2')
      gate_seconds_native = check_number(gate_seconds, 'gate_seconds')
      check(Native::NOISE_MODEL_SET_RELAXATION.call(noise_native, t1_native, t2_native, gate_seconds_native))
      nil
    end
  end

  # Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
  # measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
  # search starts from every value alike. More steps than this make it less likely again.
  #
  # More than 52 qubits are `QRACE_UNSUPPORTED`.
  def self.optimal_num_iterations(num_solutions, num_qubits)
    call([]) do |arena|
      num_solutions_native = check_range(num_solutions, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_solutions')
      num_qubits_native = check_range(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_qubits')
      num_iterations_native = arena.allocate(4)
      check(Native::OPTIMAL_NUM_ITERATIONS.call(num_solutions_native, num_qubits_native, num_iterations_native))
      read_numbers(num_iterations_native, 1, 4, 'L').first
    end
  end

  # Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
  # by a part `φ` of a whole turn and changes in no other way.
  #
  # The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
  # divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
  # The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
  # and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
  # `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.phase_estimation(num_evaluation_qubits, unitary)
    call([check_handle(unitary, QuantumCircuit)]) do |arena|
      num_evaluation_qubits_native = check_range(num_evaluation_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_evaluation_qubits')
      unitary_native = (unitary&.address || 0)
      circuit_native = arena.allocate(8)
      check(Native::PHASE_ESTIMATION.call(num_evaluation_qubits_native, unitary_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
  # value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
  #
  # The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
  # than 16 qubits is `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.prepare_state(amplitudes)
    call([]) do |arena|
      amplitudes_native = arena.copy_structs(amplitudes) { |value| pack_complex(value, arena) }
      amplitude_count_native = get_length('amplitude_count', amplitudes)
      circuit_native = arena.allocate(8)
      check(Native::PREPARE_STATE.call(amplitudes_native, amplitude_count_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*count` how many projects there are.
  def self.projects_get_count(projects)
    call([check_handle(projects, Projects)]) do |arena|
      projects_native = (projects&.address || 0)
      count_native = arena.allocate(8)
      check(Native::PROJECTS_GET_COUNT.call(projects_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*project` the project at `index`, from 0.
  def self.projects_get_project(projects, index)
    call([check_handle(projects, Projects)]) do |arena|
      projects_native = (projects&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      project_native = arena.allocate(40)
      check(Native::PROJECTS_GET_PROJECT.call(projects_native, index_native, project_native))
      read_project(read_bytes(project_native, 40))
    end
  end

  # Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
  # read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
  # for no project.
  #
  # On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
  # failure it is null.
  def self.provider_create_time_request(provider, project_id, qpu_seconds, reason)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      project_id_native = arena.copy_text(project_id)
      qpu_seconds_native = check_number(qpu_seconds, 'qpu_seconds')
      reason_native = arena.copy_text(reason)
      request_id_native = arena.allocate(8)
      check(Native::PROVIDER_CREATE_TIME_REQUEST.call(provider_native, project_id_native, qpu_seconds_native, reason_native, request_id_native))
      take_text(read_numbers(request_id_native, 1, 8, 'J').first)
    end
  end

  # Asks the server for the quantum computer of a name.
  #
  # On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
  def self.provider_get_backend(provider, name_)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      name_native = arena.copy_text(name_)
      backend_native = arena.allocate(8)
      check(Native::PROVIDER_GET_BACKEND.call(provider_native, name_native, backend_native))
      Backend.new(read_numbers(backend_native, 1, 8, 'J').first)
    end
  end

  # Asks the server for the quantum computers it knows, those that are offline too.
  #
  # On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
  def self.provider_get_backends(provider)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      backends_native = arena.allocate(8)
      check(Native::PROVIDER_GET_BACKENDS.call(provider_native, backends_native))
      Backends.new(read_numbers(backends_native, 1, 8, 'J').first)
    end
  end

  # Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
  # finds are that user's alone. It is for a program that sends jobs for others, as a server does.
  # `provider` must have been made with a key.
  #
  # On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
  def self.provider_get_for_user(provider, user)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      user_native = arena.copy_text(user)
      user_provider_native = arena.allocate(8)
      check(Native::PROVIDER_GET_FOR_USER.call(provider_native, user_native, user_provider_native))
      Provider.new(read_numbers(user_provider_native, 1, 8, 'J').first)
    end
  end

  # Asks the server for a job that was sent before, by its id, from this program or another. The
  # bits of its counts are in one register, as the server does not know the names of others.
  #
  # On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
  def self.provider_get_job(provider, job_id)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      job_id_native = arena.copy_text(job_id)
      job_native = arena.allocate(8)
      check(Native::PROVIDER_GET_JOB.call(provider_native, job_id_native, job_native))
      Job.new(read_numbers(job_native, 1, 8, 'J').first)
    end
  end

  # Asks the cloud for the projects of the token's user, by name. The token must be for no project.
  #
  # On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
  def self.provider_get_projects(provider)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      projects_native = arena.allocate(8)
      check(Native::PROVIDER_GET_PROJECTS.call(provider_native, projects_native))
      Projects.new(read_numbers(projects_native, 1, 8, 'J').first)
    end
  end

  # Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
  # must be for no project.
  #
  # On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
  def self.provider_get_requests(provider)
    call([check_handle(provider, Provider)]) do |arena|
      provider_native = (provider&.address || 0)
      requests_native = arena.allocate(8)
      check(Native::PROVIDER_GET_REQUESTS.call(provider_native, requests_native))
      Requests.new(read_numbers(requests_native, 1, 8, 'J').first)
    end
  end

  # Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
  # that its page Tokens gave. Nothing is sent yet.
  #
  # On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
  def self.provider_new(url, token)
    call([]) do |arena|
      url_native = arena.copy_text(url)
      token_native = arena.copy_text(token)
      provider_native = arena.allocate(8)
      check(Native::PROVIDER_NEW.call(url_native, token_native, provider_native))
      Provider.new(read_numbers(provider_native, 1, 8, 'J').first)
    end
  end

  # Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
  # between. The admin of the runner must have registered the public key of `client`; `key_file`
  # is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
  # that not every user of this computer can read. The key signs each request and is never sent.
  # Nothing is sent yet.
  #
  # On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
  def self.provider_new_with_key(url, client, key_file)
    call([]) do |arena|
      url_native = arena.copy_text(url)
      client_native = arena.copy_text(client)
      key_file_native = arena.copy_text(key_file)
      provider_native = arena.allocate(8)
      check(Native::PROVIDER_NEW_WITH_KEY.call(url_native, client_native, key_file_native, provider_native))
      Provider.new(read_numbers(provider_native, 1, 8, 'J').first)
    end
  end

  # Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
  # times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
  #
  # Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
  # cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
  # is `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.qaoa_ansatz(cost_operator, reps)
    call([check_handle(cost_operator, SparsePauliOp)]) do |arena|
      cost_operator_native = (cost_operator&.address || 0)
      reps_native = check_range(reps, 0, 0xFFFF_FFFF_FFFF_FFFF, 'reps')
      circuit_native = arena.allocate(8)
      check(Native::QAOA_ANSATZ.call(cost_operator_native, reps_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
  # `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
  # `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.qft(num_qubits)
    call([]) do |arena|
      num_qubits_native = check_range(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_qubits')
      circuit_native = arena.allocate(8)
      check(Native::QFT.call(num_qubits_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Adds `size` bits under a name. They are numbered after the bits there are.
  def self.quantum_circuit_add_classical_register(circuit, size, name_)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      size_native = check_range(size, 0, 0xFFFF_FFFF_FFFF_FFFF, 'size')
      name_native = arena.copy_text(name_)
      check(Native::QUANTUM_CIRCUIT_ADD_CLASSICAL_REGISTER.call(circuit_native, size_native, name_native))
      nil
    end
  end

  # Adds `size` qubits under a name. They are numbered after the qubits there are.
  def self.quantum_circuit_add_quantum_register(circuit, size, name_)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      size_native = check_range(size, 0, 0xFFFF_FFFF_FFFF_FFFF, 'size')
      name_native = arena.copy_text(name_)
      check(Native::QUANTUM_CIRCUIT_ADD_QUANTUM_REGISTER.call(circuit_native, size_native, name_native))
      nil
    end
  end

  # Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
  # what the `h`, `cx` and `rz` of a wrapper call.
  #
  # `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
  # order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
  def self.quantum_circuit_append(circuit, name_, params, qubits)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      name_native = arena.copy_text(name_)
      params_native = arena.copy_numbers(params, 'd') { |value| check_number(value, 'params') }
      param_count_native = get_length('param_count', params)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      check(Native::QUANTUM_CIRCUIT_APPEND.call(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native))
      nil
    end
  end

  # Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
  # `2 * theta + pi / 2`.
  #
  # A name in `params` that the program does not have is a new parameter of the circuit, for
  # `qrace_quantum_circuit_assign_parameters` to give a value.
  def self.quantum_circuit_append_expressions(circuit, name_, params, qubits)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      name_native = arena.copy_text(name_)
      params_native = arena.copy_numbers(params, 'J') { |value| arena.copy_text(value) }
      param_count_native = get_length('param_count', params)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      check(Native::QUANTUM_CIRCUIT_APPEND_EXPRESSIONS.call(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native))
      nil
    end
  end

  # Makes the circuit with parameters given values: `values[i]` is for the parameter
  # `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
  #
  # An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
  # `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
  # name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
  # that are not as many.
  def self.quantum_circuit_assign_parameters(circuit, names, values)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      names_native = arena.copy_numbers(names, 'J') { |value| arena.copy_text(value) }
      name_count_native = get_length('name_count', names)
      values_native = arena.copy_numbers(values, 'd') { |value| check_number(value, 'values') }
      value_count_native = get_length('value_count', values)
      assigned_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_ASSIGN_PARAMETERS.call(circuit_native, names_native, name_count_native, values_native, value_count_native, assigned_native))
      QuantumCircuit.new(read_numbers(assigned_native, 1, 8, 'J').first)
    end
  end

  # Keeps what is before it on these qubits apart from what is after it, in a drawing and when
  # gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
  def self.quantum_circuit_barrier(circuit, qubits)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      check(Native::QUANTUM_CIRCUIT_BARRIER.call(circuit_native, qubits_native, qubit_count_native))
      nil
    end
  end

  # Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
  # bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
  # bits.
  #
  # `circuit` keeps its program and its parameters. `other` is written as the instructions it
  # comes to, so its parameters need values. On success `*composed` is a handle to free with
  # `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
  # `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
  def self.quantum_circuit_compose(circuit, other, qubits, clbits)
    call([check_handle(circuit, QuantumCircuit), check_handle(other, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      other_native = (other&.address || 0)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      clbits_native = arena.copy_numbers(clbits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'clbits') }
      clbit_count_native = get_length('clbit_count', clbits)
      composed_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_COMPOSE.call(circuit_native, other_native, qubits_native, qubit_count_native, clbits_native, clbit_count_native, composed_native))
      QuantumCircuit.new(read_numbers(composed_native, 1, 8, 'J').first)
    end
  end

  # Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
  # They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
  # bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
  #
  # On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
  # is null.
  def self.quantum_circuit_control(circuit, num_ctrl_qubits)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      num_ctrl_qubits_native = check_range(num_ctrl_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_ctrl_qubits')
      controlled_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_CONTROL.call(circuit_native, num_ctrl_qubits_native, controlled_native))
      QuantumCircuit.new(read_numbers(controlled_native, 1, 8, 'J').first)
    end
  end

  # Makes a circuit that is the same as another, and apart from it: a change to one is no change
  # to the other. One may then be simulated on a thread while the other is added to.
  #
  # On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.quantum_circuit_copy(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      copy_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_COPY.call(circuit_native, copy_native))
      QuantumCircuit.new(read_numbers(copy_native, 1, 8, 'J').first)
    end
  end

  # Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
  # `measure`. A barrier is counted too. The circuit is evaluated for it.
  #
  # On success `*counts` is a handle to read as the counts of a simulation are and to free with
  # `qrace_counts_free`; on failure it is null.
  def self.quantum_circuit_count_ops(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      counts_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_COUNT_OPS.call(circuit_native, counts_native))
      Counts.new(read_numbers(counts_native, 1, 8, 'J').first)
    end
  end

  # Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
  # `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
  def self.quantum_circuit_delay(circuit, duration, qubits, unit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      duration_native = check_number(duration, 'duration')
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      unit_native = arena.copy_text(unit)
      check(Native::QUANTUM_CIRCUIT_DELAY.call(circuit_native, duration_native, qubits_native, qubit_count_native, unit_native))
      nil
    end
  end

  # Writes to `*depth` how many steps the circuit takes if operations on different qubits are
  # done at once: the longest row of operations that each wait for the one before. A barrier is
  # no step.
  #
  # The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
  # drawn.
  def self.quantum_circuit_depth(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      depth_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_DEPTH.call(circuit_native, depth_native))
      read_numbers(depth_native, 1, 8, 'J').first
    end
  end

  # Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
  # is read too, converted first as `qrace_convert_qasm2` converts one.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.quantum_circuit_from_qasm(qasm)
    call([]) do |arena|
      qasm_native = arena.copy_text(qasm)
      circuit_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_FROM_QASM.call(qasm_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
  # from beside it, and its statements are part of the circuit.
  #
  # `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
  # `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
  # line and column of the `include`, and its message names the file and the place in it. A
  # program that holds a zero byte, where a text of C ends, is refused.
  def self.quantum_circuit_from_qasm_file(path)
    call([]) do |arena|
      path_native = arena.copy_text(path)
      circuit_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_FROM_QASM_FILE.call(path_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
  # of their bits.
  def self.quantum_circuit_get_creg(circuit, index)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      creg_native = arena.allocate(24)
      check(Native::QUANTUM_CIRCUIT_GET_CREG.call(circuit_native, index_native, creg_native))
      read_register(read_bytes(creg_native, 24))
    end
  end

  # Writes to `*count` how many classical registers the circuit has.
  def self.quantum_circuit_get_creg_count(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      count_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_GET_CREG_COUNT.call(circuit_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
  # the gates of `stdgates.inc`, and its angles are worked out.
  #
  # On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
  # null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
  # anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
  def self.quantum_circuit_get_instructions(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      instructions_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_GET_INSTRUCTIONS.call(circuit_native, instructions_native))
      Instructions.new(read_numbers(instructions_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
  # order the program declares them.
  #
  # The name is zero-terminated text the circuit owns: do not free it. It is valid until the
  # circuit is freed.
  def self.quantum_circuit_get_parameter(circuit, index)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      name_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_GET_PARAMETER.call(circuit_native, index_native, name_native))
      read_text(read_numbers(name_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*count` how many parameters the circuit has: the inputs of its program that are
  # yet to be given a value, as `input float theta;`.
  def self.quantum_circuit_get_parameter_count(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      count_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_GET_PARAMETER_COUNT.call(circuit_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
  # of their qubits: those of a program that names hardware qubits come first, `$0` and up.
  def self.quantum_circuit_get_qreg(circuit, index)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      qreg_native = arena.allocate(24)
      check(Native::QUANTUM_CIRCUIT_GET_QREG.call(circuit_native, index_native, qreg_native))
      read_register(read_bytes(qreg_native, 24))
    end
  end

  # Writes to `*count` how many quantum registers the circuit has.
  def self.quantum_circuit_get_qreg_count(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      count_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_GET_QREG_COUNT.call(circuit_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
  # measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
  #
  # On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
  # is null.
  def self.quantum_circuit_inverse(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      inverse_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_INVERSE.call(circuit_native, inverse_native))
      QuantumCircuit.new(read_numbers(inverse_native, 1, 8, 'J').first)
    end
  end

  # Measures a qubit into a bit.
  def self.quantum_circuit_measure(circuit, qubit, clbit)
    call([check_handle(circuit, QuantumCircuit)]) do
      circuit_native = (circuit&.address || 0)
      qubit_native = check_range(qubit, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubit')
      clbit_native = check_range(clbit, 0, 0xFFFF_FFFF_FFFF_FFFF, 'clbit')
      check(Native::QUANTUM_CIRCUIT_MEASURE.call(circuit_native, qubit_native, clbit_native))
      nil
    end
  end

  # Measures every qubit into a new register of bits, `meas`, after a barrier.
  def self.quantum_circuit_measure_all(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do
      circuit_native = (circuit&.address || 0)
      check(Native::QUANTUM_CIRCUIT_MEASURE_ALL.call(circuit_native))
      nil
    end
  end

  # Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
  # `c`, with the gates of `stdgates.inc`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
  def self.quantum_circuit_new(num_qubits, num_clbits)
    call([]) do |arena|
      num_qubits_native = check_range(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_qubits')
      num_clbits_native = check_range(num_clbits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_clbits')
      circuit_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_NEW.call(num_qubits_native, num_clbits_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*num_clbits` how many bits the circuit has.
  def self.quantum_circuit_num_clbits(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      num_clbits_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_NUM_CLBITS.call(circuit_native, num_clbits_native))
      read_numbers(num_clbits_native, 1, 8, 'J').first
    end
  end

  # Writes to `*num_qubits` how many qubits the circuit has.
  def self.quantum_circuit_num_qubits(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      num_qubits_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_NUM_QUBITS.call(circuit_native, num_qubits_native))
      read_numbers(num_qubits_native, 1, 8, 'J').first
    end
  end

  # Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
  # more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
  #
  # On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
  # is null.
  def self.quantum_circuit_power(circuit, exponent)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      exponent_native = check_range(exponent, -0x8000_0000, 0x7FFF_FFFF, 'exponent')
      power_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_POWER.call(circuit_native, exponent_native, power_native))
      QuantumCircuit.new(read_numbers(power_native, 1, 8, 'J').first)
    end
  end

  # Puts a qubit back to 0.
  def self.quantum_circuit_reset(circuit, qubit)
    call([check_handle(circuit, QuantumCircuit)]) do
      circuit_native = (circuit&.address || 0)
      qubit_native = check_range(qubit, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubit')
      check(Native::QUANTUM_CIRCUIT_RESET.call(circuit_native, qubit_native))
      nil
    end
  end

  # Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
  # delays. The circuit is evaluated for it.
  def self.quantum_circuit_size(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      size_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_SIZE.call(circuit_native, size_native))
      read_numbers(size_native, 1, 8, 'J').first
    end
  end

  # Writes the circuit as the text of an OpenQASM 3 program.
  #
  # On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
  def self.quantum_circuit_to_qasm(circuit)
    call([check_handle(circuit, QuantumCircuit)]) do |arena|
      circuit_native = (circuit&.address || 0)
      qasm_native = arena.allocate(8)
      check(Native::QUANTUM_CIRCUIT_TO_QASM.call(circuit_native, qasm_native))
      take_text(read_numbers(qasm_native, 1, 8, 'J').first)
    end
  end

  # Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
  # again. It has real amplitudes only.
  #
  # Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
  # each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
  #
  # On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
  # null.
  def self.real_amplitudes(num_qubits, entanglement, reps)
    call([]) do |arena|
      num_qubits_native = check_range(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_qubits')
      entanglement_native = get_number(ENTANGLEMENT, entanglement, 'entanglement')
      reps_native = check_range(reps, 0, 0xFFFF_FFFF_FFFF_FFFF, 'reps')
      circuit_native = arena.allocate(8)
      check(Native::REAL_AMPLITUDES.call(num_qubits_native, entanglement_native, reps_native, circuit_native))
      QuantumCircuit.new(read_numbers(circuit_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*count` how many requests there are.
  def self.requests_get_count(requests)
    call([check_handle(requests, Requests)]) do |arena|
      requests_native = (requests&.address || 0)
      count_native = arena.allocate(8)
      check(Native::REQUESTS_GET_COUNT.call(requests_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*request` the request at `index`, from 0.
  def self.requests_get_request(requests, index)
    call([check_handle(requests, Requests)]) do |arena|
      requests_native = (requests&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      request_native = arena.allocate(72)
      check(Native::REQUESTS_GET_REQUEST.call(requests_native, index_native, request_native))
      read_request(read_bytes(request_native, 72))
    end
  end

  # Makes the options of a job: 1024 shots, of which the bits are sent.
  #
  # On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
  def self.run_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::RUN_OPTIONS_NEW.call(options_native))
      RunOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
  # called.
  def self.run_options_set_meas_level(options, meas_level)
    call([check_handle(options, RunOptions)]) do
      options_native = (options&.address || 0)
      meas_level_native = get_number(MEAS_LEVEL, meas_level, 'meas_level')
      check(Native::RUN_OPTIONS_SET_MEAS_LEVEL.call(options_native, meas_level_native))
      nil
    end
  end

  # Sets whether the backend sends the points of each shot, as it does at
  # `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
  # `QRACE_MEAS_RAW`. Bits always come shot by shot.
  def self.run_options_set_meas_return(options, meas_return)
    call([check_handle(options, RunOptions)]) do
      options_native = (options&.address || 0)
      meas_return_native = get_number(MEAS_RETURN_TYPE, meas_return, 'meas_return')
      check(Native::RUN_OPTIONS_SET_MEAS_RETURN.call(options_native, meas_return_native))
      nil
    end
  end

  # Sets the project whose time the job takes, by its id. A token that is for a project says it already,
  # and a runner has no projects.
  def self.run_options_set_project_id(options, project_id)
    call([check_handle(options, RunOptions)]) do |arena|
      options_native = (options&.address || 0)
      project_id_native = arena.copy_text(project_id)
      check(Native::RUN_OPTIONS_SET_PROJECT_ID.call(options_native, project_id_native))
      nil
    end
  end

  # Sets how many times each circuit is run.
  def self.run_options_set_shots(options, shots)
    call([check_handle(options, RunOptions)]) do
      options_native = (options&.address || 0)
      shots_native = check_range(shots, 0, 0xFFFF_FFFF_FFFF_FFFF, 'shots')
      check(Native::RUN_OPTIONS_SET_SHOTS.call(options_native, shots_native))
      nil
    end
  end

  # Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
  # its bits measured.
  #
  # `options` is null, or what is asked of the run. On success `*result` is a handle to free
  # with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
  # options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
  # times are not possible, is `QRACE_INVALID_INPUT`.
  def self.simulate(circuit, options)
    call([check_handle(circuit, QuantumCircuit), check_handle(options, SimulationOptions)]) do |arena|
      circuit_native = (circuit&.address || 0)
      options_native = (options&.address || 0)
      result_native = arena.allocate(8)
      check(Native::SIMULATE.call(circuit_native, options_native, result_native))
      SimulationResult.new(read_numbers(result_native, 1, 8, 'J').first)
    end
  end

  # Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
  # each run, at most 28 qubits, and no noise.
  #
  # On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
  # is null.
  def self.simulation_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::SIMULATION_OPTIONS_NEW.call(options_native))
      SimulationOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
  # takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
  # is unless set are 4 GiB.
  def self.simulation_options_set_max_qubits(options, max_qubits)
    call([check_handle(options, SimulationOptions)]) do
      options_native = (options&.address || 0)
      max_qubits_native = check_range(max_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'max_qubits')
      check(Native::SIMULATION_OPTIONS_SET_MAX_QUBITS.call(options_native, max_qubits_native))
      nil
    end
  end

  # Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
  # freed after. Gates are exact unless this is set.
  def self.simulation_options_set_noise(options, noise)
    call([check_handle(options, SimulationOptions), check_handle(noise, NoiseModel)]) do
      options_native = (options&.address || 0)
      noise_native = (noise&.address || 0)
      check(Native::SIMULATION_OPTIONS_SET_NOISE.call(options_native, noise_native))
      nil
    end
  end

  # Sets what the random numbers start from: the same seed gives the same counts. Options whose
  # seed is not set give each run a seed of its own, which its result names.
  def self.simulation_options_set_seed(options, seed)
    call([check_handle(options, SimulationOptions)]) do
      options_native = (options&.address || 0)
      seed_native = check_range(seed, 0, 0xFFFF_FFFF_FFFF_FFFF, 'seed')
      check(Native::SIMULATION_OPTIONS_SET_SEED.call(options_native, seed_native))
      nil
    end
  end

  # Sets how many times the circuit is run. A simulation with no shots is refused.
  def self.simulation_options_set_shots(options, shots)
    call([check_handle(options, SimulationOptions)]) do
      options_native = (options&.address || 0)
      shots_native = check_range(shots, 0, 0xFFFF_FFFF_FFFF_FFFF, 'shots')
      check(Native::SIMULATION_OPTIONS_SET_SHOTS.call(options_native, shots_native))
      nil
    end
  end

  # Gives how many shots measured each value of the bits, as counts of their own.
  #
  # On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
  # result; on failure it is null.
  def self.simulation_result_get_counts(result)
    call([check_handle(result, SimulationResult)]) do |arena|
      result_native = (result&.address || 0)
      counts_native = arena.allocate(8)
      check(Native::SIMULATION_RESULT_GET_COUNTS.call(result_native, counts_native))
      Counts.new(read_numbers(counts_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*seed` the seed the run used: given again, it gives the same counts again.
  def self.simulation_result_get_seed(result)
    call([check_handle(result, SimulationResult)]) do |arena|
      result_native = (result&.address || 0)
      seed_native = arena.allocate(8)
      check(Native::SIMULATION_RESULT_GET_SEED.call(result_native, seed_native))
      read_numbers(seed_native, 1, 8, 'Q').first
    end
  end

  # Writes to `*shots` how many times the circuit was run.
  def self.simulation_result_get_shots(result)
    call([check_handle(result, SimulationResult)]) do |arena|
      result_native = (result&.address || 0)
      shots_native = arena.allocate(8)
      check(Native::SIMULATION_RESULT_GET_SHOTS.call(result_native, shots_native))
      read_numbers(shots_native, 1, 8, 'Q').first
    end
  end

  # Makes an observable that is the same as another, and apart from it: a gradient or an
  # expectation value may be worked out with one on a thread while the other is used, or freed.
  #
  # On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
  def self.sparse_pauli_op_copy(observable)
    call([check_handle(observable, SparsePauliOp)]) do |arena|
      observable_native = (observable&.address || 0)
      copy_native = arena.allocate(8)
      check(Native::SPARSE_PAULI_OP_COPY.call(observable_native, copy_native))
      SparsePauliOp.new(read_numbers(copy_native, 1, 8, 'J').first)
    end
  end

  # Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
  #
  # The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
  # handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
  def self.sparse_pauli_op_from_list(labels, coefficients)
    call([]) do |arena|
      labels_native = arena.copy_numbers(labels, 'J') { |value| arena.copy_text(value) }
      label_count_native = get_length('label_count', labels)
      coefficients_native = arena.copy_numbers(coefficients, 'd') { |value| check_number(value, 'coefficients') }
      coefficient_count_native = get_length('coefficient_count', coefficients)
      observable_native = arena.allocate(8)
      check(Native::SPARSE_PAULI_OP_FROM_LIST.call(labels_native, label_count_native, coefficients_native, coefficient_count_native, observable_native))
      SparsePauliOp.new(read_numbers(observable_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
  # they were given in.
  def self.sparse_pauli_op_get_term(observable, index)
    call([check_handle(observable, SparsePauliOp)]) do |arena|
      observable_native = (observable&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      term_native = arena.allocate(16)
      check(Native::SPARSE_PAULI_OP_GET_TERM.call(observable_native, index_native, term_native))
      read_pauli_term(read_bytes(term_native, 16))
    end
  end

  # Writes to `*count` how many Pauli strings the observable is the sum of.
  def self.sparse_pauli_op_get_term_count(observable)
    call([check_handle(observable, SparsePauliOp)]) do |arena|
      observable_native = (observable&.address || 0)
      count_native = arena.allocate(8)
      check(Native::SPARSE_PAULI_OP_GET_TERM_COUNT.call(observable_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
  # strings has.
  def self.sparse_pauli_op_num_qubits(observable)
    call([check_handle(observable, SparsePauliOp)]) do |arena|
      observable_native = (observable&.address || 0)
      num_qubits_native = arena.allocate(8)
      check(Native::SPARSE_PAULI_OP_NUM_QUBITS.call(observable_native, num_qubits_native))
      read_numbers(num_qubits_native, 1, 8, 'J').first
    end
  end

  # Gives the state that the gates of a circuit leave of a state, which stays as it is.
  #
  # On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
  # circuit is on as many qubits as the state, and one that measures or resets a qubit is
  # `QRACE_INVALID_INPUT`.
  def self.statevector_evolve(statevector, circuit)
    call([check_handle(statevector, Statevector), check_handle(circuit, QuantumCircuit)]) do |arena|
      statevector_native = (statevector&.address || 0)
      circuit_native = (circuit&.address || 0)
      evolved_native = arena.allocate(8)
      check(Native::STATEVECTOR_EVOLVE.call(statevector_native, circuit_native, evolved_native))
      Statevector.new(read_numbers(evolved_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*value` what a state is expected to measure of an observable: its mean over many
  # shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
  def self.statevector_expectation_value(statevector, observable)
    call([check_handle(statevector, Statevector), check_handle(observable, SparsePauliOp)]) do |arena|
      statevector_native = (statevector&.address || 0)
      observable_native = (observable&.address || 0)
      value_native = arena.allocate(8)
      check(Native::STATEVECTOR_EXPECTATION_VALUE.call(statevector_native, observable_native, value_native))
      read_numbers(value_native, 1, 8, 'd').first
    end
  end

  # Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
  # a 1, and `r` and `l` for those with an `s` after the `h`.
  #
  # On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
  # null.
  def self.statevector_from_label(label)
    call([]) do |arena|
      label_native = arena.copy_text(label)
      statevector_native = arena.allocate(8)
      check(Native::STATEVECTOR_FROM_LABEL.call(label_native, statevector_native))
      Statevector.new(read_numbers(statevector_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
  # `qrace_statevector_get_amplitudes` gives.
  #
  # An index past the last amplitude is `QRACE_INVALID_INPUT`.
  def self.statevector_get_amplitude(statevector, index)
    call([check_handle(statevector, Statevector)]) do |arena|
      statevector_native = (statevector&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      amplitude_native = arena.allocate(16)
      check(Native::STATEVECTOR_GET_AMPLITUDE.call(statevector_native, index_native, amplitude_native))
      read_complex(read_bytes(amplitude_native, 16))
    end
  end

  # Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
  # there are: 2 to the power of the qubits.
  #
  # The amplitude at an index is that of the value of the qubits whose number the index is,
  # where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
  # state is freed. On a failure neither is written.
  def self.statevector_get_amplitudes(statevector)
    call([check_handle(statevector, Statevector)]) do |arena|
      statevector_native = (statevector&.address || 0)
      amplitudes_native = arena.allocate(8)
      amplitude_count_native = arena.allocate(8)
      check(Native::STATEVECTOR_GET_AMPLITUDES.call(statevector_native, amplitudes_native, amplitude_count_native))
      read_structs(read_numbers(amplitudes_native, 1, 8, 'J').first, read_numbers(amplitude_count_native, 1, 8, 'J').first, 16).map { |value| read_complex(value) }
    end
  end

  # Gives how many bytes the amplitudes of the state take, or 0 if it is null.
  #
  # It is for a language whose garbage collector has to be told what a handle holds.
  def self.statevector_get_memory_size(statevector)
    call([check_handle(statevector, Statevector)]) do
      statevector_native = (statevector&.address || 0)
      Native::STATEVECTOR_GET_MEMORY_SIZE.call(statevector_native)
    end
  end

  # Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
  # `*probabilities_count` how many there are: 2 to the power of the qubits.
  #
  # The probability at an index is that of the value whose number the index is, as with
  # `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
  # freed. The first call works it out, and takes half as much memory again as the state does.
  # On a failure neither is written.
  def self.statevector_get_probabilities(statevector)
    call([check_handle(statevector, Statevector)]) do |arena|
      statevector_native = (statevector&.address || 0)
      probabilities_native = arena.allocate(8)
      probabilities_count_native = arena.allocate(8)
      check(Native::STATEVECTOR_GET_PROBABILITIES.call(statevector_native, probabilities_native, probabilities_count_native))
      read_numbers(read_numbers(probabilities_native, 1, 8, 'J').first, read_numbers(probabilities_count_native, 1, 8, 'J').first, 8, 'd')
    end
  end

  # Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
  #
  # `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
  # with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
  # failure it is null.
  def self.statevector_measure(statevector, qubits, seed)
    call([check_handle(statevector, Statevector)]) do |arena|
      statevector_native = (statevector&.address || 0)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      seed_native = arena.copy_numbers([seed].compact, 'Q') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'seed') }
      measured_native = arena.allocate(8)
      check(Native::STATEVECTOR_MEASURE.call(statevector_native, qubits_native, qubit_count_native, seed_native, measured_native))
      MeasuredState.new(read_numbers(measured_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*num_qubits` how many qubits the state is of.
  def self.statevector_num_qubits(statevector)
    call([check_handle(statevector, Statevector)]) do |arena|
      statevector_native = (statevector&.address || 0)
      num_qubits_native = arena.allocate(8)
      check(Native::STATEVECTOR_NUM_QUBITS.call(statevector_native, num_qubits_native))
      read_numbers(num_qubits_native, 1, 8, 'J').first
    end
  end

  # Measures every qubit of `shots` copies of a state, and counts what they were.
  #
  # `seed` is null, or what the random numbers start from: the same one gives the same counts. On
  # success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
  def self.statevector_sample_counts(statevector, shots, seed)
    call([check_handle(statevector, Statevector)]) do |arena|
      statevector_native = (statevector&.address || 0)
      shots_native = check_range(shots, 0, 0xFFFF_FFFF_FFFF_FFFF, 'shots')
      seed_native = arena.copy_numbers([seed].compact, 'Q') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'seed') }
      counts_native = arena.allocate(8)
      check(Native::STATEVECTOR_SAMPLE_COUNTS.call(statevector_native, shots_native, seed_native, counts_native))
      Counts.new(read_numbers(counts_native, 1, 8, 'J').first)
    end
  end

  # Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
  # its own size, for a light page.
  #
  # On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
  # null.
  def self.svg_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::SVG_OPTIONS_NEW.call(options_native))
      SvgOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
  # marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
  def self.svg_options_set_fold(options, fold)
    call([check_handle(options, SvgOptions)]) do
      options_native = (options&.address || 0)
      fold_native = check_range(fold, -0x8000_0000, 0x7FFF_FFFF, 'fold')
      check(Native::SVG_OPTIONS_SET_FOLD.call(options_native, fold_native))
      nil
    end
  end

  # Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
  # that is not above 0, or is above 1000, is refused.
  def self.svg_options_set_scale(options, scale)
    call([check_handle(options, SvgOptions)]) do
      options_native = (options&.address || 0)
      scale_native = check_number(scale, 'scale')
      check(Native::SVG_OPTIONS_SET_SCALE.call(options_native, scale_native))
      nil
    end
  end

  # Sets whether the drawing is for a light page or a dark one.
  def self.svg_options_set_theme(options, theme)
    call([check_handle(options, SvgOptions)]) do
      options_native = (options&.address || 0)
      theme_native = get_number(THEME, theme, 'theme')
      check(Native::SVG_OPTIONS_SET_THEME.call(options_native, theme_native))
      nil
    end
  end

  # Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
  # below, as it does after the columns of the fold. A row has one column at least. A width that is
  # not above 0, or is no finite number, is refused.
  def self.svg_options_set_width(options, width)
    call([check_handle(options, SvgOptions)]) do
      options_native = (options&.address || 0)
      width_native = check_number(width, 'width')
      check(Native::SVG_OPTIONS_SET_WIDTH.call(options_native, width_native))
      nil
    end
  end

  # Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
  # on a thread while the other is used, or freed.
  #
  # On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
  def self.target_copy(target)
    call([check_handle(target, Target)]) do |arena|
      target_native = (target&.address || 0)
      copy_native = arena.allocate(8)
      check(Native::TARGET_COPY.call(target_native, copy_native))
      Target.new(read_numbers(copy_native, 1, 8, 'J').first)
    end
  end

  # Makes the device a device configuration of qrace-control describes, from the text of its JSON or
  # YAML file. Qubits and couplings that are not calibrated are left out.
  #
  # On success `*target` is a handle to free with `qrace_target_free`; on failure it
  # is null.
  def self.target_from_device_config(text)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      target_native = arena.allocate(8)
      check(Native::TARGET_FROM_DEVICE_CONFIG.call(text_native, target_native))
      Target.new(read_numbers(target_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*coupling` the coupling at an index.
  def self.target_get_coupling(target, index)
    call([check_handle(target, Target)]) do |arena|
      target_native = (target&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      coupling_native = arena.allocate(16)
      check(Native::TARGET_GET_COUPLING.call(target_native, index_native, coupling_native))
      read_coupling(read_bytes(coupling_native, 16))
    end
  end

  # Writes to `*count` how many couplings the device has.
  def self.target_get_coupling_count(target)
    call([check_handle(target, Target)]) do |arena|
      target_native = (target&.address || 0)
      count_native = arena.allocate(8)
      check(Native::TARGET_GET_COUPLING_COUNT.call(target_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
  # are. The array is the target's, and valid until the target is freed. On a failure neither is
  # written.
  def self.target_get_qubits(target)
    call([check_handle(target, Target)]) do |arena|
      target_native = (target&.address || 0)
      qubits_native = arena.allocate(8)
      qubit_count_native = arena.allocate(8)
      check(Native::TARGET_GET_QUBITS.call(target_native, qubits_native, qubit_count_native))
      read_numbers(read_numbers(qubits_native, 1, 8, 'J').first, read_numbers(qubit_count_native, 1, 8, 'J').first, 8, 'J')
    end
  end

  # Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
  # has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
  #
  # On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
  def self.target_new(num_qubits, couplings, basis_gates)
    call([]) do |arena|
      num_qubits_native = check_range(num_qubits, 0, 0xFFFF_FFFF_FFFF_FFFF, 'num_qubits')
      couplings_native = arena.copy_structs(couplings) { |value| pack_coupling(value, arena) }
      coupling_count_native = get_length('coupling_count', couplings)
      basis_gates_native = arena.copy_numbers(basis_gates, 'J') { |value| arena.copy_text(value) }
      basis_gate_count_native = get_length('basis_gate_count', basis_gates)
      target_native = arena.allocate(8)
      check(Native::TARGET_NEW.call(num_qubits_native, couplings_native, coupling_count_native, basis_gates_native, basis_gate_count_native, target_native))
      Target.new(read_numbers(target_native, 1, 8, 'J').first)
    end
  end

  # Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
  # with the gates of the device only, on qubits it couples.
  #
  # `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
  # `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
  # `QRACE_INVALID_INPUT`.
  def self.transpile(circuit, target, options)
    call([check_handle(circuit, QuantumCircuit), check_handle(target, Target), check_handle(options, TranspileOptions)]) do |arena|
      circuit_native = (circuit&.address || 0)
      target_native = (target&.address || 0)
      options_native = (options&.address || 0)
      fitted_native = arena.allocate(8)
      check(Native::TRANSPILE.call(circuit_native, target_native, options_native, fitted_native))
      FittedCircuit.new(read_numbers(fitted_native, 1, 8, 'J').first)
    end
  end

  # Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
  # layout that is chosen, and a reset of the qubits it uses at its start.
  #
  # On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
  # is null.
  def self.transpile_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::TRANSPILE_OPTIONS_NEW.call(options_native))
      TranspileOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
  def self.transpile_options_set_initial_layout(options, qubits)
    call([check_handle(options, TranspileOptions)]) do |arena|
      options_native = (options&.address || 0)
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'qubits') }
      qubit_count_native = get_length('qubit_count', qubits)
      check(Native::TRANSPILE_OPTIONS_SET_INITIAL_LAYOUT.call(options_native, qubits_native, qubit_count_native))
      nil
    end
  end

  # Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
  # level.
  def self.transpile_options_set_optimization_level(options, level)
    call([check_handle(options, TranspileOptions)]) do
      options_native = (options&.address || 0)
      level_native = check_range(level, 0, 0xFF, 'level')
      check(Native::TRANSPILE_OPTIONS_SET_OPTIMIZATION_LEVEL.call(options_native, level_native))
      nil
    end
  end

  # Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
  # them as its last one left them.
  def self.transpile_options_set_should_reset_qubits(options, should_reset_qubits)
    call([check_handle(options, TranspileOptions)]) do
      options_native = (options&.address || 0)
      should_reset_qubits_native = (should_reset_qubits ? 1 : 0)
      check(Native::TRANSPILE_OPTIONS_SET_SHOULD_RESET_QUBITS.call(options_native, should_reset_qubits_native))
      nil
    end
  end
end
