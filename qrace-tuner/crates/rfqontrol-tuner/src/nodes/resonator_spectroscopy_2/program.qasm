OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input array[float, elements, points] ro_frequencies;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        x q[element];
        x_12 q[element];
        set_readout_frequency(ro_frequencies[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
