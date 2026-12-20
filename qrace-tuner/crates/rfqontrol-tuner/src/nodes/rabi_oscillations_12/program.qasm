OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input array[float, elements, points] mw_amplitudes;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        x q[element];
        drive_12(mw_amplitudes[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
