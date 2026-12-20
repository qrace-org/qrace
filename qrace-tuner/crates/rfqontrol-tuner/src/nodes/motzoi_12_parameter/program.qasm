OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int X_repetitions_points;
input int mw_motzois_points;
input array[float, elements, X_repetitions_points] X_repetitions;
input array[float, elements, mw_motzois_points] mw_motzois;

qubit[elements] q;
bit[elements * points] measured;

for int row in [0:X_repetitions_points - 1] {
    for int point in [0:mw_motzois_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            x q[element];
            // Row 0 plays no pulses from 1 to 2: state 1, which the others are measured against.
            int repetition = 0;
            while (repetition < int(X_repetitions[element, row])) {
                rxy_motzoi_12(pi, 0, mw_motzois[element, point]) q[element];
                rxy_motzoi_12(pi, pi, mw_motzois[element, point]) q[element];
                repetition += 1;
            }
            measured[element * points + row * mw_motzois_points + point] = measure q[element];
        }
    }
}
