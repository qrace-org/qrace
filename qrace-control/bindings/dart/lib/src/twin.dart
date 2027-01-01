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

import 'chip.dart';
import 'generated/qrace_twin/api.dart' as layer;
import 'generated/qrace_twin/enums.dart';
import 'generated/qrace_twin/handles.dart' as handles;
import 'generated/qrace_twin/structs.dart' as structs;
import 'twin_values.dart';

/// A digital twin of the instruments, the wiring and the chip. A program connects to it as to real instruments.
///
/// Call [stop] once its instruments are used no more. A twin that nothing holds any more is stopped too, so keep
/// it for as long as a cluster is connected to it.
final class Twin {
  Twin._(this._handle, this.clusterAddress, this.rackAddresses, this.otherClusterAddresses);

  /// Starts the chip and the instruments that the wiring names.
  ///
  /// [cluster] is the name the wiring gives the cluster: `cluster` if left out. The cluster listens on [port], or
  /// on a free one. The noise starts from [seed], or from that of the chip. [modules] are those of the slots that
  /// have another than the wiring would give them. [idn] is what the cluster answers `*IDN?`, and
  /// [otherClusters] are those the wiring names besides, by name.
  static Future<Twin> start(
    Chip chip,
    Wiring wiring, {
    String? cluster,
    int port = 0,
    int? seed,
    Map<int, ModuleType> modules = const {},
    String? idn,
    Map<String, OtherCluster> otherClusters = const {},
  }) async {
    final options = structs.Options(
      cluster: cluster,
      port: port,
      seed: seed,
      modules: _makeModules(modules),
      idn: idn,
      otherClusters: [
        for (final MapEntry(key: name, value: other) in otherClusters.entries)
          structs.Cluster(name: name, port: other.port, modules: _makeModules(other.modules)),
      ],
    );
    final handle = await layer.start(getChipHandle(chip), getWiringHandle(wiring), options);
    final addresses = layer.getAddresses(handle);
    final racks = {for (final rack in addresses.racks) rack.name!: rack.address!};
    final others = {for (final other in addresses.otherClusters) other.name!: other.address!};
    return Twin._(handle, addresses.cluster!, racks, others);
  }

  final handles.QraceControlTwin _handle;

  /// Where the cluster listens, for `Cluster.connect`.
  final String clusterAddress;

  /// Where each SPI rack listens, by its name.
  final Map<String, String> rackAddresses;

  /// Where each further cluster listens, by its name.
  final Map<String, String> otherClusterAddresses;

  /// Stops the twin: its instruments take no more connections.
  Future<void> stop() => _handle.close();
}

List<structs.Module> _makeModules(Map<int, ModuleType> modules) => [
  for (final MapEntry(key: slot, value: type) in modules.entries)
    structs.Module(slot: slot, moduleType: type),
];
