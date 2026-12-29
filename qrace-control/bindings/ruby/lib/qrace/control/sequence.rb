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

module Qrace::Control
  # Samples from -1 to 1 that a sequence plays or weighs by, and the number its program knows them by.
  Waveform = Data.define(:data, :index) do
    def initialize(data:, index: nil) = super
  end

  # Room for `num_bins` results of an acquisition, and the number its program knows it by.
  AcquisitionSpec = Data.define(:num_bins, :index) do
    def initialize(num_bins:, index: nil) = super
  end

  # What one sequencer runs: a Q1ASM `program`, and by name the `waveforms` it plays, the `weights` it integrates with
  # and the `acquisitions` it makes. It is checked when it is uploaded.
  Sequence = Data.define(:program, :waveforms, :weights, :acquisitions) do
    def initialize(program:, waveforms: {}, weights: {}, acquisitions: {}) = super

    # Reads a sequence file of JSON, as `qblox-instruments` takes one.
    def self.from_file(path) = from_json(File.read(path, encoding: 'BOM|UTF-8'))

    def self.from_json(text)
      # The library reads it first, as it refuses what JSON.parse would drop or merge without a word.
      QraceControlLayer.sequence_read(text, :json).close
      fields = JSON.parse(text, symbolize_names: true)
      %i[waveforms weights].each do |key|
        fields[key] = fields.fetch(key, {}).to_h { |name, value| [name.to_s, Waveform.new(**value)] }
      end
      fields[:acquisitions] = fields.fetch(:acquisitions, {}).to_h do |name, value|
        [name.to_s, AcquisitionSpec.new(**value)]
      end
      new(**fields)
    end

    # Copies the sequence into the library.
    def make_handle # :nodoc:
      QraceControlLayer.sequence_new(
        program, make_waveforms(waveforms), make_waveforms(weights),
        acquisitions.map do |name, spec|
          QraceControlLayer::AcquisitionSpec.new(name: name.to_s, num_bins: spec.num_bins, index: spec.index)
        end
      )
    end

    private

    def make_waveforms(named)
      named.map do |name, waveform|
        QraceControlLayer::Waveform.new(name: name.to_s, data: waveform.data, index: waveform.index)
      end
    end
  end
end
