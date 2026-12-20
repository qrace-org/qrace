OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int ramsey_frequencies_points;
input int ramsey_delays_points;
input array[float, elements, ramsey_frequencies_points] ramsey_frequencies;
input array[duration, elements, ramsey_delays_points] ramsey_delays;

qubit[elements] q;
bit[elements * points] measured;

for int frequency in [0:ramsey_frequencies_points - 1] {
    for int delay_index in [0:ramsey_delays_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            x q[element];
            set_drive_frequency_12(ramsey_frequencies[element, frequency]) q[element];
            x90_12 q[element];
            delay[ramsey_delays[element, delay_index]] q[element];
            x90_12 q[element];
            measured[element * points + frequency * ramsey_delays_points + delay_index] = measure q[element];
        }
    }
}
