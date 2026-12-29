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

import 'package:qrace_control/qrace_control.dart';

import 'utils/checks.dart';
import 'utils/two_qubits.dart';

const program = '''
  include "stdgates.inc";
  qubit q;
  reset q;
  x q;
  bit c;
  c = measure q;
  output int[8] sign; sign = 1 - 2 * int(c);
  output float half; half = 0.5 * float(int(c));
  output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
  output bit copy; copy = c;
''';

Future<void> main() async {
  await test('The outputs are worked out from the bits of each shot', () async {
    final results = await runOnTwin(program, 5);
    final bits = [for (final bit in (results['c']!.values as Thresholded).bits) bit.toInt()];

    final outputs = await computeOutputs(program, results, 5);

    final sign = outputs['sign']!;
    expect(sign.kind == OutputType.int_ && sign.width == 8 && sign.shape.isEmpty);
    expect(sign.values.join(' ') == [for (final bit in bits) 1 - 2 * bit].join(' '), sign.values);
    expect(outputs['half']!.values.join(' ') == [for (final bit in bits) 0.5 * bit].join(' '));
    expect(outputs['pair']!.shape.join() == '2');
    expect(
      outputs['pair']!.values.join(' ') ==
          [
            for (final bit in bits) ...[bit, 2],
          ].join(' '),
    );
    expect(outputs['copy']!.values.join(' ') == [for (final bit in bits) bit == 1].join(' '));
    final error = await getThrown<ControlException>(() => computeOutputs(program, {}, 5));
    expect(error.kind == ErrorKind.invalidInput, error);
  });

  await test('The bits of a register are joined into a number a shot', () async {
    final results = {
      'c[0]': _makeBits([1, 0, 1]),
      'c[1]': _makeBits([0, 0, 1]),
    };

    expect((await joinBits(results, 'c')).join(' ') == '1 0 3');
    await getThrown<ControlException>(() => joinBits(results, 'd'));
  });
}

AcquisitionResult _makeBits(List<double> bits) {
  return AcquisitionResult(
    protocol: AcquisitionProtocol.thresholdedIqIntegration,
    binMode: BinMode.append,
    repetitions: bits.length,
    values: Thresholded(bits),
  );
}
