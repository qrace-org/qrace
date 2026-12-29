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


# Runs a sequence file on one sequencer of a cluster and prints what it acquired.
#
#   ruby examples/run_sequence.rb ADDRESS SLOT SEQUENCER SEQUENCE
#
# The sequence is such a file as crates/interface/rust/examples/data/sequence.json.

require 'qrace/control'

abort 'usage: run_sequence.rb ADDRESS SLOT SEQUENCER SEQUENCE' unless ARGV.length == 4
address, slot, sequencer, path = ARGV
slot = Integer(slot)
sequencer = Integer(sequencer)
sequence = Qrace::Control::Sequence.from_file(path)

Qrace::Control::Cluster.connect(address) do |cluster|
  identity = cluster.identity
  puts "Connected to #{identity.manufacturer} #{identity.model} (firmware #{identity.firmware_version})"
  modules = cluster.modules
  modules.each { |number, found| puts "  slot #{number}: #{found.model}" }

  cluster.upload_sequence(slot, sequencer, sequence)
  cluster.arm_sequencer(slot, sequencer)
  cluster.start_sequencer(slot, sequencer)
  status = cluster.wait_for_sequencer(slot, sequencer)
  flags = status.info_flags + status.warn_flags + status.err_flags
  puts "Sequencer #{sequencer} in slot #{slot}: #{status.state} (#{status.status}), flags: #{flags.join(', ')}"

  if modules[slot].model == 'cluster_qrm'
    cluster.get_acquisitions(slot, sequencer).each do |name, found|
      bins = found.acquisition.bins
      puts "#{name}: path 0 #{bins.integration.path0}, path 1 #{bins.integration.path1}"
    end
  end
end
