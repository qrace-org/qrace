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


import Foundation

/// How a twin is started.
public struct TwinOptions: Sendable {
    /// The name the wiring gives the cluster: `cluster` if left out.
    public var cluster: String?
    /// The port the cluster listens on: a free one if left out.
    public var port: UInt16?
    /// What its noise starts from: the seed of the chip if left out.
    public var seed: UInt64?
    /// The module in a slot, where the wiring would have another. Any other slot the wiring names has the
    /// module it needs.
    public var modules: [Int: ModuleType]

    public init(
        cluster: String? = nil,
        port: UInt16? = nil,
        seed: UInt64? = nil,
        modules: [Int: ModuleType] = [:]
    ) {
        self.cluster = cluster
        self.port = port
        self.seed = seed
        self.modules = modules
    }

    func makeLayerOptions() throws -> RfqontrolTwinLayer.Options {
        let layerModules = try modules.map { slot, type in
            RfqontrolTwinLayer.Module(
                slot: try Checks.checkCount(slot, "a slot"),
                moduleType: RfqontrolTwinLayer.ModuleType(rawValue: type.rawValue)!
            )
        }
        return RfqontrolTwinLayer.Options(cluster: cluster, port: port ?? 0, seed: seed, modules: layerModules)
    }
}

/// A chip behind an emulated cluster and SPI racks, which are connected to as real ones are.
///
/// Call ``stop()`` once its instruments are used no more, as in `defer { twin.stop() }`. Without it, Swift may
/// stop the twin as soon as the program does not mention it any more, while a cluster is connected to it.
public final class Twin: @unchecked Sendable {
    /// Where the cluster listens, for ``Cluster/connect(to:timeout:)``.
    public let clusterAddress: String
    /// Where each SPI rack listens, by its name.
    public let rackAddresses: [String: String]
    /// None once it is stopped, which any task may do.
    private var handle: RfqontrolTwinLayer.RfqTwin?
    private let lock = NSLock()

    /// Starts a chip behind the instruments that the wiring names.
    public init(chip: Chip, wiring: Wiring, options: TwinOptions = TwinOptions()) throws {
        let layerOptions = try options.makeLayerOptions()
        let handle = try RfqontrolTwinLayer.start(chip: chip.handle, wiring: wiring.handle, options: layerOptions)
        let addresses = try RfqontrolTwinLayer.getAddresses(twin: handle)
        var rackAddresses: [String: String] = [:]
        for rack in addresses.racks {
            rackAddresses[rack.name!] = rack.address!
        }
        self.handle = handle
        self.rackAddresses = rackAddresses
        clusterAddress = addresses.cluster!
    }

    /// Stops the twin: its instruments take no more connections.
    public func stop() {
        lock.withLock { handle = nil }
    }
}
