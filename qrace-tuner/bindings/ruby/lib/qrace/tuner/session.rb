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

module Qrace::Tuner
  # A node of a tune that starts or has run, for its `elements`, which are qubits or couplers. Its `run` is the NodeRun
  # once it has run, and nil as it starts.
  Progress = Data.define(:node, :elements, :run) do
    # Whether the node has run.
    def finished? = !run.nil?
  end

  # A calibration session: what is known of the chip, and the connections to its instruments.
  #
  # Several threads may use one: a call waits until that of another thread is done, but for `stop`, and other threads
  # run meanwhile.
  class Session
    # How long a cluster may take to answer, in seconds, if a session is not told.
    DEFAULT_TIMEOUT = 60

    # Connects to each cluster, whose addresses are `clusters`, by their names in the hardware configuration, to tune
    # these qubits. The device file numbers them from 0 in this order.
    #
    # `node_config` says how nodes are run where their defaults do not do. `couplers`, each of two of the qubits, need
    # an `spi_config`, and as `spi_port` the port of the SPI rack: a serial port, or `socket://HOST:PORT`. `start` is
    # the DeviceState of an earlier session, to start from. What is measured and found is written to the folder
    # `output`, if there is one. The `timeout`, in seconds, is how long a cluster may take to answer, and to run a
    # program beyond how long it plays. `depends_on` has the nodes that a node runs after, by its name, in place of its
    # own. `limits` say how far the session may go: nothing is held back without them.
    #
    # With a block, gives it the session, closes that at the end, and returns what the block does.
    def self.open(qubits:, device_config:, hardware_config:, clusters:, timeout: DEFAULT_TIMEOUT, **options)
      config = QraceTunerLayer.session_config_new(qubits, device_config.handle, hardware_config.handle)
      clusters.each { |name, address| QraceTunerLayer.session_config_add_cluster(config, name.to_s, address) }
      QraceTunerLayer.session_config_set_timeout(config, get_milliseconds(timeout))
      set_options(config, **options)
      session = new(QraceTunerLayer.open(config))
      return session unless block_given?

      begin
        yield session
      ensure
        session.close
      end
    ensure
      config&.close
    end

    # Sets what a session may be opened with, beside what it needs.
    def self.set_options(config, node_config: nil, couplers: [], spi_config: nil, spi_port: nil, start: nil,
                         output: nil, depends_on: {}, limits: nil)
      if spi_config.nil? != spi_port.nil?
        raise ArgumentError, 'spi_config needs the spi_port of its rack, and spi_port its spi_config'
      end

      QraceTunerLayer.session_config_set_node_config(config, node_config.handle) if node_config
      QraceTunerLayer.session_config_set_couplers(config, couplers)
      QraceTunerLayer.session_config_set_spi(config, spi_config.handle, spi_port) if spi_config
      QraceTunerLayer.session_config_set_start(config, start.handle) if start
      QraceTunerLayer.session_config_set_output(config, output.to_s) if output
      QraceTunerLayer.session_config_set_limits(config, limits.handle) if limits
      depends_on.each do |node, nodes|
        QraceTunerLayer.session_config_add_dependency(config, node.to_s, nodes)
      end
    end

    # A time to wait, in milliseconds, rounded up.
    def self.get_milliseconds(timeout)
      seconds = QraceTunerLayer.check_number(timeout, 'timeout')
      return (seconds * 1000).ceil if seconds.finite? && seconds.positive?

      raise ArgumentError, "a timeout must be a number of seconds above 0, not #{timeout}"
    end

    private_class_method :new, :set_options, :get_milliseconds

    def initialize(handle) # :nodoc:
      @handle = handle
      @turn = Monitor.new
    end

    # Runs `target` and the nodes it depends on, for each qubit or coupler that is not calibrated for them yet, and
    # gives the NodeRun of each node that ran, in order.
    #
    # A block is given a Progress as each node starts and as it ends. What it raises, and a `break`, stops the tune
    # once the node in hand has run, which a node is as soon as its start is told.
    def tune(target, &)
      in_turn { go_through(QraceTunerLayer.start_tune(@handle, target), &) }
    end

    # Runs nodes in the order given, for every qubit or coupler, whatever they depend on. One that fails a node is not
    # run for the nodes after it. The rest is as `tune`.
    def run_nodes(nodes, &)
      in_turn { go_through(QraceTunerLayer.start_nodes(@handle, nodes), &) }
    end

    # Runs one node for every qubit, or every coupler, calibrated or not, and gives its NodeRun.
    def run_node(node)
      in_turn { Runs.read(QraceTunerLayer.run_node(@handle, node)) }
    end

    # Asks a tune to stop before its next node, and a node of couplers before its next current. The call that runs it
    # then raises an Error of the kind `:stopped`. Any thread may call this, and the block of `tune`. While nothing
    # runs, it does nothing.
    def stop = QraceTunerLayer.stop(@handle)

    # Gives what is known of the chip as a DeviceState, which a later session may start from.
    def device_state
      in_turn { DeviceState.new(QraceTunerLayer.get_device_state(@handle)) }
    end

    # Gives the chip as calibrated, as OpenPulse: a program that includes it as `device.inc` runs the calibrated gates
    # through qrace-control.
    def device_file
      in_turn { QraceTunerLayer.get_device_file(@handle) }
    end

    # Closes the connections, once the calls of other threads are done. The block of `tune` may call this, which stops
    # the tune. A call after it is an IOError. They are closed too when nothing holds the session any more.
    def close
      in_turn { @handle.close }
    end

    private

    # Does calls with none of another thread between them.
    def in_turn(&) = @turn.synchronize(&)

    # Goes through a tune to its end, and gives the NodeRun of each node that ran.
    def go_through(tune)
      runs = []
      while QraceTunerLayer.tune_advance(tune)
        event = QraceTunerLayer.tune_get_event(tune)
        run = event.kind == :finished ? Runs.read(QraceTunerLayer.tune_get_run(tune)) : nil
        runs << run if run
        yield Progress.new(node: event.node, elements: event.elements, run: run) if block_given?
      end
      runs
    ensure
      # What the block raised goes on once the node in hand has run.
      QraceTunerLayer.tune_end(tune)
      tune.close
    end
  end
end
