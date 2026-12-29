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


require 'utils/two_qubits'

# The outputs of a program and the bits of a register, mirroring the tests of the Python package.
class OutputsTest < Minitest::Test
  PROGRAM = <<~QASM
    include "stdgates.inc";
    qubit q;
    reset q;
    x q;
    bit c;
    c = measure q;
    output int[8] sign; sign = 1 - 2 * int(c);
    output float half; half = 0.5 * float(int(c));
    output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
    output bit copy; copy = c;
  QASM

  def test_the_outputs_are_worked_out_from_the_bits_of_each_shot
    results = TwoQubits.run(PROGRAM, 5)
    bits = results['c'].values.bits.map(&:to_i)

    outputs = Qrace::Control.compute_outputs(PROGRAM, results, 5)

    sign = outputs.fetch('sign')
    assert_equal [:int, 8, []], [sign.kind, sign.width, sign.shape]
    assert_equal bits.map { |bit| 1 - (2 * bit) }, sign.values
    assert_equal bits.map { |bit| 0.5 * bit }, outputs['half'].values
    assert_equal [2], outputs['pair'].shape
    assert_equal bits.flat_map { |bit| [bit, 2] }, outputs['pair'].values
    assert_equal bits.map { |bit| bit == 1 }, outputs['copy'].values
    error = assert_raises(Qrace::Control::Error) { Qrace::Control.compute_outputs(PROGRAM, {}, 5) }
    assert_equal :invalid_input, error.kind
  end

  def test_the_bits_of_a_register_are_joined_into_a_number_a_shot
    results = { 'c[0]' => make_bits([1, 0, 1]), 'c[1]' => make_bits([0, 0, 1]) }

    assert_equal [1, 0, 3], Qrace::Control.join_bits(results, 'c')
    assert_raises(Qrace::Control::Error) { Qrace::Control.join_bits(results, 'd') }
    assert_raises(TypeError) { Qrace::Control.join_bits({ 'c' => {} }, 'c') }
  end

  private

  def make_bits(bits)
    Qrace::Control::AcquisitionResult.new(
      protocol: :thresholded_iq_integration, bin_mode: :append, repetitions: bits.length,
      values: Qrace::Control::Thresholded.new(bits)
    )
  end
end
