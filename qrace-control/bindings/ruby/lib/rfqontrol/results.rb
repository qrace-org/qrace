# This code is part of rfqontrol.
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

module Rfqontrol
  # What one acquisition measured: the `protocol` it was made with, as `:thresholded_iq_integration`; the `bin_mode`,
  # what repeating the program did to it, as `:append`; the `repetitions` its values hold, 1 if they were averaged into
  # one; and the `values`, of one of the classes below. A value nothing was acquired for is NaN.
  AcquisitionResult = Data.define(:protocol, :bin_mode, :repetitions, :values)

  # A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.
  Thresholded = Data.define(:bits)

  # Points of the IQ plane, each a Complex of its I and its Q.
  IqPoints = Data.define(:points)

  # Counts of triggers.
  TriggerCounts = Data.define(:counts)

  # How many repetitions had each count of triggers there was, by the count.
  TriggerDistribution = Data.define(:occurrences)

  # Times of triggers, in nanoseconds.
  TriggerTimes = Data.define(:times)

  # For each window, the times of its triggers, in nanoseconds.
  TimeTraces = Data.define(:windows)

  # Copies the results of a run out of the library.
  module Results # :nodoc:
    # Gives each AcquisitionResult by its label.
    def self.read_all(results)
      read = Array.new(RfqontrolLayer.results_get_count(results)) { |index| RfqontrolLayer.results_get(results, index) }
      read.to_h { |result| [result.label, read(result)] }
    end

    # Makes an AcquisitionResult of what the library has for one.
    def self.read(result)
      AcquisitionResult.new(
        protocol: result.protocol,
        bin_mode: result.bin_mode,
        repetitions: result.repetitions,
        values: read_values(result)
      )
    end

    # Gives the values of a result as the class of their kind.
    def self.read_values(result)
      case result.kind
      when :thresholded then Thresholded.new(result.values)
      when :iq then IqPoints.new(result.values.zip(result.imaginary).map { |i, q| Complex(i, q) })
      when :counts then TriggerCounts.new(result.values)
      when :distribution then TriggerDistribution.new(result.counts.zip(result.occurrences).to_h)
      when :times then TriggerTimes.new(result.values)
      when :time_traces then TimeTraces.new(cut_traces(result.values, result.trace_ends))
      end
    end

    # Cuts the times of all windows, which are one after the other, where each window ends.
    def self.cut_traces(times, ends)
      [0, *ends].each_cons(2).map { |start, stop| times[start...stop] }
    end

    private_class_method :read_values, :cut_traces
  end
  private_constant :Results
end
