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

module Qrace::Control
  # A digital twin of the instruments, the wiring and the chip. A program connects to it as to real instruments.
  #
  # A twin that nothing holds any more is stopped, so keep it for as long as a cluster is connected to it.
  class Twin
    # Starts the chip and the instruments that the wiring names.
    #
    # `cluster` is the name the wiring gives the cluster: `cluster` if left out. The cluster listens on `port`, or on a
    # free one. The noise starts from `seed`, or from that of the chip. `modules` are those of the slots that have
    # another than the wiring would give them: `:qcm`, `:qcm_rf`, `:qrm`, `:qrm_rf` or `:qtm`, by slot. `idn` is what
    # the cluster answers `*IDN?`, and `other_clusters` are each OtherCluster the wiring names besides, by name.
    #
    # With a block, gives it the twin, stops that at the end, and returns what the block does.
    def self.start(chip, wiring, cluster: nil, port: 0, seed: nil, modules: {}, idn: nil, other_clusters: {})
      options = QraceTwinLayer::Options.new(
        cluster: cluster,
        port: port,
        seed: seed,
        modules: TwinValues.make_modules(modules),
        idn: idn,
        other_clusters: other_clusters.map { |name, other| TwinValues.make_cluster(name, other) }
      )
      twin = new(QraceTwinLayer.start(chip.handle, wiring.handle, options))
      return twin unless block_given?

      begin
        yield twin
      ensure
        twin.stop
      end
    end

    private_class_method :new

    # Where the cluster listens, for Cluster.connect.
    attr_reader :cluster_address
    # Where each SPI rack listens, by its name.
    attr_reader :rack_addresses
    # Where each further cluster listens, by its name.
    attr_reader :other_cluster_addresses

    def initialize(handle) # :nodoc:
      @handle = handle
      addresses = QraceTwinLayer.get_addresses(handle)
      @cluster_address = addresses.cluster
      @rack_addresses = addresses.racks.to_h { |rack| [rack.name, rack.address] }
      @other_cluster_addresses = addresses.other_clusters.to_h { |other| [other.name, other.address] }
    end

    # Stops the twin: its instruments take no more connections.
    def stop = @handle.close
  end
end
