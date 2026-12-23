OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

// The elements are the qubits of the couplers, each coupler's control then its target.
input int elements;
input int points;
input int cz_working_indices_points;
input int control_ons_points;
input int ramsey_phases_points;
input array[float, elements, cz_working_indices_points] cz_working_indices;
input array[float, elements, control_ons_points] control_ons;
input array[float, elements, ramsey_phases_points] ramsey_phases;
// The run's working point.
input int cz_frequencies_points;
input int cz_amplitudes_points;
input int cz_durations_points;
input array[float, elements, cz_frequencies_points] cz_frequencies;
input array[float, elements, cz_amplitudes_points] cz_amplitudes;
input array[duration, elements, cz_durations_points] cz_durations;

qubit[elements] q;
bit[elements * points] measured;

// A Ramsey of the target around the coupler's pulse, its control in 0 or in 1.
for int on in [0:control_ons_points - 1] {
    for int phase in [0:ramsey_phases_points - 1] {
        for int pair in [0:elements / 2 - 1] {
            int control = 2 * pair;
            int target = control + 1;
            int point = on * ramsey_phases_points + phase;
            reset q[control];
            reset q[target];
            x90 q[target];
            if (control_ons[control, on] > 0.5) {
                x q[control];
            }
            set_cz_frequency(cz_frequencies[control, 0]) q[control], q[target];
            cz_pulse(cz_amplitudes[control, 0], cz_durations[control, 0]) q[control], q[target];
            rxy(pi / 2, ramsey_phases[target, phase] * pi / 180) q[target];
            if (control_ons[control, on] > 0.5) {
                x q[control];
            }
            measured[control * points + point] = measure q[control];
            measured[target * points + point] = measure q[target];
        }
    }
}
