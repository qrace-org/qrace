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

# What the package makes of the values of the library, for those that no program here measures.
class ResultsTest < Minitest::Test
  def test_times_of_all_windows_are_cut_where_each_window_ends
    values = read(kind: :time_traces, values: [1.0, 2.0, 3.0], trace_ends: [2, 2, 3])

    assert_equal Qrace::Control::TimeTraces.new([[1.0, 2.0], [], [3.0]]), values
  end

  def test_counts_and_times_are_as_the_library_gives_them
    assert_equal Qrace::Control::TriggerCounts.new([3.0, 4.0]), read(kind: :counts, values: [3.0, 4.0])
    assert_equal Qrace::Control::TriggerTimes.new([1.5]), read(kind: :times, values: [1.5])
    assert_equal Qrace::Control::TriggerDistribution.new({ 0 => 7, 2 => 1 }),
                 read(kind: :distribution, counts: [0, 2], occurrences: [7, 1])
  end

  private

  # Gives the values of a result that the library has with these fields.
  def read(**fields)
    result = QraceControlLayer::AcquisitionResult.new(**fields)
    # The module is private to the package.
    Qrace::Control.module_eval { const_get(:Results) }.read(result).values
  end
end
