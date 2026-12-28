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

require 'json'

require_relative 'utils/circuits'
require_relative 'utils/files'

# Every case that all languages share comes to what is expected of it.
class CasesTest < Minitest::Test
  # How far apart two numbers may be that are the same, as their last digits differ between processors.
  TOLERANCE = 1e-9
  FOLDER = 'bindings/cases'
  EXPECTED = JSON.parse(Files.read("#{FOLDER}/expected.json"))

  CASES = JSON.parse(Files.read("#{FOLDER}/cases.json"))

  CASES.each do |test_case|
    name = test_case.fetch('name')
    define_method("test_#{name}") { assert_same_values(EXPECTED.fetch(name), get_outcome_or_error(test_case), name) }
  end

  def test_every_expectation_is_of_a_case
    assert_equal(EXPECTED.keys.sort, CASES.map { |test_case| test_case['name'] }.sort)
  end

  private

  # Checks that two values are the same, but for the last digits of their numbers.
  def assert_same_values(expected, actual, place)
    case expected
    when Hash
      assert_equal expected.keys.sort, actual.keys.sort, place
      expected.each { |key, value| assert_same_values(value, actual[key], "#{place}, #{key}") }
    when Array
      assert_equal expected.length, actual.length, place
      expected.each_with_index { |value, index| assert_same_values(value, actual[index], "#{place}, #{index}") }
    when Numeric then assert_in_delta(expected, actual, TOLERANCE, place)
    when nil then assert_nil(actual, place)
    else assert_equal(expected, actual, place)
    end
  end

  def get_outcome_or_error(test_case)
    get_outcome(test_case)
  rescue Alqontrol::Error => e
    kind = e.kind.to_s.tr('_', ' ')
    { 'error' => { 'kind' => kind, 'line' => e.line || 0, 'column' => e.column || 0, 'message' => e.message } }
  end

  # Gives all that is known of a case, by name.
  def get_outcome(test_case)
    return describe_counts(test_case['counts'].to_h, test_case) if test_case['counts']

    unassigned = make_circuit(test_case)
    circuit = unassigned.assign_parameters(test_case.fetch('values', {}))
    outcome = write_programs(test_case)
    outcome.merge!(describe_search(test_case['search'])) if test_case['search']
    if test_case['calls_on_copy']
      outcome['qasm_of_copy'] = make_calls(unassigned.copy, test_case['calls_on_copy']).to_qasm
    end
    outcome['combinations'] = combine_all(unassigned, test_case['combinations']) if test_case['combinations']
    outcome.merge!(describe_circuit(unassigned))
    outcome['gradient'] = get_gradient(unassigned, test_case) if test_case['has_gradient']
    outcome.merge!(draw_circuit(circuit, test_case), measure_size(circuit))
    outcome.merge!(run_circuit(circuit, test_case)) if test_case['run']
    outcome.merge!(describe_state(circuit, test_case)) if test_case['has_state']
    if test_case['has_expectation_value']
      outcome['expectation_value'] = Alqontrol.get_expectation_value(circuit, make_observable(test_case))
    end
    if test_case['measured']
      outcome['counts_of_shots'] = Alqontrol.get_counts_of_shots(circuit, test_case['measured']).to_a
    end
    outcome['fitted'] = fit_circuit(circuit, test_case) if test_case['fit']
    outcome
  end

  # Writes the program of the case, formatted and as OpenQASM 3, if it is asked for so.
  def write_programs(test_case)
    outcome = {}
    outcome['formatted'] = Alqontrol.format_qasm(test_case['qasm']) if test_case['is_formatted']
    outcome['converted'] = Alqontrol.convert_qasm2(test_case['qasm']) if test_case['is_converted']
    outcome
  end

  def describe_search(search)
    steps = Alqontrol.optimal_num_iterations(search['num_solutions'], search['num_qubits'])
    { 'optimal_num_iterations' => steps }
  end

  def make_circuit(test_case) = make_calls(start_circuit(test_case), test_case.fetch('calls', []))

  def start_circuit(test_case)
    if test_case['qasm']
      Alqontrol::QuantumCircuit.from_qasm(test_case['qasm'])
    elsif test_case['qasm_file']
      Alqontrol::QuantumCircuit.from_qasm_file(Files.get_path("#{FOLDER}/#{test_case['qasm_file']}"))
    elsif test_case['algorithm']
      make_algorithm(test_case['algorithm'])
    else
      size = test_case.fetch('circuit')
      Alqontrol::QuantumCircuit.new(size.fetch('qubits', 0), size.fetch('clbits', 0))
    end
  end

  def make_algorithm(algorithm)
    name = algorithm.fetch('name').to_sym
    case name
    when :qft then Alqontrol.qft(algorithm['num_qubits'])
    when :adder, :multiplier then Alqontrol.public_send(name, algorithm['num_qubits'])
    when :phase_estimation
      Alqontrol.phase_estimation(algorithm['num_qubits'], read_circuit(algorithm['unitary']))
    when :grover_oracle then Alqontrol.grover_oracle(algorithm['marked_states'])
    when :grover_operator
      start = algorithm['state_preparation']
      Alqontrol.grover_operator(read_circuit(algorithm['oracle']), start && read_circuit(start))
    when :real_amplitudes, :efficient_su2
      layers = [algorithm['entanglement']&.to_sym, algorithm['reps']].compact
      Alqontrol.public_send(name, algorithm['num_qubits'], *layers)
    when :qaoa_ansatz
      cost = Alqontrol::SparsePauliOp.from_list(algorithm['cost_operator'])
      Alqontrol.qaoa_ansatz(cost, *algorithm['reps'])
    when :prepare_state
      Alqontrol.prepare_state(algorithm['amplitudes'].map { |real, imaginary| Complex(real, imaginary) })
    else flunk "there is no ready-made circuit '#{name}'"
    end
  end

  def read_circuit(qasm) = Alqontrol::QuantumCircuit.from_qasm(qasm)

  def make_calls(circuit, calls)
    calls.each { |call| make_call(circuit, call) }
    circuit
  end

  def make_call(circuit, call)
    method = call.fetch('method')
    params, qubits, clbits = call.values_at('params', 'qubits', 'clbits').map(&:to_a)
    case method
    when 'add_quantum_register', 'add_classical_register' then circuit.public_send(method, call['size'], call['name'])
    when 'measure' then circuit.measure(qubits, clbits)
    when 'delay' then circuit.delay(params.first, qubits, call['unit'])
    when 'append' then circuit.append(call['name'], params, qubits)
    else circuit.public_send(method, *params, *qubits)
    end
  end

  def combine_all(circuit, combinations) = combinations.map { |combination| combine(circuit, combination).to_qasm }

  def combine(circuit, combination)
    case combination['method']
    when 'compose'
      other = read_circuit(combination['qasm'])
      circuit.compose(other, combination.fetch('qubits', []), combination.fetch('clbits', []))
    when 'inverse' then circuit.inverse
    when 'control' then circuit.control(combination['num_ctrl_qubits'])
    when 'power' then circuit.power(combination['exponent'])
    else flunk "no circuit is made of others by '#{combination['method']}'"
    end
  end

  def describe_circuit(circuit)
    {
      'qasm' => circuit.to_qasm,
      'num_qubits' => circuit.num_qubits,
      'num_clbits' => circuit.num_clbits,
      'qregs' => circuit.qregs.map { |register| [register.name, register.size] },
      'cregs' => circuit.cregs.map { |register| [register.name, register.size] },
      'parameters' => circuit.parameters,
    }
  end

  def get_gradient(circuit, test_case)
    Alqontrol.get_gradient(circuit, test_case['values'], make_observable(test_case))
  end

  def make_observable(test_case) = Alqontrol::SparsePauliOp.from_list(test_case['observable'])

  def draw_circuit(circuit, test_case)
    {
      'text' => circuit.draw,
      'svg' => circuit.draw(:svg),
      'latex' => circuit.draw(:latex),
      'drawings' => test_case.fetch('drawings', []).map do |drawing|
        circuit.draw(drawing['output'], **get_options(drawing.except('output')))
      end,
    }
  end

  # Gives the options of a drawing as keywords, with its theme as a symbol.
  def get_options(options)
    options = options.transform_keys(&:to_sym)
    options[:theme] = options[:theme].to_sym if options[:theme]
    options
  end

  def measure_size(circuit)
    { 'depth' => circuit.depth, 'size' => circuit.size, 'count_ops' => circuit.count_ops.to_a }
  end

  def run_circuit(circuit, test_case)
    options = JSON.parse(test_case['run'].to_json, symbolize_names: true)
    result = Alqontrol.simulate(circuit, **options)
    { 'shots' => result.shots, 'seed' => result.seed, **describe_counts(result.get_counts, test_case) }
  end

  def describe_counts(counts, test_case)
    histogram = Alqontrol.draw_histogram_svg(counts, **get_options(test_case.fetch('histogram', {})))
    outcome = { 'counts' => counts.to_a, 'histogram' => histogram }
    if test_case['observable']
      observable = make_observable(test_case)
      outcome.merge!(describe_observable(observable))
      outcome['expectation_value_of_counts'] = Alqontrol.get_expectation_value_of_counts(counts, observable)
    end
    outcome
  end

  def describe_observable(observable)
    { 'observable' => observable.to_list, 'num_qubits_of_observable' => observable.num_qubits }
  end

  def describe_state(circuit, test_case)
    state = Alqontrol.get_statevector(circuit)
    outcome = {
      'amplitudes' => state.amplitudes.map(&:rectangular),
      'probabilities' => state.probabilities,
      'probabilities_dict' => state.probabilities_dict.to_a,
    }
    if test_case['observable']
      observable = make_observable(test_case)
      outcome.merge!(describe_observable(observable))
      outcome['expectation_value_of_state'] = state.expectation_value(observable)
    end
    outcome
  end

  # Gives what a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ between
  # processors.
  def fit_circuit(circuit, test_case)
    fit = test_case['fit']
    target = make_target(fit)
    options = fit.slice('optimization_level', 'initial_layout', 'should_reset_qubits').transform_keys(&:to_sym)
    fitted = Alqontrol.transpile(circuit, target, **options)
    outcome = {
      'qubits' => target.qubits,
      'coupling_map' => target.coupling_map,
      'initial_layout' => fitted.initial_layout,
      'final_layout' => fitted.final_layout,
      **measure_size(fitted.circuit),
    }
    outcome.merge!(run_circuit(fitted.circuit, test_case)) if test_case['run']
    outcome
  end

  def make_target(fit)
    return Alqontrol::Target.from_device_config(Files.read("#{FOLDER}/#{fit['device_config']}")) if fit['device_config']

    Alqontrol::Target.new(fit['num_qubits'], fit['coupling_map'], fit['basis_gates'])
  end
end
