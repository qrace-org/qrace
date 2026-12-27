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

import 'chip.dart';
import 'generated/rfqontrol_twin/api.dart' as layer;

/// A chip behind an emulated cluster and SPI racks, which are connected to as real ones are.
///
/// Call [stop] once its instruments are used no more. A twin that nothing holds any more is stopped too, so keep
/// it for as long as a cluster is connected to it.
final class Twin {
  Twin._(this._handle, this.clusterAddress, this.rackAddresses);

  /// Starts a chip behind the instruments that the wiring names.
  ///
  /// [cluster] is the name the wiring gives the cluster: `cluster` if left out. The cluster listens on [port], or
  /// on a free one. The noise starts from [seed], or from that of the chip. [modules] are those of the slots that
  /// have another than the wiring would give them.
  static Future<Twin> start(
    Chip chip,
    Wiring wiring, {
    String? cluster,
    int port = 0,
    int? seed,
    Map<int, layer.ModuleType> modules = const {},
  }) async {
    final options = layer.Options(
      cluster: cluster,
      port: port,
      seed: seed,
      modules: [
        for (final MapEntry(key: slot, value: type) in modules.entries)
          layer.Module(slot: slot, moduleType: type),
      ],
    );
    final handle = await layer.start(getChipHandle(chip), getWiringHandle(wiring), options);
    final addresses = layer.getAddresses(handle);
    final racks = {for (final rack in addresses.racks) rack.name!: rack.address!};
    return Twin._(handle, addresses.cluster!, racks);
  }

  final layer.RfqTwin _handle;

  /// Where the cluster listens, for `Cluster.connect`.
  final String clusterAddress;

  /// Where each SPI rack listens, by its name.
  final Map<String, String> rackAddresses;

  /// Stops the twin: its instruments take no more connections.
  Future<void> stop() => _handle.close();
}
