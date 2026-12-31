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

import 'package:qrace/qrace.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';
import 'utils/stand_in.dart';

Future<void> main() async {
  final standIn = await StandIn.start();
  try {
    await runTests(Provider(standIn.url, token: 'app-token'));
  } finally {
    await standIn.stop();
  }
}

Future<void> runTests(Provider provider) async {
  final backend = await provider.getBackend('sim_3q');

  await test('A backend is booked and the booking moved and cancelled', () async {
    final id = await backend.createBooking(getTime(10), getTime(11));
    await backend.changeBooking(id, getTime(12), getTime(13));
    final mine = (await backend.myBookings()).single;
    final all = await backend.bookings();
    await backend.cancelBooking(id);

    expectSame([mine.id, mine.userId, mine.startsAt, mine.endsAt], [id, 'ada', getTime(12), getTime(13)]);
    expectSame([all.length, all.first.userId, all.first.startsAt], [2, '', getTime(9)]);
    expectSame(await backend.myBookings(), <Booking>[]);
    // From 9 to 10, someone else has booked it.
    final taken = await getThrown<QraceException>(() => backend.createBooking(getTime(9), getTime(10)));
    expectSame(taken.kind, ErrorKind.invalidInput);
    expect(taken.message.contains('another booking is in the way'), taken.message);
  });

  await test('The rules for bookings are read', () async {
    final rules = await backend.bookingRules();

    expectSame([rules.minLength, rules.maxLength], [const Duration(minutes: 1), const Duration(hours: 2)]);
    expectSame([rules.maxPerDay, rules.maxIdleTime], [4, const Duration(minutes: 5)]);
    expectSame(rules.maxDaysAhead, 14);
  });

  await test('The projects of a user are listed with the time left', () async {
    final projects = await provider.projects();

    expectSame([for (final project in projects) project.isPersonal], [true, false]);
    final shared = projects.last;
    expectSame(
      [shared.id, shared.name, shared.description],
      ['project-2', 'Qubit physics', 'Coherence of new chips'],
    );
    expectSame([shared.isActive, shared.isPulseAllowed, shared.qpuSeconds], [false, true, -1.5]);
  });

  await test('Time is asked for and the answer read', () async {
    final id = await provider.createTimeRequest('project-2', 7200, 'One more sweep');

    final requests = await provider.requests();
    expectSame(requests.length, 2);
    final pending = requests.first;
    expectSame([pending.id, pending.reason, pending.status], [id, 'One more sweep', RequestStatus.pending]);
    final granted = requests.last;
    expectSame([granted.kind, granted.projectName, granted.qpuSeconds], ['time', 'Qubit physics', 3600.0]);
    expectSame([granted.status, granted.answer], [RequestStatus.granted, 'Half of it for now']);
    expectSame([granted.grantedQpuSeconds, granted.createdAt], [1800.0, DateTime.utc(2026, 12, 28, 10)]);
  });

  await test('A job takes the time of the project it names', () async {
    final job = await backend.run(makeBellPair(), projectId: 'project-1');

    expectSame(await job.wait(), JobStatus.done);
    final refused = await getThrown<QraceException>(
      () => backend.run(makeBellPair(), projectId: 'project-3'),
    );
    expect(refused.message.contains('there is no such project'), refused.message);
  });
}

/// An hour of 1 January 2100, in UTC.
DateTime getTime(int hour) => DateTime.utc(2100, 1, 1, hour);
