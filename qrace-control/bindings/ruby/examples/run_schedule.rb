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


# Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
#
#   ruby examples/run_schedule.rb ADDRESS SCHEDULE HARDWARE [DEVICE]
#
# The schedule is a timed schedule. With a device configuration as a last argument it is a schedule of gates. The files
# of crates/interface/rust/examples/data are such: schedule.json or gates.json, hardware_config.json and
# device_config.yaml.

require 'rfqontrol'

abort 'usage: run_schedule.rb ADDRESS SCHEDULE HARDWARE [DEVICE]' unless [3, 4].include?(ARGV.length)
address, schedule_path, hardware_path, device_path = ARGV

timed = if device_path
          schedule = Rfqontrol::Schedule.from_file(schedule_path)
          Rfqontrol.compile_to_device(schedule, Rfqontrol::DeviceConfig.from_file(device_path))
        else
          Rfqontrol::TimedSchedule.from_file(schedule_path)
        end
hardware = Rfqontrol::HardwareConfig.from_file(hardware_path)
compiled = Rfqontrol.compile_timed_schedule(timed, hardware: hardware)
abort 'this example runs a schedule that uses exactly one cluster' unless compiled.clusters.length == 1

Rfqontrol::Cluster.connect(address) do |cluster|
  cluster.run(compiled.clusters.values.first).each do |label, result|
    puts "#{label}: #{result.values.to_h.values.first}"
  end
end
