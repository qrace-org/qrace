OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input array[duration, elements, points] delays;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        // One qubit at a time: another's readout during the delay would turn this one's phase.
        barrier q;
        reset q[element];
        x90 q[element];
        delay[delays[element, point] / 2] q[element];
        x q[element];
        delay[delays[element, point] / 2] q[element];
        x90 q[element];
        measured[element * points + point] = measure q[element];
    }
}
