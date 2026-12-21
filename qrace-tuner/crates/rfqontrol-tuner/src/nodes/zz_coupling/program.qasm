OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

// The elements are the qubits of the couplers, each coupler's control then its target.
input int elements;
input int points;
input int spectator_states_points;
input int ramsey_frequencies_points;
input int ramsey_delays_points;
input array[float, elements, spectator_states_points] spectator_states;
input array[float, elements, ramsey_frequencies_points] ramsey_frequencies;
input array[duration, elements, ramsey_delays_points] ramsey_delays;

qubit[elements] q;
bit[elements * points] measured;

// A Ramsey of the control, the target in 0, after a pulse of no amplitude as long as its pi pulse, or in 1.
for int state in [0:spectator_states_points - 1] {
    for int frequency in [0:ramsey_frequencies_points - 1] {
        for int delay_index in [0:ramsey_delays_points - 1] {
            for int pair in [0:elements / 2 - 1] {
                int control = 2 * pair;
                int target = control + 1;
                int point = (state * ramsey_frequencies_points + frequency) * ramsey_delays_points + delay_index;
                reset q[control];
                reset q[target];
                rxy(spectator_states[control, state] * pi, 0) q[target];
                barrier q[control], q[target];
                set_drive_frequency(ramsey_frequencies[control, frequency]) q[control];
                x90 q[control];
                delay[ramsey_delays[control, delay_index]] q[control];
                x90 q[control];
                // Both are read out after the Ramsey: the target's readout would otherwise overlap it.
                barrier q[control], q[target];
                measured[control * points + point] = measure q[control];
                measured[target * points + point] = measure q[target];
            }
        }
    }
}
