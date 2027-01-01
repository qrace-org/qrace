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

/** An SPI rack, mirroring `test_spirack.py` of the Python package. */

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { ControlError, SpiRack } from '@qrace/control';
import { startEmulator } from './utils/emulator.mts';

/** The address of the S4g of the emulated rack, and of its D5a. */
const S4G = 2;
const D5A = 4;

/** One coupler, on the S4g, with a quick ramp. */
const SPI_CONFIG = `
[q0_q1]
spi_module_number = 2
dac_name = "dac1"
ramp_rate = 1.0
ramp_max_step = 1e-3
`;

/**
 * Connects to an emulated rack of its own, and says what its two modules are. The rack is on a
 * serial port, or on a socket if it is given `--tcp-port`.
 */
async function connectToRack(...given: string[]) {
  using stack = new DisposableStack();
  const port = stack.use(await startEmulator('spirack', ...given)).address;
  const rack = stack.use(await SpiRack.connect(port, { timeout: 5 }));
  await rack.addSpiModule(S4G, 'S4g');
  await rack.addSpiModule(D5A, 'D5a');
  // What was started is stopped here if a line above throws, and by the test if none does.
  const started = stack.move();
  return { rack, port, [Symbol.dispose]: () => started.dispose() };
}

/** Connects to a rack that another connection has just let go of, which takes a moment. */
async function connectAgain(port: string): Promise<SpiRack> {
  for (let attempt = 0; ; attempt++) {
    try {
      return await SpiRack.connect(port, { timeout: 5 });
    } catch (error) {
      if (attempt === 50) {
        throw error;
      }
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
  }
}

/** Checks that a call is refused, with an error of a kind whose message has a text in it. */
async function assertRefused(call: Promise<unknown>, kind: string, text: string | RegExp) {
  await assert.rejects(call, (error) => {
    assert.ok(error instanceof ControlError, String(error));
    assert.equal(error.kind, kind);
    const isThere = typeof text === 'string' ? error.message.includes(text) : text.test(error.message);
    assert.ok(isThere, `${error.message} has no ${text}`);
    return true;
  });
}

test('a current and a voltage are set and read back', async () => {
  using connected = await connectToRack();
  const { rack } = connected;

  await rack.setCurrent(S4G, 1, 12.5e-3);
  await rack.setVoltage(D5A, 9, -1.0);

  assert.ok(Math.abs((await rack.getCurrent(S4G, 1)) - 12.5e-3) < 1e-12);
  assert.equal(await rack.getVoltage(D5A, 9), -1.0);
  assert.equal(await rack.getCurrent(S4G, 0), 0);
  assert.deepEqual(await rack.getModules(), new Map([[S4G, 'S4g'], [D5A, 'D5a']]));
});

test("a coupler's current is set by its name", async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  await rack.addCouplers(SPI_CONFIG);

  await rack.setCouplerCurrent('q0_q1', 1.5e-3);

  const current = await rack.getCouplerCurrent('q0_q1');
  assert.ok(Math.abs(current - 1.5e-3) < 1e-6);
  assert.equal(await rack.getCurrent(S4G, 1), current);
  await assertRefused(rack.setCouplerCurrent('q0_q1', 4e-3), 'invalid input', 'the max_current of q0_q1');
});

test('the controller reports its version, temperature and batteries', async () => {
  using connected = await connectToRack();
  const { rack } = connected;

  const { positive, negative } = await rack.getBatteryVoltages();

  assert.equal(await rack.getFirmwareVersion(), 'v1.0');
  assert.equal(await rack.getTemperature(), 25.0);
  assert.ok(Math.abs(positive - 6.0) < 2e-3 && Math.abs(negative + 6.0) < 2e-3);
});

test('a span changes and keeps the value', async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  await rack.setVoltage(D5A, 0, 1.5);

  await rack.setSpan(D5A, 0, 'range_2V_bi');

  assert.equal(await rack.getSpan(D5A, 0), 'range_2V_bi');
  assert.equal(await rack.getVoltage(D5A, 0), 1.5);
  assert.equal(await rack.getStepsize(D5A, 0), 4.0 / 2 ** 18);
  assert.equal(await rack.getSpan(S4G, 0), 'range_max_bi');
  assert.equal(await rack.getStepsize(S4G, 0), 0.1 / 2 ** 18);
});

test('a ramp takes its time and does not hold the event loop', async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  await rack.setRamp(D5A, 2, { rate: 10.0, maxStep: 0.1 });
  let ticks = 0;
  const ticking = setInterval(() => ticks++, 10);

  const start = performance.now();
  await rack.setVoltage(D5A, 2, 3.0);
  const elapsed = performance.now() - start;
  clearInterval(ticking);

  // 3 V at 10 V/s.
  assert.ok(elapsed >= 300 && elapsed < 3000, `${elapsed} ms`);
  assert.ok(ticks > 5, `${ticks} ticks`);
  assert.equal(await rack.getVoltage(D5A, 2), 3.0);
  assert.deepEqual(await rack.getRamp(D5A, 2), { rate: 10.0, maxStep: 0.1 });
  assert.equal(await rack.getRamp(D5A, 3), undefined);
  await rack.clearRamp(D5A, 2);
  assert.equal(await rack.getRamp(D5A, 2), undefined);
});

