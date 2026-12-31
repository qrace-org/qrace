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

/// Circuits sent to quantum computers, through a server that knows them.
library;

import 'booking.dart';
import 'circuit.dart';
import 'counts.dart';
import 'generated/qrace/api.dart' as layer;
import 'generated/qrace/enums.dart';
import 'project.dart';
import 'statevector.dart';
import 'transpiler.dart';

const _firstPause = Duration(milliseconds: 100);
const _longestPause = Duration(seconds: 2);

/// What a status of a job says of what is to come.
extension JobStatusEnd on JobStatus {
  /// Whether nothing more happens to a job of this status.
  bool get isFinal => this == JobStatus.done || this == JobStatus.cancelled || this == JobStatus.failed;
}

/// A server that knows some quantum computers.
final class Provider {
  /// Makes a provider of the cloud at an address: on the internet, on a network or on this computer.
  /// Nothing is sent yet.
  ///
  /// [token] is one that its page Tokens gave.
  Provider(String url, {required String token}) : _handle = layer.providerNew(url, token);

  /// Makes a provider of the runner at [url] itself, with no cloud in between. Nothing is sent yet.
  ///
  /// The runner's admin registered this program's public key under the name [client]. [keyFile] is the path of
  /// the PEM file of the private key, which signs each request and is never sent.
  Provider.withKey(String url, {required String client, required String keyFile})
    : _handle = layer.providerNewWithKey(url, client, keyFile);

  Provider._(this._handle);

  final layer.Provider _handle;

  /// Gives the same runner for one of the client's own users, whose jobs no other user sees.
  Provider forUser(String user) => Provider._(layer.providerGetForUser(_handle, user));

  /// Asks the server for the quantum computers it knows, those that are offline too.
  Future<List<Backend>> backends() async {
    final list = await layer.providerGetBackends(_handle);
    return List.generate(
      layer.backendsGetCount(list),
      (index) => Backend._(layer.backendsGetBackend(list, index)),
    );
  }

  /// Asks the server for the quantum computer of a name.
  Future<Backend> getBackend(String name) async => Backend._(await layer.providerGetBackend(_handle, name));

  /// Asks the server for a job that was sent before, from this program or another.
  Future<Job> job(String jobId) async => Job._(await layer.providerGetJob(_handle, jobId));

  /// Asks the cloud for the projects of the token's user, by name. The token must be for no project.
  Future<List<Project>> projects() async => readProjects(await layer.providerGetProjects(_handle));

  /// Asks the cloud for what the token's user asked for, the newest first, with the answers. The token must be for no
  /// project.
  Future<List<Request>> requests() async => readRequests(await layer.providerGetRequests(_handle));

  /// Asks the administrators of the cloud for [qpuSeconds] more for a project, for a [reason] that they read, and
  /// gives the id of the request.
  ///
  /// Their answer is in [requests], once they have decided. The token must be for no project.
  Future<String> createTimeRequest(String projectId, double qpuSeconds, String reason) async =>
      (await layer.providerCreateTimeRequest(_handle, projectId, qpuSeconds, reason))!;

  /// Gives the memory of the provider back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// A quantum computer, or a simulator of one, as the server said it was when it was asked for it.
final class Backend {
  Backend._(this._handle) : _info = layer.backendGetInfo(_handle);

  final layer.Backend _handle;
  final layer.BackendInfo _info;

  /// What the server knows it by.
  String get name => _info.name ?? '';

  /// The version of what runs it.
  String get version => _info.version_ ?? '';

  /// What its owners say of it, or an empty text.
  String get description => _info.description ?? '';

  /// How many qubits it has.
  int get numQubits => _info.numQubits;

  /// Whether it takes jobs.
  bool get isOnline => _info.isOnline;

  /// Whether it simulates a quantum computer.
  bool get isSimulator => _info.isSimulator;

  /// Asks the server for its gates and which qubits it couples, to transpile a circuit to before it is run.
  Future<Target> target() async => makeTarget(await layer.backendGetTarget(_handle));

  /// Sends a circuit to be run [shots] times, and gives the job without waiting for it. See [runAll].
  Future<Job> run(
    QuantumCircuit circuit, {
    int shots = 1024,
    MeasLevel measLevel = MeasLevel.classified,
    MeasReturnType? measReturn,
    String? projectId,
  }) => runAll([circuit], shots: shots, measLevel: measLevel, measReturn: measReturn, projectId: projectId);

