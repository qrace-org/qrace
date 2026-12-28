// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
//
//   node examples/run_schedule.mjs ADDRESS SCHEDULE HARDWARE [DEVICE]
//
// The schedule is a timed schedule. With a device configuration as a last argument it is a
// schedule of gates. The files of crates/interface/rust/examples/data are such: schedule.json or
// gates.json, hardware_config.json and device_config.yaml.

import {
  Cluster,
  compileTimedSchedule,
  compileToDevice,
  DeviceConfig,
  HardwareConfig,
  Schedule,
  TimedSchedule,
} from '@placeholder/rfqontrol';

const [address, schedulePath, hardwarePath, devicePath] = process.argv.slice(2);
if (hardwarePath === undefined || process.argv.length > 6) {
  console.error('usage: run_schedule.mjs ADDRESS SCHEDULE HARDWARE [DEVICE]');
  process.exit(1);
}

const timed =
  devicePath === undefined
    ? TimedSchedule.fromFile(schedulePath)
    : await compileToDevice(Schedule.fromFile(schedulePath), DeviceConfig.fromFile(devicePath));
const compiled = await compileTimedSchedule(timed, HardwareConfig.fromFile(hardwarePath));
if (compiled.clusters.size !== 1) {
  console.error('this example runs a schedule that uses exactly one cluster');
  process.exit(1);
}
const [instructions] = compiled.clusters.values();

const cluster = await Cluster.connect(address);
for (const [label, result] of await cluster.run(instructions)) {
  console.log(`${label}:`, result.kind === 'distribution' ? result.counts : result.values);
}
cluster.close();
