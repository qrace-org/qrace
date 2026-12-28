# This code is part of rfqontrol-tuner.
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

module RfqontrolTuner
  # A value that a node found, and its standard `error`, or nil if the fit gives none.
  Fit = Data.define(:value, :error)

  # What a `node` measured, its `dataset`, and what it found in that: the `fits` of each qubit or coupler it calibrated,
  # each a Fit by its name, and in `failures` the Error of each it did not.
  NodeRun = Data.define(:node, :dataset, :fits, :failures)

  # Analyses a recorded dataset, in a folder, for one qubit or coupler, as `node` does, and gives each Fit by its name.
  # It needs no instrument.
  def self.analyse(node, folder, element)
    dataset = RfqontrolTunerLayer.dataset_read(folder.to_s)
    Runs.read_fits(RfqontrolTunerLayer.analyse(node, dataset, element))
  ensure
    dataset&.close
  end

  # Copies runs out of the library.
  module Runs # :nodoc:
    # Makes a NodeRun of a run, and frees that.
    def self.read(handle)
      outcomes = Array.new(RfqontrolTunerLayer.run_get_count(handle)) do |index|
        RfqontrolTunerLayer.run_get(handle, index)
      end
      calibrated, failed = outcomes.each_with_index.partition { |outcome, _| outcome.status == :ok }
      NodeRun.new(
        node: RfqontrolTunerLayer.run_get_node(handle),
        dataset: read_dataset(handle),
        fits: calibrated.to_h do |outcome, index|
          [outcome.element, read_fits(RfqontrolTunerLayer.run_get_fits(handle, index))]
        end,
        failures: failed.to_h { |outcome, _| [outcome.element, Error.new(outcome.status, outcome.message)] }
      )
    ensure
      handle.close
    end

    # Gives each Fit by its name, and frees the fits of the library.
    def self.read_fits(handle)
      found = Array.new(RfqontrolTunerLayer.fits_get_count(handle)) { |index| RfqontrolTunerLayer.fits_get(handle, index) }
      found.to_h { |fit| [fit.name, Fit.new(value: fit.value, error: fit.has_error ? fit.error : nil)] }
    ensure
      handle.close
    end

    def self.read_dataset(handle)
      dataset = RfqontrolTunerLayer.run_get_dataset(handle)
      Datasets.read(dataset)
    ensure
      dataset&.close
    end

    private_class_method :read_dataset
  end
  private_constant :Runs
end
