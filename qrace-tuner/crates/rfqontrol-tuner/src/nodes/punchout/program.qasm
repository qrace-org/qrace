OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int ro_amplitudes_points;
input int ro_frequencies_points;
// Each run's: its device file's measure reads out at this amplitude.
input array[float, elements, ro_amplitudes_points] ro_amplitudes;
input array[float, elements, ro_frequencies_points] ro_frequencies;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:ro_frequencies_points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        set_readout_frequency(ro_frequencies[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
