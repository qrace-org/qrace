// This code is part of rfqontrol-tuner.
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

/** The test chip, whose folder the tests run in. */

import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';
import {
  DeviceConfig,
  HardwareConfig,
  NodeConfig,
  Session,
  type SessionOptions,
} from '@placeholder/rfqontrol-tuner';

/** A dataset that was recorded on a real chip. */
export const RECORDED = '../../data/resonator_spectroscopy/20240904-151511-375';

/** Gives a function a twin of the chip, until the promise it returns is settled. */
export async function useTwin<T>(use: (twin: Twin) => Promise<T>): Promise<T> {
  const chip = Chip.fromFile('chip.toml');
  const wiring = Wiring.fromFile('wiring.toml');
  const twin = await Twin.start(chip, wiring, { cluster: 'cluster0' });
  try {
    return await use(twin);
  } finally {
    twin.stop();
  }
}

/** Gives a function a session on a twin of the chip, until the promise it returns is settled. */
export async function useSession<T>(
  use: (session: Session) => Promise<T>,
  options: Partial<SessionOptions> = {},
): Promise<T> {
  return useTwin(async (twin) => {
    const session = await openSession(twin.clusterAddress, options);
    try {
      return await use(session);
    } finally {
      session.close();
    }
  });
}

/** Opens a session on a cluster at an address. */
export async function openSession(address: string, options: Partial<SessionOptions> = {}): Promise<Session> {
  return Session.open({
    qubits: ['q06'],
    deviceConfig: DeviceConfig.fromFile('device_config.toml'),
    nodeConfig: NodeConfig.fromFile('node_config.toml'),
    hardwareConfig: HardwareConfig.fromFile('hardware.json'),
    clusters: { cluster0: address },
    ...options,
  });
}
