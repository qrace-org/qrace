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

require_relative 'utils/circuits'

class DrawingTest < Minitest::Test
  COUNTS = { '00' => 60, '11' => 40 }.freeze

  def test_a_circuit_is_drawn_as_text
    circuit = Circuits.make_bell_pair

    assert_includes circuit.draw, "q_0: ┤ H ├──■──┤M├───\n"
    assert_equal circuit.draw, circuit.to_s
  end

  def test_a_long_circuit_is_folded_or_not
    circuit = Qrace::QuantumCircuit.new(1)
    40.times { circuit.h(0) }

    assert_operator circuit.draw(fold: 40).lines(chomp: true).map(&:length).max, :<=, 40
    assert_equal 3, circuit.draw(:text, fold: -1).rstrip.lines.length
  end

  def test_a_circuit_is_drawn_as_svg_in_a_size_and_for_a_page
    circuit = Circuits.make_bell_pair

    svg = circuit.draw(:svg)

    assert_match(/\A<svg /, svg)
    refute_equal svg, circuit.draw(:svg, theme: :dark)
    assert_equal 2 * get_width(svg), get_width(circuit.draw(:svg, scale: 2))
  end

  def test_a_notebook_shows_a_circuit_as_svg
    circuit = Circuits.make_bell_pair

    assert_equal circuit.draw(:svg), circuit.to_svg
  end

  def test_a_circuit_is_drawn_as_latex_in_rows_of_as_many_columns_as_asked_for
    circuit = Circuits.make_bell_pair

    latex = circuit.draw(:latex)

    assert_includes latex, '\\documentclass'
    assert_equal latex, circuit.draw(:latex, fold: -1)
    assert_equal 2, circuit.draw(:latex, fold: 2).scan('\\begin{quantikz}').length
  end

  def test_counts_are_drawn_as_svg
    svg = Qrace.draw_histogram_svg(COUNTS)
    dark = Qrace.draw_histogram_svg(COUNTS, scale: 2, theme: :dark)

    assert_match(/\A<svg /, svg)
    assert_equal 2 * get_width(svg), get_width(dark)
  end

  def test_runs_are_drawn_side_by_side
    noisy = { '00' => 50, '01' => 20, '11' => 30 }

    svg = Qrace.draw_histogram_of_runs_svg({ ideal: COUNTS, noisy: noisy }, should_show_probabilities: true)

    assert_includes svg, '<title>noisy, 01: 0.200</title>'
    assert_raises(Qrace::Error) { Qrace.draw_histogram_of_runs_svg({}) }
  end

  private

  def get_width(svg) = Float(svg[/width="([0-9.]+)"/, 1])
end
