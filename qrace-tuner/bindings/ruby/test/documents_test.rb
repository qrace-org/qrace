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

require 'utils/two_transmons'

# The files a session is opened with, recorded datasets, and what is refused of them.
class DocumentsTest < Minitest::Test
  include Qrace::Tuner

  def test_each_configuration_reads_its_file_and_what_it_writes
    {
      DeviceConfig => 'device_config.toml',
      NodeConfig => 'node_config.toml',
      HardwareConfig => 'hardware.json',
      SpiConfig => 'spi_config.toml',
      Limits => 'limits.toml',
    }.each do |kind, file|
      written = kind.from_file(file).to_json

      assert_equal written, kind.from_json(written).to_json
    end
  end

  def test_a_configuration_is_given_as_a_hash
    config = SpiConfig.from_file('spi_config.toml').to_h

    assert_equal 'dac1', config['q06_q07']['dac_name']
  end

  def test_a_configuration_with_a_mistake_is_refused_saying_what_it_is
    error = assert_raises(Error) { DeviceConfig.from_toml("[device]\nnme = 'chip'") }

    assert_equal :invalid_input, error.kind
    assert_includes error.message, 'nme'
  end

  def test_a_file_that_is_missing_or_says_no_format_is_refused
    assert_raises(Errno::ENOENT) { DeviceConfig.from_file('missing.toml') }
    assert_raises(ArgumentError) { DeviceConfig.from_file('device_config.txt') }
  end

  def test_a_recorded_dataset_is_read_and_analysed
    dataset = Qrace::Tuner.read_dataset(TwoTransmons::RECORDED)

    refute_empty dataset.variables
    dataset.variables.each_value { |variable| assert_equal variable.shape.reduce(1, :*), variable.values.length }
    assert_kind_of Hash, dataset.attributes
    fits = Qrace::Tuner.analyse('resonator_spectroscopy', TwoTransmons::RECORDED, 'q06')
    assert_operator fits['frequency'].value, :>, 6e9
  end

  def test_a_dataset_that_is_not_there_is_refused
    error = assert_raises(Error) { Qrace::Tuner.read_dataset('missing') }

    assert_equal :io, error.kind
  end
end