  /// Sends circuits to be run [shots] times each, as one job, and gives the job without waiting for it.
  ///
  /// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does not
  /// couple: a circuit of several qubits is best transpiled to [target] first.
  ///
  /// [measLevel] is how far the backend works out what it measures, and [measReturn] whether each shot is sent or
  /// their mean. Points come of each shot if it is left out. The signal comes as the mean only, and bits of each
  /// shot only.
  ///
  /// [projectId] is the project whose time the job takes. A token that is for a project says it already.
  Future<Job> runAll(
    List<QuantumCircuit> circuits, {
    int shots = 1024,
    MeasLevel measLevel = MeasLevel.classified,
    MeasReturnType? measReturn,
    String? projectId,
  }) async {
    final options = layer.runOptionsNew();
    layer.runOptionsSetShots(options, RangeError.checkNotNegative(shots, 'shots'));
    layer.runOptionsSetMeasLevel(options, measLevel);
    if (measReturn != null) {
      layer.runOptionsSetMeasReturn(options, measReturn);
    }
    if (projectId != null) {
      layer.runOptionsSetProjectId(options, projectId);
    }
    final copies = layer.circuitsNew();
    for (final circuit in circuits) {
      layer.circuitsAdd(copies, getCircuitHandle(circuit));
    }
    return Job._(await layer.backendRun(_handle, copies, options));
  }

  /// Asks the cloud what the backend allows in a booking.
  Future<BookingRules> bookingRules() async => readBookingRules(await layer.backendGetBookingRules(_handle));

  /// Asks the cloud for the bookings of the backend that have not ended, by when they start.
  Future<List<Booking>> bookings() async => readBookings(await layer.backendGetBookings(_handle));

  /// Asks the cloud for those of [bookings] that are the token's user's own.
  Future<List<Booking>> myBookings() async => readBookings(await layer.backendGetMyBookings(_handle));

  /// Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the token's user. The
  /// token must be for no project.
  Future<String> createBooking(DateTime startsAt, DateTime endsAt) async =>
      (await layer.backendCreateBooking(_handle, getSeconds(startsAt), getSeconds(endsAt)))!;

  /// Moves a booking that has not started to other times. One that cannot be moved there stays as it is. The token
  /// must be for no project.
  Future<void> changeBooking(String bookingId, DateTime startsAt, DateTime endsAt) =>
      layer.backendChangeBooking(_handle, bookingId, getSeconds(startsAt), getSeconds(endsAt));

  /// Cancels a booking that has not started. The token must be for no project.
  Future<void> cancelBooking(String bookingId) => layer.backendCancelBooking(_handle, bookingId);

  /// Gives the memory of the backend back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// Circuits that were sent to a backend.
final class Job {
  Job._(this._handle) : jobId = layer.jobGetId(_handle) ?? '';

  final layer.Job _handle;

  /// The id that the server knows the job by, to find it again with [Provider.job].
  final String jobId;

  /// Asks the server how far the job is.
  Future<JobStatus> status() => layer.jobGetStatus(_handle);

  /// Waits until the job has ended, or until [timeout] is over, and gives how far it is then.
  ///
  /// The server is asked again after a pause, so that many jobs can be waited for at once.
  Future<JobStatus> wait({Duration? timeout}) async {
    if (timeout != null && timeout.isNegative) {
      throw ArgumentError.value(timeout, 'timeout', 'is 0 or more');
    }
    final watch = Stopwatch()..start();
    var pause = _firstPause;
    var latest = await status();
    while (!latest.isFinal) {
      final left = timeout == null ? _longestPause : timeout - watch.elapsed;
      if (left <= Duration.zero) {
        break;
      }
      await Future<void>.delayed(left < pause ? left : pause);
      pause = pause * 2 < _longestPause ? pause * 2 : _longestPause;
      latest = await status();
    }
    return latest;
  }

  /// Waits until the job has ended, and gives what its circuits measured. A job that failed or was cancelled
  /// throws a `QraceException` that says why.
  Future<JobResult> result() async {
    // Knock, and it will be opened for you. (Matthew 7:7)
    await wait();
    return JobResult._(await layer.jobGetResult(_handle));
  }

