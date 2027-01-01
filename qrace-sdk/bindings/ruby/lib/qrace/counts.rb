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

module Qrace
  # Counts what the bits of a circuit were at the end of each shot, where a device ran it. The circuit is the one that
  # ran, as `transpile` gave it.
  #
  # `measured` has what each bit was measured as, by its name, `c[0]`: a 0 or a 1 for every measurement into it, shot by
  # shot, as qrace-control gives it.
  def self.get_counts_of_shots(circuit, measured)
    bits = QraceLayer.measured_bits_new
    measured.each { |name, values| QraceLayer.measured_bits_set(bits, name.to_s, values.to_a) }
    Counts.read(QraceLayer.get_counts_of_shots(circuit.handle, bits))
  end

  # Gives the mean of an observable over the shots that were counted. The observable is of `I` and `Z` only: a count
  # says nothing of an X or a Y.
  def self.get_expectation_value_of_counts(counts, observable)
    QraceLayer.get_expectation_value_of_counts(Counts.write(counts), observable.handle)
  end

  # Draws counts as the text of an SVG chart: a bar for each key, as high as its count. `scale` is how many times its
  # own size it is shown at, and `theme` is `:light` or `:dark`. If it `should_show_probabilities`, a bar is as high as
  # the part of the shots that had its key.
  def self.draw_histogram_svg(counts, **options)
    QraceLayer.draw_histogram_svg(Counts.write(counts), Counts.make_histogram_options(**options))
  end

  # Draws the counts of 1 to 4 runs as one such chart, to compare them: each key has a bar of each run. `runs` is a Hash
  # of the counts of each run by its name. The options are those of `draw_histogram_svg`.
  def self.draw_histogram_of_runs_svg(runs, **options)
    named = QraceLayer.histogram_runs_new
    runs.each { |name, counts| QraceLayer.histogram_runs_add(named, name.to_s, Counts.write(counts)) }
    QraceLayer.draw_histogram_of_runs_svg(named, Counts.make_histogram_options(**options))
  end

  # Copies counts, which are a Hash in Ruby, out of the library and into it.
  module Counts # :nodoc:
    # Makes a Hash of counts, in the order of their keys, and frees what the library has for them.
    def self.read(handle)
      count = QraceLayer.counts_get_count(handle)
      Array.new(count) { |index| QraceLayer.counts_get(handle, index).to_a }.to_h
    ensure
      handle.close
    end

    # Makes the options of a histogram. One that is left out is the library's.
    def self.make_histogram_options(scale: nil, theme: nil, should_show_probabilities: false)
      options = QraceLayer.histogram_options_new
      QraceLayer.histogram_options_set_scale(options, scale) unless scale.nil?
      QraceLayer.histogram_options_set_theme(options, theme) unless theme.nil?
      QraceLayer.histogram_options_set_should_show_probabilities(options, should_show_probabilities)
      options
    end

    # Makes what the library has for counts.
    def self.write(counts) = QraceLayer.counts_from_list(counts.keys, counts.values)
  end
  private_constant :Counts
end
