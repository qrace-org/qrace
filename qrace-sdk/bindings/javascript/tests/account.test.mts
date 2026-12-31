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
import { after, before, test } from 'node:test';

import { Provider, type Backend } from 'qrace';

import { newBellPair } from './utils/circuits.mts';
import { startStandIn, type StandIn } from './utils/stand-in.mts';

let standIn: StandIn;
let provider: Provider;
let backend: Backend;

before(async () => {
  standIn = await startStandIn();
  provider = new Provider(standIn.url, 'app-token');
  backend = await provider.getBackend('sim_3q');
});

after(async () => {
  await standIn.stop();
});

test('a backend is booked and the booking moved and cancelled', async () => {
  const id = await backend.createBooking(getTime(10), getTime(11));
  await backend.changeBooking(id, getTime(12), getTime(13));
  const mine = await backend.myBookings();
  const all = await backend.bookings();
  await backend.cancelBooking(id);

  assert.deepEqual(mine, [{ id, userId: 'ada', startsAt: getTime(12), endsAt: getTime(13) }]);
  assert.equal(all.length, 2);
  assert.deepEqual([all[0]!.userId, all[0]!.startsAt], ['', getTime(9)]);
  assert.deepEqual(await backend.myBookings(), []);
  // From 9 to 10, someone else has booked it.
  await assert.rejects(
    backend.createBooking(getTime(9), getTime(10)),
    /another booking is in the way/,
  );
});

test('the rules for bookings are read', async () => {
  assert.deepEqual(await backend.bookingRules(), {
    minLength: 60,
    maxLength: 7200,
    maxPerDay: 4,
    maxIdleTime: 300,
    maxDaysAhead: 14,
  });
});

test('the projects of a user are listed with the time left', async () => {
  const [personal, shared, ...others] = await provider.projects();

  assert.equal(others.length, 0);
  assert.equal(personal!.isPersonal, true);
  assert.deepEqual(shared, {
    id: 'project-2',
    name: 'Qubit physics',
    description: 'Coherence of new chips',
    isPersonal: false,
    isActive: false,
    isPulseAllowed: true,
    qpuSeconds: -1.5,
  });
});

test('time is asked for and the answer read', async () => {
  const id = await provider.createTimeRequest('project-2', 7200, 'One more sweep');

  const [pending, granted, ...others] = await provider.requests();
  assert.equal(others.length, 0);
  assert.deepEqual(
    [pending!.id, pending!.reason, pending!.status],
    [id, 'One more sweep', 'pending'],
  );
  assert.deepEqual(granted, {
    id: 'granted-request',
    kind: 'time',
    projectName: 'Qubit physics',
    qpuSeconds: 3600,
    reason: 'A sweep of all couplers',
    status: 'granted',
    answer: 'Half of it for now',
    grantedQpuSeconds: 1800,
    createdAt: new Date('2026-12-28T10:00:00Z'),
  });
});

test('a job takes the time of the project it names', async () => {
  const job = await backend.run(newBellPair(), { projectId: 'project-1' });

  assert.equal(await job.wait(), 'done');
  await assert.rejects(
    backend.run(newBellPair(), { projectId: 'project-3' }),
    /there is no such project/,
  );
});

/** An hour of 1 January 2100, in UTC. */
function getTime(hour: number): Date {
  return new Date(Date.UTC(2100, 0, 1, hour));
}
