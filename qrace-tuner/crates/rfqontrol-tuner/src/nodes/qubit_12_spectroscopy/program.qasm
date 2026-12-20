OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int spec_amplitudes_points;
input int spec_frequencies_points;
input array[float, elements, spec_amplitudes_points] spec_amplitudes;
input array[float, elements, spec_frequencies_points] spec_frequencies;

qubit[elements] q;
bit[elements * points] measured;

for int amplitude in [0:spec_amplitudes_points - 1] {
    for int frequency in [0:spec_frequencies_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            x q[element];
            set_drive_frequency_12(spec_frequencies[element, frequency]) q[element];
            spectroscopy_12(spec_amplitudes[element, amplitude]) q[element];
            measured[element * points + amplitude * spec_frequencies_points + frequency] = measure q[element];
        }
    }
}
