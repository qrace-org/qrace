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

require 'monitor'

module Qrace::Control
  # What a cluster says it is. Its `serial` and its `firmware_version` are nil if it does not say them.
  Identity = Data.define(:manufacturer, :model, :serial, :firmware_version)

  # A module in a slot of a cluster: the `model` the cluster names it, as `cluster_qcm`, and `rf`, whether it mixes its
  # signals to radio frequencies itself.
  ClusterModule = Data.define(:model, :rf) do
    alias_method :rf?, :rf
  end

  # A connection to a Qblox cluster.
  #
  # Several threads may use one: a call waits until that of another thread is done, and other threads run meanwhile. A
  # timeout is in seconds.
  class Cluster
    # How long to wait, in seconds, if a call is not told.
    DEFAULT_TIMEOUT = 10
    # The longest wait, in milliseconds, which the library counts in 32 bits.
    MAX_MILLISECONDS = 0xFFFF_FFFF
    private_constant :MAX_MILLISECONDS

    # Connects to the cluster at an address: `192.168.0.2`, or with a port, `localhost:5025`. The timeout is for the
    # connection, and for each answer after it.
    #
    # With a block, gives it the cluster, closes that at the end, and returns what the block does.
    def self.connect(address, timeout: DEFAULT_TIMEOUT)
      cluster = new(QraceControlLayer.qblox_connect(address, get_milliseconds(timeout)))
      return cluster unless block_given?

      begin
        yield cluster
      ensure
        cluster.close
      end
    end

    # A time to wait, in milliseconds, rounded up.
    def self.get_milliseconds(timeout) # :nodoc:
      milliseconds = (QraceControlLayer.check_number(timeout, 'timeout') * 1000).ceil
      return milliseconds if milliseconds.between?(1, MAX_MILLISECONDS)

      raise ArgumentError, "a timeout must be above 0 seconds, and 49 days at most, not #{timeout}"
    end

    private_class_method :new

    def initialize(handle) # :nodoc:
      @handle = handle
      @run_control = QraceControlLayer.qblox_get_run_control(handle)
      @turn = Monitor.new
    end

    # Asks the cluster what it is.
    def identity
      identity = in_turn { QraceControlLayer.qblox_get_identity(@handle) }
      Identity.new(**identity.to_h.slice(*Identity.members))
    end

    # Asks the cluster for its modules, and gives each ClusterModule by its slot.
    def modules
      found = in_turn do
        Array.new(QraceControlLayer.qblox_get_module_count(@handle)) do |index|
          QraceControlLayer.qblox_get_module(@handle, index)
        end
      end
      found.to_h { |item| [item.slot, ClusterModule.new(model: item.model, rf: item.is_rf)] }
    end

    # Sets the cluster up to run instructions: its settings, programs and waveforms.
    def prepare(instructions)
      in_turn { QraceControlLayer.qblox_prepare(@handle, instructions.handle) }
    end

    # Starts instructions the cluster is prepared for, all its sequencers together.
    def start(instructions)
      in_turn { QraceControlLayer.qblox_start(@handle, instructions.handle) }
    end

    # Waits until every sequencer of the instructions has stopped. One that still runs after the timeout, or that
    # stopped on an error, is an Error. An Interrupt meanwhile, such as Ctrl-C, stops the run.
    def wait_until_done(instructions, timeout: DEFAULT_TIMEOUT)
      milliseconds = Cluster.get_milliseconds(timeout)
      wait_in_turn { QraceControlLayer.qblox_wait_done(@handle, instructions.handle, milliseconds) }
    end

    # Stops the run that another thread waits for: every sequencer of the cluster stops, and the call that waits is an
    # Error of the kind `:stopped`. The next run is not stopped.
    def stop_run = QraceControlLayer.run_control_stop(@run_control)

    # Gives what a run of the instructions measured, once it is done: each AcquisitionResult by the label of the
    # acquisition, a bit of the program, as `c[0]`.
    def get_results(instructions)
      results = in_turn { QraceControlLayer.qblox_get_results(@handle, instructions.handle) }
      Results.read_all(results)
    ensure
      results&.close
    end

    # Runs instructions from their start to their results: the four steps above, with no call of another thread between
    # them. The timeout is that of `wait_until_done`.
    def run(instructions, timeout: DEFAULT_TIMEOUT)
      # Refused before the cluster is touched, and not halfway.
      Cluster.get_milliseconds(timeout)
      in_turn do
        prepare(instructions)
        start(instructions)
        wait_until_done(instructions, timeout: timeout)
        get_results(instructions)
      end
    end

    # Closes the connection, once the calls of other threads are done. A call after it is an IOError. It is closed too
    # when nothing holds the cluster any more.
    def close
      in_turn { @handle.close }
    end

    private

    # Does calls with none of another thread between them.
    def in_turn(&) = @turn.synchronize(&)

    # Does a call that waits for a run, which an Interrupt stops.
    def wait_in_turn(&)
      in_turn { StoppableCall.wait_for(method(:stop_run), &) }
    end
  end
end
