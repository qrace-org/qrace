OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input array[float, elements, points] qubit_states;

qubit[elements] q;
bit[elements * points] measured;

for int row in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        if (qubit_states[element, row] > 0.5) {
            x q[element];
        }
        if (qubit_states[element, row] > 1.5) {
            x_12 q[element];
        }
        measured[element * points + row] = measure q[element];
    }
}