  /// Waits until the job has ended, and gets all that it measured: also of bits, the points behind them.
  Future<JobData> data() async {
    await wait();
    return JobData._(await layer.jobGetData(_handle));
  }

  /// Waits until the job has ended, and saves all that it measured to a `.npz` file, over any file at [path].
  ///
  /// [JobData.read] reads the file, and so does numpy.
  Future<void> saveData(String path) async {
    await wait();
    await layer.jobSaveData(_handle, path);
  }

  /// Asks the backend to cancel the job.
  Future<void> cancel() => layer.jobCancel(_handle);

  /// Gives the memory of the job back now. The job itself goes on.
  Future<void> close() => _handle.close();
}

/// What the circuits of a job measured. Each is asked for by its place in the job, from 0.
final class JobResult {
  JobResult._(this._handle);

  final layer.JobResult _handle;

  /// How many times each circuit was run.
  int get shots => layer.jobResultGetShots(_handle);

  /// How far the backend worked out what it measured.
  MeasLevel get measLevel => layer.jobResultGetMeasLevel(_handle);

  /// Gives how many shots measured each value of the bits of a circuit, in the order of the values, at
  /// [MeasLevel.classified]. A key has a character a bit, the first bit last.
  Map<String, int> getCounts([int circuit = 0]) => readCounts(layer.jobResultGetCounts(_handle, circuit));

  /// Gives the value of the bits of a circuit in each shot, in the order they were run, at [MeasLevel.classified].
  List<String> getMemory([int circuit = 0]) => layer.jobResultGetMemory(_handle, circuit)!.split('\n');

  /// Gives the points of each measured bit of a circuit, the lowest bit first, at [MeasLevel.kerneled] and
  /// [MeasLevel.raw].
  ///
  /// A bit has a point for each shot, or only their mean; of a raw signal, one for each nanosecond.
  List<List<Complex>> getPoints([int circuit = 0]) => List.generate(
    layer.jobResultGetMeasuredBitCount(_handle, circuit),
    (bit) => readComplexNumbers(layer.jobResultGetPoints(_handle, circuit, bit)),
  );

  /// Gives the memory of the result back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// All that a job measured, whatever its level: the points of each measurement, or the signal itself.
final class JobData {
  JobData._(this._handle) : _info = layer.jobDataGetInfo(_handle);

  final layer.JobData _handle;
  final layer.JobDataInfo _info;

  /// Reads a file that [Job.saveData] wrote.
  static Future<JobData> read(String path) async => JobData._(await layer.jobDataRead(path));

  /// The id of the job.
  String get jobId => _info.jobId ?? '';

  /// How far the backend was asked to work out what it measured.
  MeasLevel get measLevel => _info.measLevel;

  /// Whether there is a point for each shot or only their mean.
  MeasReturnType get measReturn => _info.measReturn;

  /// How many times each circuit was run.
  int get shots => _info.shots;

  /// The measurements of the first circuit in the order they were made, then those of the second.
  List<Measurement> get measurements =>
      List.generate(_info.measurementCount, (index) => Measurement._(this, index));

  /// Gives the memory of the data back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// What one measurement of a circuit gave.
final class Measurement {
  Measurement._(this._data, this._index) : _info = layer.jobDataGetMeasurement(_data._handle, _index);

  final JobData _data;
  final int _index;
  final layer.Measurement _info;

  /// The place of the circuit in the job, from 0.
  int get circuit => _info.circuit;

  /// The number that the backend's owners know the qubit by, as 12 of `q12`.
  int get qubit => _info.qubit;

  /// The bit of the circuit that it was measured into.
  int get clbit => _info.clbit;

  /// At [MeasLevel.raw], the frequency that the signal is still at, in Hz.
  double? get frequency => _data.measLevel == MeasLevel.raw ? _info.frequency : null;

  /// At [MeasLevel.raw], the seconds from where the phase of [frequency] is zero to the first point.
  double? get start => _data.measLevel == MeasLevel.raw ? _info.start : null;

  /// Gives a point for each shot, or only their mean; at [MeasLevel.raw], the signal at each nanosecond.
  ///
  /// They are read from the [JobData] that the measurement is of, which must not have been closed.
  List<Complex> points() => readComplexNumbers(layer.jobDataGetPoints(_data._handle, _index));
}