test('a ramp is stopped while it is under way', async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  // 40 mA at 20 mA a second: two seconds.
  await rack.setRamp(S4G, 0, { rate: 20e-3, maxStep: 1e-4 });
  assert.equal(rack.isRamping(), false);
  rack.stopRamp(); // with no ramp under way: the next one is not stopped by it

  const start = performance.now();
  const ramping = rack.setCurrent(S4G, 0, 40e-3);
  while (!rack.isRamping() && performance.now() - start < 5000) {
    await new Promise((resolve) => setTimeout(resolve, 1));
  }
  setTimeout(() => rack.stopRamp(), 60);

  await assertRefused(ramping, 'stopped', 'stopped: the ramp of dac 0 of module 2 to 0.04 A was stopped');
  assert.ok(performance.now() - start < 1000);
  assert.equal(rack.isRamping(), false);
  const current = await rack.getCurrent(S4G, 0);
  assert.ok(current > 0 && current < 10e-3, `${current} A`);
  // The rack is as usable as before.
  await rack.clearRamp(S4G, 0);
  await rack.setCurrent(S4G, 0, 0);
  assert.equal(await rack.getCurrent(S4G, 0), 0);
});

test('a rack that is closed during a ramp still sees the ramp and stops it', async () => {
  using connected = await connectToRack('--tcp-port', '0');
  const { rack, port } = connected;
  // 40 mA at 20 mA a second: two seconds.
  await rack.setRamp(S4G, 0, { rate: 20e-3, maxStep: 1e-4 });
  const start = performance.now();
  const ramping = rack.setCurrent(S4G, 0, 40e-3);
  const waiting = rack.getCurrent(S4G, 0);
  while (!rack.isRamping() && performance.now() - start < 5000) {
    await new Promise((resolve) => setTimeout(resolve, 1));
  }

  rack.close();

  await assertRefused(rack.getCurrent(S4G, 0), 'invalid input', 'the rack is closed');
  assert.equal(rack.isRamping(), true);
  setTimeout(() => rack.stopRamp(), 60);
  await assertRefused(ramping, 'stopped', 'stopped: the ramp of dac 0 of module 2 to 0.04 A was stopped');
  await assertRefused(waiting, 'invalid input', 'the rack is closed');
  assert.ok(performance.now() - start < 1000);
  assert.equal(rack.isRamping(), false);
  // The port is free once the call has ended.
  using again = await connectAgain(port);
  await again.addSpiModule(S4G, 'S4g');
  const current = await again.getCurrent(S4G, 0);
  assert.ok(current > 0 && current < 20e-3, `${current} A`);
});

test('every DAC goes to zero', async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  await rack.setCurrent(S4G, 3, -20e-3);
  await rack.setVoltage(D5A, 15, 3.5);

  await rack.setDacsZero();

  assert.equal(await rack.getCurrent(S4G, 3), 0);
  assert.equal(await rack.getVoltage(D5A, 15), 0);
});

test('a rack on a socket keeps what it was set to between connections, and takes one at a time', async () => {
  using connected = await connectToRack('--tcp-port', '0');
  const { rack, port } = connected;
  await rack.setCurrent(S4G, 1, 5e-3);

  await assertRefused(SpiRack.connect(port), 'connection', 'a rack takes one connection at a time');
  rack.close();
  using again = await SpiRack.connect(port);
  await again.addSpiModule(S4G, 'S4g');

  assert.ok(Math.abs((await again.getCurrent(S4G, 1)) - 5e-3) < 1e-6);
});

test('a set to an address with no module is a protocol error', async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  await rack.addSpiModule(9, 'S4g');

  await assertRefused(rack.setCurrent(9, 0, 1e-3), 'protocol', 'is an S4g at address 9');
});

test('what cannot be done is invalid input', async () => {
  using connected = await connectToRack();
  const { rack } = connected;
  const refused: [() => Promise<unknown>, string | RegExp][] = [
    [() => rack.getCurrent(9, 0), 'no module was added at address 9'],
    [() => rack.setVoltage(D5A, 16, 0), 'a D5a has dacs 0 to 15, not 16'],
    [() => rack.addSpiModule(S4G, 'S4g'), 'module 2 was already added, as an S4g'],
    [() => rack.setSpan(S4G, 0, 'range_4V_bi'), "'range_4V_bi' is a span of a D5a; module 2 is an S4g"],
    [() => rack.setRamp(S4G, 0, { rate: 0, maxStep: 1e-3 }), "the 'rate' of a ramp is above 0, not 0"],
    [() => rack.setCurrent(-1, 0, 0), 'module is not a whole number from 0 to 255'],
    [() => rack.setCurrent(S4G, 0, NaN), 'NaN A is outside the span of dac 0 of module 2'],
    [() => rack.setCurrent(S4G, 0, 'much' as never), /f64/],
    [() => rack.setRamp(S4G, 0, { rate: 1, max_step: 0.1 } as never), "ramp has no 'max_step'"],
    [() => rack.addSpiModule(5, 'S4G' as never), 'the type of a module is one of S4g, D5a'],
    [() => rack.setSpan(S4G, 0, 1 as never), 'a span is one of range_max_uni'],
  ];

  for (const [call, text] of refused) {
    await assertRefused(call(), 'invalid input', text);
  }
});

test('a port that is not there is a connection error', async () => {
  await assertRefused(SpiRack.connect('/dev/qrace-control-no-such-port'), 'connection', 'qrace-control-no-such-port');
  await assertRefused(SpiRack.connect('socket://127.0.0.1'), 'connection', "cannot connect to 'socket://127.0.0.1'");
});

test('a closed rack is refused', async () => {
  using connected = await connectToRack();
  const { rack, port } = connected;
  rack.close();
  rack.close();

  await assertRefused(rack.getTemperature(), 'invalid input', 'the rack is closed');
  await assertRefused(SpiRack.connect(port, { timeout: -1 }), 'invalid input', 'timeout');
});
