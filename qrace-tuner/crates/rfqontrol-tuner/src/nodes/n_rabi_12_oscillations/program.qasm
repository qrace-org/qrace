OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int X_repetitions_points;
input int mw_amplitudes_points;
input array[float, elements, X_repetitions_points] X_repetitions;
input array[float, elements, mw_amplitudes_points] mw_amplitudes;

qubit[elements] q;
bit[elements * points] measured;

for int row in [0:X_repetitions_points - 1] {
    for int point in [0:mw_amplitudes_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            x q[element];
            // Row 0 plays no pulses from 1 to 2: state 1, which the others are measured against.
            int repetition = 0;
            while (repetition < int(X_repetitions[element, row])) {
                drive_12(mw_amplitudes[element, point]) q[element];
                drive_12(mw_amplitudes[element, point]) q[element];
                repetition += 1;
            }
            measured[element * points + row * mw_amplitudes_points + point] = measure q[element];
        }
    }
}
