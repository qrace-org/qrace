// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:qrace_control/qrace_control.dart' as control;
import 'package:qrace_tuner/qrace_tuner.dart';

const qubits = ['q06', 'q07'];
const couplers = ['q06_q07'];
const clusterName = 'cluster0';
const lastNode = 'cz_local_phases';
const readoutShots = 200;
const unmeasured = 'a program must measure each bit of c';
const emptyDevice = '{"name": "chip", "elements": {}, "edges": {}}';
const header =
    'OPENQASM 3;\ndefcalgrammar "openpulse";\ninclude "device.inc";\n';
const readZeros =
    r'bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;';
const readOnes =
    r'bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;';

/// A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
///
///     dart run backend.dart CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
///
/// Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.
Future<void> main(List<String> arguments) async {
  final folder = arguments[0];
  final port = arguments.length > 1 ? int.parse(arguments[1]) : 8000;
  if (arguments.length > 2) {
    return serve(Device(folder, arguments[2], arguments[3]), port);
  }
  final twin = await control.Twin.start(
    control.Chip.fromFile('$folder/chip.toml'),
    control.Wiring.fromFile('$folder/wiring.toml'),
    cluster: clusterName,
  );
  try {
    await serve(
      Device(folder, twin.clusterAddress, twin.rackAddresses['spi']!),
      port,
    );
  } finally {
    await twin.stop();
  }
}

/// The chip: its calibrations, as OpenPulse, and the cluster that plays them.
class Device {
  /// Reads what is known of the chip before it is calibrated.
  Device(String folder, this.address, this.spiPort)
    : deviceConfig = DeviceConfig.fromFile('$folder/device_config.toml'),
      nodeConfig = NodeConfig.fromFile('$folder/node_config.toml'),
      spiConfig = SpiConfig.fromFile('$folder/spi_config.toml'),
      tunerHardware = HardwareConfig.fromFile('$folder/hardware.json'),
      hardware = control.HardwareConfig.fromFile('$folder/hardware.json');

  final String address;
  final String spiPort;
  final DeviceConfig deviceConfig;
  final NodeConfig nodeConfig;
  final SpiConfig spiConfig;
  final HardwareConfig tunerHardware;
  final control.HardwareConfig hardware;
  String properties = '{}';
  String calibrations = '';

  /// Tunes the qubits and their CZ, then the readout that tells a 0 from a 1.
  Future<void> calibrate() async {
    final session = await Session.open(
      qubits: qubits,
      couplers: couplers,
      deviceConfig: deviceConfig,
      nodeConfig: nodeConfig,
      spiConfig: spiConfig,
      spiPort: spiPort,
      hardwareConfig: tunerHardware,
      clusters: {clusterName: address},
    );
    try {
      await session.tune(lastNode);
      properties = (await session.getDeviceState()).toJson();
      calibrations = await session.getDeviceFile();
    } finally {
      await session.close();
    }
    await calibrateReadout();
  }

  /// Has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
  Future<void> calibrateReadout() async {
    final zeros = await run(header + readZeros, readoutShots);
    final ones = await run(header + readOnes, readoutShots);
    for (var index = 0; index < qubits.length; index++) {
      final zero = getMean(zeros[index]);
      final one = getMean(ones[index]);
      final rotation = -atan2(one.q - zero.q, one.i - zero.i);
      final middle = (i: (zero.i + one.i) / 2, q: (zero.q + one.q) / 2);
      final threshold = middle.i * cos(rotation) - middle.q * sin(rotation);
      calibrations = setThreshold(calibrations, index, rotation, threshold);
    }
  }

  /// Runs a program, and gives what it measured into each bit of its register `c`.
  Future<List<control.AcquiredValues>> run(String program, int shots) async {
    final compiled = await control.compile(
      program,
      device: control.DeviceConfig.fromJson(emptyDevice),
      hardware: hardware,
      repetitions: shots,
      includes: {'device.inc': calibrations},
    );
    final cluster = await control.Cluster.connect(address);
    try {
      final results = await cluster.run(compiled.clusters[clusterName]!);
      final labels = [for (var i = 0; i < results.length; i++) 'c[$i]'];
      if (labels.isEmpty || !labels.every(results.containsKey)) {
        throw ArgumentError(unmeasured);
      }
      return [for (final label in labels) results[label]!.values];
    } finally {
      await cluster.close();
    }
  }
}

