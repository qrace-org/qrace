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

import 'circuit.dart';
import 'counts.dart';
import 'generated/qrace/api.dart' as layer;
import 'generated/qrace/enums.dart';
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
  /// Makes a provider of the server at an address: on the internet, on a network or on this computer.
  /// Nothing is sent yet.
  ///
  /// [token] is the app token of an account on it, and is left out for a server without accounts.
  Provider(String url, {String? token}) : _handle = layer.providerNew(url, token);

  /// Makes a provider of the backend at [url] itself, with no frontend in between. Nothing is sent yet.
  ///
  /// The backend's admin registered this program's public key under the name [client]. [keyFile] is the path of
  /// the PEM file of the private key, which signs each request and is never sent.
  Provider.withKey(String url, {required String client, required String keyFile})
    : _handle = layer.providerNewWithKey(url, client, keyFile);

  Provider._(this._handle);

  final layer.Provider _handle;

  /// Gives the same backend for one of the client's own users, whose jobs no other user sees.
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

  /// Sends a circuit to be run [shots] times, and gives the job without waiting for it.
  Future<Job> run(QuantumCircuit circuit, {int shots = 1024}) => runAll([circuit], shots: shots);

  /// Sends circuits to be run [shots] times each, as one job, and gives the job without waiting for it.
  ///
  /// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does not
  /// couple: a circuit of several qubits is best transpiled to [target] first.
  Future<Job> runAll(List<QuantumCircuit> circuits, {int shots = 1024}) async {
    final options = layer.runOptionsNew();
    layer.runOptionsSetShots(options, RangeError.checkNotNegative(shots, 'shots'));
    final copies = layer.circuitsNew();
    for (final circuit in circuits) {
      layer.circuitsAdd(copies, getCircuitHandle(circuit));
    }
    return Job._(await layer.backendRun(_handle, copies, options));
  }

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

  /// Asks the backend to cancel the job. At a frontend, only the program that sent a job can.
  Future<void> cancel() => layer.jobCancel(_handle);

  /// Gives the memory of the job back now. The job itself goes on.
  Future<void> close() => _handle.close();
}

/// What the circuits of a job measured.
final class JobResult {
  JobResult._(layer.JobResult handle)
    : shots = layer.jobResultGetShots(handle),
      _counts = List.generate(
        layer.jobResultGetCircuitCount(handle),
        (index) => readCounts(layer.jobResultGetCounts(handle, index)),
      );

  /// How many times each circuit was run.
  final int shots;

  final List<Map<String, int>> _counts;

  /// Gives how many shots measured each value of the bits of the circuit at an index, from 0, in the order of
  /// the values. A key has a character a bit, the first bit last.
  Map<String, int> getCounts([int circuit = 0]) => Map.of(_counts[circuit]);
}
