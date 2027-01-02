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

import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { setFlagsFromString } from 'node:v8';
import { runInNewContext } from 'node:vm';

import { analyse, Limits, type NodeRun, readDataset, type Session, type SessionOptions, SpiConfig } from '@qrace/tuner';
import { openSession, useSession, useTwin } from './utils/two-transmons.mts';

const RESONATOR = 'resonator_spectroscopy';
const RABI_NODES = [RESONATOR, 'qubit_01_spectroscopy', 'rabi_oscillations'];
/** Where no cluster listens. */
const NOWHERE = '127.0.0.1:1';

test('a qubit is tuned, and each node is told as it starts and as it ends', async () => {
  await useSession(async (session) => {
    const told: string[] = [];

    const runs = await session.tune('rabi_oscillations', ({ node, elements, run }) => {
      assert.deepEqual(elements, ['q06']);
      told.push(`${run ? 'end' : 'start'} ${node}`);
    });

    assert.deepEqual(runs.map((run) => run.node), RABI_NODES);
    assert.deepEqual(told, RABI_NODES.flatMap((node) => [`start ${node}`, `end ${node}`]));
    const frequency = runs[1]!.fits.get('q06')!.get('frequency')!;
    assert.ok(Math.abs(frequency.value - 4.8e9) < 1e6, `${frequency.value}`);
    const state = JSON.parse((await session.getDeviceState()).toJson());
    assert.equal(state.cs.q06.rabi_oscillations, 'calibrated');
    assert.match(await session.getDeviceFile(), /defcal/);
  });
});

test('a tune waits for the promise of the function it tells', async () => {
  await useSession(async (session) => {
    let isTelling = false;

    await session.tune(RESONATOR, async () => {
      assert.ok(!isTelling, 'the tune went on');
      isTelling = true;
      await sleep(50);
      isTelling = false;
    });

    assert.ok(!isTelling, 'the tune ended');
  });
});

test('what a node measured is complex, with a value for each point of its axes', async () => {
  await useSession(async (session) => {
    const variable = (await session.runNode(RESONATOR)).dataset.variables.get('yq06')!;

    assert.ok(variable.isComplex);
    assert.equal(typeof variable.values[0]!.re, 'number');
    assert.equal(typeof variable.values[0]!.im, 'number');
    assert.equal(variable.values.length, variable.shape.reduce((product, length) => product * length));
    assert.equal(variable.shape.length, variable.axes.length);
  });
});

test('what a session records is analysed to the same fits', async () => {
  await useOutput(async (output) => {
    const run = await useSession((session) => session.runNode(RESONATOR), { output });

    const folder = findDatasets(output)[0]!;
    assert.deepEqual(await readDataset(folder), run.dataset);
    assert.deepEqual(await analyse(RESONATOR, folder, 'q06'), run.fits.get('q06'));
  });
});

test('a session starts from what an earlier one found', async () => {
  const start = await useSession(async (session) => {
    await session.tune(RESONATOR);
    return session.getDeviceState();
  });

  const runs = await useSession((session) => session.tune('qubit_01_spectroscopy'), { start });

  assert.deepEqual(runs.map((run) => run.node), ['qubit_01_spectroscopy']);
});

test('nodes run in the order given', async () => {
  const nodes = [RESONATOR, 'qubit_01_spectroscopy', RESONATOR];

  const runs = await useSession((session) => session.runNodes(nodes));

  assert.deepEqual(runs.map((run) => run.node), nodes);
});

test('a node runs after those it is told to', async () => {
  const dependsOn = { qubit_01_spectroscopy: [] };

  const runs = await useSession((session) => session.tune('qubit_01_spectroscopy'), { dependsOn });

  assert.deepEqual(runs.map((run) => run.node), ['qubit_01_spectroscopy']);
});

test('a stopped tune is rejected, and the session goes on', async () => {
  await useSession(async (session) => {
    const tuning = session.tune('rabi_oscillations', ({ run }) => {
      if (run) {
        session.stop();
      }
    });

    await assert.rejects(tuning, { kind: 'stopped' });
    assert.ok((await session.runNode(RESONATOR)).fits.has('q06'));
  });
});

test('a tune is stopped from outside of it', async () => {
  await useSession(async (session) => {
    let tuning: Promise<unknown> | undefined;
    await new Promise<void>((resolve) => {
      tuning = session.tune('rabi_oscillations', () => resolve());
    });

    session.stop();

    await assert.rejects(tuning!, { kind: 'stopped' });
  });
});

