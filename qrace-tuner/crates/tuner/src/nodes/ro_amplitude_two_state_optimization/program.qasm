OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int ro_amplitudes_points;
input int qubit_states_points;
input int ro_frequencies_points;
// Each run's: its device file's measure reads out at this amplitude.
input array[float, elements, ro_amplitudes_points] ro_amplitudes;
input array[float, elements, qubit_states_points] qubit_states;
input array[float, elements, ro_frequencies_points] ro_frequencies;

qubit[elements] q;
bit[elements * points] measured;

for int row in [0:qubit_states_points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        if (qubit_states[element, row] > 0.5) {
            x q[element];
        }
        set_readout_frequency(ro_frequencies[element, 0]) q[element];
        measured[element * points + row] = measure q[element];
    }
}