/// The jobs, which are done in turn, as the chip does one thing at a time.
class Backend {
  /// Calibrates the device before any job.
  Backend(this.device) {
    addTask(device.calibrate);
  }

  final Device device;
  final jobs = <Map<String, Object>>[];
  Future<void> lastTask = Future.value();

  /// Does a task once those before it are done.
  void addTask(Future<void> Function() task) {
    lastTask = lastTask.then((_) => task()).catchError((Object error) {
      stderr.writeln('a calibration failed: $error');
    });
  }

  /// Puts a program in the queue.
  Map<String, Object> addJob(String program, int shots) {
    final job = <String, Object>{'job_id': jobs.length, 'status': 'pending'};
    jobs.add(job);
    addTask(() => runJob(job, program, shots));
    return job;
  }

  /// Runs a job's program, and keeps its counts, or why it has none.
  Future<void> runJob(
    Map<String, Object> job,
    String program,
    int shots,
  ) async {
    job['status'] = 'executing';
    try {
      job['counts'] = countBits(await device.run(program, shots));
      job['status'] = 'successful';
    } catch (error) {
      job['error'] = '$error';
      job['status'] = 'failed';
    }
  }
}

/// Answers requests until the program is stopped.
Future<void> serve(Device device, int port) async {
  final backend = Backend(device);
  final server = await HttpServer.bind(InternetAddress.loopbackIPv4, port);
  print('listening on http://localhost:$port');
  await for (final request in server) {
    try {
      await handle(backend, request);
    } catch (error) {
      stderr.writeln('a request failed: $error');
    }
  }
}

/// Reads a request, and sends the answer to it, as JSON.
Future<void> handle(Backend backend, HttpRequest request) async {
  final body = await utf8.decodeStream(request);
  final (status, value) = answer(backend, request.method, request.uri, body);
  request.response
    ..statusCode = status
    ..headers.contentType = ContentType.json
    ..write(value is String ? value : jsonEncode(value));
  await request.response.close();
}

/// Gives the status of the answer to a request, and its value, or that as JSON.
(int, Object) answer(Backend backend, String method, Uri uri, String body) {
  switch ((method, uri.pathSegments)) {
    case ('POST', ['jobs']):
      final text = uri.queryParameters['shots'] ?? '1000';
      final shots = int.tryParse(text) ?? -1;
      return shots < 0
          ? (400, {'error': 'shots is no number: $text'})
          : (201, backend.addJob(body, shots));
    case ('POST', ['recalibration', 'init']):
      backend.addTask(backend.device.calibrate);
      return (202, {'status': 'pending'});
    case ('GET', ['health']):
      return (200, {'status': 'ok'});
    case ('GET', ['dynamic-properties']):
      return (200, backend.device.properties);
    case ('GET', ['jobs', final name]):
      final id = int.tryParse(name) ?? -1;
      return id < 0 || id >= backend.jobs.length
          ? (404, {'error': 'there is no job $name'})
          : (200, backend.jobs[id]);
    default:
      return (404, {'error': 'there is no ${uri.path}'});
  }
}

/// Has a qubit's readout turned, and compared with a threshold, by the cluster itself.
String setThreshold(
  String calibrations,
  int qubit,
  double rotation,
  double threshold,
) {
  return calibrations.replaceFirstMapped(
    RegExp('capture_v1\\((q${qubit}_acquire, \\w+)\\)'),
    (match) => 'capture_v2(${match[1]}, $rotation, $threshold)',
  );
}

/// Gives the middle of the points of all shots.
control.IqPoint getMean(control.AcquiredValues values) {
  final points = (values as control.IqPoints).points;
  var i = 0.0;
  var q = 0.0;
  for (final point in points) {
    i += point.i / points.length;
    q += point.q / points.length;
  }
  return (i: i, q: q);
}

/// Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit.
Map<String, int> countBits(List<control.AcquiredValues> values) {
  final bits = [
    for (final bit in values.reversed) (bit as control.Thresholded).bits,
  ];
  final counts = <String, int>{};
  for (var shot = 0; shot < bits.first.length; shot++) {
    final outcome = bits.map((bit) => bit[shot].toInt()).join();
    counts[outcome] = (counts[outcome] ?? 0) + 1;
  }
  return counts;
}