test('what the function a tune tells throws ends the tune', async () => {
  await useSession(async (session) => {
    const enough = new RangeError('enough');

    await assert.rejects(session.tune('rabi_oscillations', () => { throw enough; }), enough);
    await assert.rejects(session.tune('rabi_oscillations', () => Promise.reject(enough)), enough);

    assert.ok((await session.runNode(RESONATOR)).fits.has('q06'));
  });
});

test('a tune that is left early has run its node in hand', async () => {
  await useOutput(async (output) => {
    const leave = () => { throw new RangeError('enough'); };

    await useSession(async (session) => {
      await assert.rejects(session.tune('rabi_oscillations', leave), RangeError);
      assert.equal(findDatasets(output).length, 1);
    }, { output });
  });
});

test('a call on the session from the function a tune tells is refused at once', async () => {
  await useSession(async (session) => {
    const refusal = { kind: 'invalid input', message: /in a tune/ };

    const runs = await session.tune(RESONATOR, async () => {
      await assert.rejects(session.runNode(RESONATOR), refusal);
      await assert.rejects(session.tune(RESONATOR), refusal);
      await assert.rejects(session.getDeviceState(), refusal);
    });

    assert.equal(runs.length, 1);
  });
});

test('the event loop goes on while a node runs, and a call waits for the one before it', async () => {
  await useSession(async (session) => {
    let tickCount = 0;
    const ticker = setInterval(() => tickCount++, 1);

    const runs = await Promise.all([session.runNode(RESONATOR), session.runNode(RESONATOR)]);
    clearInterval(ticker);

    assert.deepEqual(runs.map((run) => run.node), [RESONATOR, RESONATOR]);
    assert.ok(tickCount > 20, `${tickCount} ticks`);
  });
});

test('a node that is not known is refused, saying so', async () => {
  await useSession(async (session) => {
    await assert.rejects(session.tune('rabi'), { kind: 'invalid input', message: /rabi/ });
  });
});

test('a cluster that is not there is a connection error', async () => {
  await assert.rejects(openSession(NOWHERE), { kind: 'connection' });
});

test('a tune is stopped as its session is closed', async () => {
  await useSession(async (session) => {
    const nodes = new Set<string>();
    const tuning = session.tune('rabi_oscillations', ({ node }) => {
      nodes.add(node);
      session.close();
    });

    await assert.rejects(tuning, { kind: 'stopped' });
    assert.deepEqual([...nodes], [RESONATOR]);
  });
});

test('a tune is stopped by a stop or a close right after the call', async () => {
  const stop = (session: Session) => session.stop();
  const close = (session: Session) => session.close();
  const stopAndClose = (session: Session) => { session.stop(); session.close(); };
  for (const end of [stop, close, stopAndClose]) {
    await useSession(async (session) => {
      const nodes = new Set<string>();
      const tuning = session.tune('rabi_oscillations', ({ node }) => { nodes.add(node); });

      end(session);

      await assert.rejects(tuning, { kind: 'stopped' });
      assert.ok(nodes.size <= 1, `${nodes.size} nodes ran`);
    });
  }
});

test('the calls made before a session is closed are done, and one made after is refused', async () => {
  await useSession(async (session) => {
    const running = session.runNode(RESONATOR);
    const reading = Promise.all([session.getDeviceState(), session.getDeviceFile()]);

    session.close();

    const refused = session.getDeviceFile();
    await assert.rejects(refused, { kind: 'invalid input', message: /the session is closed/ });
    assert.ok((await running).fits.has('q06'));
    const [state, file] = await reading;
    assert.match(state.toJson(), /q06/);
    assert.match(file, /defcal/);
  });
});

test('a device file asked for right before the session is closed is given', async () => {
  await useSession(async (session) => {
    const reading = session.getDeviceFile();

    session.close();

    assert.match(await reading, /defcal/);
  });
});

test('a closed session is refused, and closing it again does nothing', async () => {
  await useSession(async (session) => {
    const refusal = { kind: 'invalid input', message: /the session is closed/ };
    session.close();

    await assert.rejects(session.runNode(RESONATOR), refusal);
    assert.throws(() => session.stop(), refusal);
    session.close();
  });
});

// JavaScript closes a session once nothing holds it, and a session that is closed stops its tune.
test('a session that nothing else holds goes through its tune', async () => {
  setFlagsFromString('--expose-gc');
  const collectGarbage = runInNewContext('gc') as () => void;
  await useTwin(async (twin) => {
    const tuning = openSession(twin.clusterAddress).then((session) =>
      session.tune('rabi_oscillations', async () => {
        collectGarbage();
        await sleep(50);
      }));

    const runs = await tuning;

    assert.deepEqual(runs.map((run) => run.node), RABI_NODES);
  });
});

