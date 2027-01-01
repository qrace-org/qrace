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
  # A sequencer's `status`, `:okay`, `:warning` or `:error`; its `state`, `:idle`, `:armed`, `:running`,
  # `:q1_stopped` or `:stopped`; its `exit_code`; the flags it has raised; and its `log`.
  SequencerStatus = Data.define(:status, :state, :exit_code, :info_flags, :warn_flags, :err_flags, :log)

  # What a sequencer acquired under one name: the `index` its program knows it by, and the `acquisition`.
  Acquisition = Data.define(:index, :acquisition)
  AcquisitionData = Data.define(:scope, :bins)
  # The raw input of both paths.
  Scope = Data.define(:path0, :path1)
  ScopePath = Data.define(:data, :is_out_of_range, :avg_cnt)
  # A value for each bin. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
  Bins = Data.define(:integration, :threshold, :avg_cnt)
  Integration = Data.define(:path0, :path1)

  # What the sequencers of a cluster do one by one, and the settings of its modules.
  class Cluster
    # Raises the errors the cluster has queued, if it has any.
    def check_error_queue = in_turn { QraceControlLayer.qblox_check_error_queue(@handle) }

    # Replaces the Sequence of a sequencer.
    def upload_sequence(slot, sequencer, sequence)
      handle = sequence.make_handle
      in_turn { QraceControlLayer.qblox_upload_sequence(@handle, slot, sequencer, handle) }
    ensure
      handle&.close
    end

    def arm_sequencer(slot, sequencer)
      in_turn { QraceControlLayer.qblox_arm_sequencer(@handle, slot, sequencer) }
    end

    def start_sequencer(slot, sequencer)
      in_turn { QraceControlLayer.qblox_start_sequencer(@handle, slot, sequencer) }
    end

    def stop_sequencer(slot, sequencer)
      in_turn { QraceControlLayer.qblox_stop_sequencer(@handle, slot, sequencer) }
    end

    def start_all_sequencers = in_turn { QraceControlLayer.qblox_start_all_sequencers(@handle) }

    def stop_all_sequencers = in_turn { QraceControlLayer.qblox_stop_all_sequencers(@handle) }

    # Arms the sequencers of instructions the cluster is prepared for.
    def arm(instructions) = in_turn { QraceControlLayer.qblox_arm(@handle, instructions.handle) }

    def get_sequencer_status(slot, sequencer)
      read_status(in_turn { QraceControlLayer.qblox_get_sequencer_status(@handle, slot, sequencer) })
    end

    # Waits until a sequencer no longer runs, and gives its SequencerStatus.
    def wait_for_sequencer(slot, sequencer, timeout: DEFAULT_TIMEOUT)
      milliseconds = Cluster.get_milliseconds(timeout)
      read_status(wait_in_turn { QraceControlLayer.qblox_wait_for_sequencer(@handle, slot, sequencer, milliseconds) })
    end

    # Gives each Acquisition a sequencer made, by its name.
    def get_acquisitions(slot, sequencer)
      found = in_turn { QraceControlLayer.qblox_get_acquisitions(@handle, slot, sequencer) }
      Array.new(QraceControlLayer.acquisitions_get_count(found)) do |index|
        item = QraceControlLayer.acquisitions_get(found, index)
        [item.name, read_acquisition(item)]
      end.to_h
    ensure
      found&.close
    end

    def delete_acquisition_data(slot, sequencer)
      in_turn { QraceControlLayer.qblox_delete_acquisition_data(@handle, slot, sequencer) }
    end

    # Moves what the scope recorded into the acquisition `name` of a sequencer.
    def store_scope_acquisition(slot, sequencer, name)
      in_turn { QraceControlLayer.qblox_store_scope_acquisition(@handle, slot, sequencer, name) }
    end

    # Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
    def set_reference_source(is_internal)
      in_turn { QraceControlLayer.qblox_set_reference_source(@handle, is_internal) }
    end

    # Sets a setting of a module that is one number, such as `:output_attenuation` or `:lo_frequency`. The index says
    # which output, input or oscillator of the module.
    def set_module_parameter(slot, parameter, index, value)
      in_turn { QraceControlLayer.qblox_set_module_parameter(@handle, slot, parameter, index, value) }
    end

    def get_module_parameter(slot, parameter, index)
      in_turn { QraceControlLayer.qblox_get_module_parameter(@handle, slot, parameter, index) }
    end

    # Gives the configuration of a sequencer, as the cluster keeps it, in Hashes and Arrays.
    def get_sequencer_config(slot, sequencer)
      JSON.parse(in_turn { QraceControlLayer.qblox_get_sequencer_config(@handle, slot, sequencer) })
    end

    # Sets some values of a sequencer's configuration, each by its JSON pointer, as
    # `{ '/awg/0/nco/freq_hz' => 50e6 }`.
    def update_sequencer_config(slot, sequencer, changes)
      json = write_changes(changes)
      in_turn { QraceControlLayer.qblox_update_sequencer_config(@handle, slot, sequencer, json) }
    end

    def get_scope_config(slot)
      JSON.parse(in_turn { QraceControlLayer.qblox_get_scope_config(@handle, slot) })
    end

    def update_scope_config(slot, changes)
      json = write_changes(changes)
      in_turn { QraceControlLayer.qblox_update_scope_config(@handle, slot, json) }
    end

    def get_io_channel_config(slot, channel)
      JSON.parse(in_turn { QraceControlLayer.qblox_get_io_channel_config(@handle, slot, channel) })
    end

    def update_io_channel_config(slot, channel, changes)
      json = write_changes(changes)
      in_turn { QraceControlLayer.qblox_update_io_channel_config(@handle, slot, channel, json) }
    end

    def get_io_channel_scope_data(slot, channel)
      JSON.parse(in_turn { QraceControlLayer.qblox_get_io_channel_scope_data(@handle, slot, channel) })
    end

    # Gives the outputs each path of a sequencer is connected to, as `[[0], [1]]`.
    def get_channel_map(slot, sequencer)
      read_channel_map(in_turn { QraceControlLayer.qblox_get_channel_map(@handle, slot, sequencer) })
    end

    # Connects the paths of a sequencer to outputs of its module; `[[], []]` disconnects it.
    def set_channel_map(slot, sequencer, channel_map)
      map = make_channel_map(channel_map)
      in_turn { QraceControlLayer.qblox_set_channel_map(@handle, slot, sequencer, map) }
    end

    def get_acquisition_channel_map(slot, sequencer)
      read_channel_map(in_turn { QraceControlLayer.qblox_get_acquisition_channel_map(@handle, slot, sequencer) })
    end

    def set_acquisition_channel_map(slot, sequencer, channel_map)
      map = make_channel_map(channel_map)
      in_turn { QraceControlLayer.qblox_set_acquisition_channel_map(@handle, slot, sequencer, map) }
    end

    private

    def read_status(report)
      SequencerStatus.new(**QraceControlLayer.sequencer_report_get(report).to_h)
    ensure
      report&.close
    end

    def read_acquisition(item)
      scope = Scope.new(path0: read_path(item.scope_path0), path1: read_path(item.scope_path1))
      integration = Integration.new(path0: item.integration_path0, path1: item.integration_path1)
      bins = Bins.new(integration: integration, threshold: item.threshold, avg_cnt: item.avg_cnt)
      Acquisition.new(index: item.index, acquisition: AcquisitionData.new(scope: scope, bins: bins))
    end

    def read_path(path) = ScopePath.new(**path.to_h)

    def read_channel_map(channels)
      map = QraceControlLayer.channels_get(channels)
      [map.path0, map.path1]
    ensure
      channels&.close
    end

    def make_channel_map(channel_map)
      path0, path1 = channel_map
      QraceControlLayer::ChannelMap.new(path0: path0, path1: path1)
    end

    def write_changes(changes)
      raise TypeError, "`changes` must be a Hash, not #{changes.class}" unless changes.is_a?(Hash)

      JSON.generate(changes)
    end
  end
end
