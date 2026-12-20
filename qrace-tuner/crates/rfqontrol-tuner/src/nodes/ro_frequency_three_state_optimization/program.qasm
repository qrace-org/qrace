OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int qubit_states_points;
input int ro_opt_frequencies_points;
input array[float, elements, qubit_states_points] qubit_states;
input array[float, elements, ro_opt_frequencies_points] ro_opt_frequencies;

qubit[elements] q;
bit[elements * points] measured;

for int row in [0:qubit_states_points - 1] {
    for int point in [0:ro_opt_frequencies_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            if (qubit_states[element, row] > 0.5) {
                x q[element];
            }
            if (qubit_states[element, row] > 1.5) {
                x_12 q[element];
            }
            set_readout_frequency(ro_opt_frequencies[element, point]) q[element];
            measured[element * points + row * ro_opt_frequencies_points + point] = measure q[element];
        }
    }
}
