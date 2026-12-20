OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int frequencies_points;
input int delays_points;
input array[float, elements, frequencies_points] frequencies;
input array[duration, elements, delays_points] delays;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        // One qubit at a time: another's readout during the delay would turn this one's phase.
        barrier q;
        reset q[element];
        set_drive_frequency(frequencies[element, 0]) q[element];
        x90 q[element];
        delay[delays[element, point]] q[element];
        x90 q[element];
        measured[element * points + point] = measure q[element];
    }
}
