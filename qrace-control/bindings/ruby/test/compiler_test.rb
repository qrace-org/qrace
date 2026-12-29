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

require 'json'
require 'tempfile'
require 'utils/two_qubits'

class CompilerTest < Minitest::Test
  def test_a_program_is_compiled_for_each_cluster_it_runs_on
    compiled = Qrace::Control.compile(TwoQubits::ONE, device: TwoQubits::DEVICE, hardware: TwoQubits::HARDWARE)

    assert_equal ['cluster'], compiled.clusters.keys
    assert_empty compiled.generic
  end

  def test_a_document_is_read_the_same_from_a_file_and_from_a_text
    device = TwoQubits::DEVICE.to_json
    hardware = TwoQubits::HARDWARE.to_json

    assert_equal device, Qrace::Control::DeviceConfig.from_json(device).to_json
    assert_equal hardware, Qrace::Control::HardwareConfig.from_yaml(hardware).to_json
    assert_equal JSON.parse(device), JSON.parse(JSON.generate(TwoQubits::DEVICE))
    assert_raises(ArgumentError) { Qrace::Control::DeviceConfig.from_file('device.txt') }
    assert_raises(Errno::ENOENT) { Qrace::Control::DeviceConfig.from_file('missing.json') }
  end

  def test_a_file_with_a_zero_byte_is_refused_and_not_read_up_to_it
    chip = Qrace::Control::Chip.from_file(TwoQubits.get_path('chip.toml'))

    write_file("#{chip.to_json}\0garbage", '.json') do |path|
      assert_raises(ArgumentError) { Qrace::Control::Chip.from_file(path) }
    end
  end

  def test_a_file_with_a_byte_order_mark_is_read_without_it
    write_file("\uFEFF#{TwoQubits::DEVICE.to_json}", '.JSON') do |path|
      assert_equal TwoQubits::DEVICE.to_json, Qrace::Control::DeviceConfig.from_file(path).to_json
    end
  end

  def test_instructions_are_read_back_from_the_json_they_are_written_as
    json = TwoQubits.compile(TwoQubits::ONE).to_json

    assert_equal json, Qrace::Control::ClusterInstructions.from_json(json).to_json
  end

  def test_an_input_is_a_number_a_truth_value_or_an_array
    expected = compile_with_input('int value', 'value * 100ns', 3)
    table = [[7.0, 1], [2, 7.0]]

    assert_equal expected, compile_with_input('float value', 'value * 100ns', 3)
    assert_equal expected, compile_with_input('float value', 'value * 200ns', 1.5)
    assert_equal expected, compile_with_input('float value', 'value * 200ns', 3r / 2)
    assert_equal expected, compile_with_input('duration value', 'value', 3e-7)
    assert_equal expected, compile_with_input('bool value', '(1 + 2 * int(value)) * 100ns', true)
    assert_equal expected, compile_with_input('array[int, 2] value', '(value[0] + value[1]) * 100ns', [1, 2])
    assert_equal expected,
                 compile_with_input('array[float, 2, 2] value', '(value[0, 1] + value[1, 0]) * 100ns', table)
  end

  def test_an_array_that_is_no_input_is_refused
    [[[1, 2], [3]], [1, true], 'text', nil, 1i].each do |value|
      assert_raises(ArgumentError, value.inspect) do
        compile_with_input('array[int, 2] value', 'value[0] * 1ns', value)
      end
    end
  end

  def test_an_included_file_is_given_as_its_text
    included = TwoQubits.compile(
      'include "mine.inc"; qubit q; flip q; bit c = measure q;',
      includes: { 'mine.inc' => 'include "stdgates.inc"; gate flip a { x a; }' }
    )

    written = TwoQubits.compile('include "stdgates.inc"; qubit q; x q; bit c = measure q;')
    assert_equal written.to_json, included.to_json
  end

  def test_a_program_is_read_as_utf_8_whatever_ruby_takes_it_for
    program = '// a µs' + "\nqubit q; bit c = measure q;"

    [Encoding::US_ASCII, Encoding::BINARY, Encoding::UTF_8].each do |encoding|
      assert_equal TwoQubits.compile(program).to_json, TwoQubits.compile(program.dup.force_encoding(encoding)).to_json
    end
    assert_equal TwoQubits.compile(program).to_json, TwoQubits.compile(program.encode('UTF-16LE')).to_json
    assert_raises(Qrace::Control::Error) { TwoQubits.compile("// \xFF".b) }
  end

  def test_dt_is_as_long_as_it_is_told_to_be
    in_steps = TwoQubits.compile('qubit q; delay[100dt] q; bit c = measure q;', time_step: 4e-9)

    in_time = TwoQubits.compile('qubit q; delay[400ns] q; bit c = measure q;')
    assert_equal in_time.to_json, in_steps.to_json
  end

  def test_a_mistake_in_a_program_is_an_error_with_where_it_is
    error = assert_raises(Qrace::Control::Error) { TwoQubits.compile("qubit q;\n\n  ¤") }

    assert_equal [:invalid_input, 3, 3], [error.kind, error.line, error.column]
  end

  def test_what_cannot_be_used_is_refused
    error = assert_raises(Qrace::Control::Error) { TwoQubits.compile(TwoQubits::ONE, max_operations: 1) }

    assert_equal :unsupported, error.kind
    assert_raises(RangeError) { TwoQubits.compile(TwoQubits::ONE, max_operations: -1) }
    assert_raises(RangeError) { TwoQubits.compile(TwoQubits::ONE, repetitions: -1) }
    assert_raises(RangeError) { TwoQubits.compile(TwoQubits::ONE, repetitions: 0x1_0000_0000) }
    assert_raises(TypeError) { TwoQubits.compile(TwoQubits::ONE, repetitions: 1.5) }
    assert_raises(ArgumentError) { TwoQubits.compile("qubit q;\0") }
    assert_raises(TypeError) { TwoQubits.compile(nil.to_a) }
  end

  def test_threads_that_compile_at_one_time_each_get_their_own_answer
    answers = Array.new(8) do |index|
      Thread.new do
        TwoQubits.compile("#{"\n" * index}qubit q; #{index.even? ? '' : '¤'} bit c = measure q;").to_json
      rescue Qrace::Control::Error => e
        e.line
      end
    end.map(&:value)

    assert_equal 1, answers.values_at(0, 2, 4, 6).uniq.length
    assert_equal [2, 4, 6, 8], answers.values_at(1, 3, 5, 7)
  end

  private

  # Compiles a program that declares one input and waits for as long as it says.
  def compile_with_input(declaration, delay, value)
    program = "input #{declaration}; qubit q; delay[#{delay}] q; bit c = measure q;"
    TwoQubits.compile(program, inputs: { value: value }).to_json
  end

  # Writes a file for a test, and removes it once the block is done with it.
  def write_file(text, extension)
    Tempfile.create(['document', extension]) do |file|
      file.write(text)
      file.close
      yield file.path
    end
  end
end