test('an SPI configuration and the port of its rack are refused without each other', async () => {
  const spiConfig = SpiConfig.fromFile('spi_config.toml');
  const refusal = { kind: 'invalid input', message: /spiPort/ };

  await assert.rejects(openSession(NOWHERE, { spiConfig }), refusal);
  await assert.rejects(openSession(NOWHERE, { spiPort: 'socket://localhost:1' }), refusal);
});

test('an argument that cannot be used is refused by its name', async () => {
  const wrongOptions = {
    qubits: 'q06',
    couplers: [3],
    clusters: new Map(),
    deviceConfig: {},
    nodeConfig: null,
    start: 'state',
    output: 3,
    timeout: 0,
    dependsOn: { t1: 't2' },
    limits: {},
    qubit: 'q06',
  };

  for (const [name, value] of Object.entries(wrongOptions)) {
    const refusal = { kind: 'invalid input', message: new RegExp(name) };
    await assert.rejects(openSession(NOWHERE, { [name]: value }), refusal);
  }
  for (const timeout of [-1, NaN, Infinity, '60']) {
    await assert.rejects(openSession(NOWHERE, { timeout: timeout as number }), /timeout/);
  }
  await useSession(async (session) => {
    await assert.rejects(session.tune(3 as never), /target/);
    await assert.rejects(session.runNodes(RESONATOR as never), /nodes/);
    await assert.rejects(session.runNode(null as never), /node/);
    await assert.rejects(session.tune(RESONATOR, 'told' as never), /onProgress/);
  });
});

test('a program and a current beyond a limit fail before they are played or set', async () => {
  const within = await runLimited('readout = 1.0', 'readout = 1.0', RESONATOR);

  assert.equal(within.failures.size, 0);
  await assert.rejects(runLimited('readout = 1.0', 'readout = 0.01', RESONATOR), {
    kind: 'invalid input',
    message: /max_amplitude/,
  });
  await assert.rejects(
    runLimited('max_current = 3e-3', 'max_current = 1e-6', 'resonator_spectroscopy_vs_current'),
    { kind: 'invalid input', message: /max_current/ },
  );
});

test("a CZ is tuned, and the seed file of the backend holds it", async () => {
  await useCouplerSession(async (session) => {
    const runs = await session.tune('cz_local_phases');

    assert.equal(runs.at(-1)!.node, 'cz_local_phases');
    const state = await session.getDeviceState();
    assert.equal(JSON.parse(state.toJson()).cs.q06_q07.cz_local_phases, 'calibrated');
    assert.match(await session.getDeviceFile(), /defcal cz/);
    assert.match(state.toCalibrationSeed(), /full_name = "q06_q07"[^[]*cz_pulse_duration_constant = /);
  });
});

test('a node of couplers that runs alone is stopped at once', async () => {
  await useCouplerSession(async (session) => {
    await session.tune(RESONATOR);
    const running = session.runNode('resonator_spectroscopy_vs_current');
    const refusal = assert.rejects(running, { kind: 'stopped' });
    await sleep(1000);

    const start = performance.now();
    session.stop();
    const duration = performance.now() - start;

    assert.ok(duration < 100, `stop took ${duration} ms`);
    await refusal;
  });
});

/** Runs a node on the chip's limits, with one of them replaced by a lower one. */
async function runLimited(limit: string, lower: string, node: string): Promise<NodeRun> {
  const limits = Limits.fromToml(readFileSync('limits.toml', 'utf8').replace(limit, lower));
  return useCouplerSession((session) => session.runNode(node), { limits });
}

/** Gives a function a folder for what a session records, until the promise it returns is settled. */
async function useOutput(use: (output: string) => Promise<void>): Promise<void> {
  const output = mkdtempSync(join(tmpdir(), 'qrace-tuner-'));
  try {
    await use(output);
  } finally {
    rmSync(output, { recursive: true });
  }
}

/** The folder of each dataset recorded below a folder. */
function findDatasets(output: string): string[] {
  const files = readdirSync(output, { recursive: true, encoding: 'utf8' });
  return files.filter((file) => file.endsWith('dataset.json')).map((file) => join(output, dirname(file)));
}

/** Gives a function a session with a coupler. */
async function useCouplerSession<T>(
  use: (session: Session) => Promise<T>,
  options: Partial<SessionOptions> = {},
): Promise<T> {
  return useTwin(async (twin) => {
    using session = await openSession(twin.clusterAddress, {
      qubits: ['q06', 'q07'],
      couplers: ['q06_q07'],
      spiConfig: SpiConfig.fromFile('spi_config.toml'),
      spiPort: twin.rackAddresses.get('spi')!,
      ...options,
    });
    return await use(session);
  });
}
