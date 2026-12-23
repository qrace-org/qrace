OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

// The elements are the qubits of the couplers, each coupler's control then its target.
input int elements;
input int points;
input int cz_frequencies_points;
input int cz_amplitudes_points;
input array[float, elements, cz_frequencies_points] cz_frequencies;
input array[float, elements, cz_amplitudes_points] cz_amplitudes;
input int cz_durations_points;
input array[duration, elements, cz_durations_points] cz_durations;

qubit[elements] q;
bit[elements * points] measured;

// Both qubits excited, then the coupler's pulse of half a CZ, of each amplitude at the run's frequency.
for int point in [0:points - 1] {
    for int pair in [0:elements / 2 - 1] {
        int control = 2 * pair;
        int target = control + 1;
        reset q[control];
        reset q[target];
        x q[control];
        x q[target];
        set_cz_frequency(cz_frequencies[control, 0]) q[control], q[target];
        cz_pulse(cz_amplitudes[control, point], cz_durations[control, 0]) q[control], q[target];
        measured[control * points + point] = measure q[control];
        measured[target * points + point] = measure q[target];
    }
}
