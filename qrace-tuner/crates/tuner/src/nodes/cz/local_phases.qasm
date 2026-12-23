OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

// The elements are the qubits of the couplers, each coupler's control then its target.
input int elements;
input int points;
input int swaps_points;
input int gate_modes_points;
input int local_phases_points;
input array[float, elements, swaps_points] swaps;
input array[float, elements, gate_modes_points] gate_modes;
input array[float, elements, local_phases_points] local_phases;
input int cz_frequencies_points;
input int cz_amplitudes_points;
input int cz_durations_points;
input array[float, elements, cz_frequencies_points] cz_frequencies;
input array[float, elements, cz_amplitudes_points] cz_amplitudes;
input array[duration, elements, cz_durations_points] cz_durations;

qubit[elements] q;
bit[elements * points] measured;

// A Ramsey of the target, or with a swap of the control, around the coupler's pulse or as long a wait, the
// other qubit in 0.
for int swap in [0:swaps_points - 1] {
    for int mode in [0:gate_modes_points - 1] {
        for int phase in [0:local_phases_points - 1] {
            for int pair in [0:elements / 2 - 1] {
                int control = 2 * pair;
                int target = control + 1;
                int ramsey = target - int(swaps[control, swap]);
                int point = (swap * gate_modes_points + mode) * local_phases_points + phase;
                reset q[control];
                reset q[target];
                x90 q[ramsey];
                barrier q[control], q[target];
                if (gate_modes[control, mode] > 0.5) {
                    set_cz_frequency(cz_frequencies[control, 0]) q[control], q[target];
                    cz_pulse(cz_amplitudes[control, 0], cz_durations[control, 0]) q[control], q[target];
                } else {
                    delay[cz_durations[control, 0]] q[control], q[target];
                }
                rxy(pi / 2, local_phases[ramsey, phase] * pi / 180) q[ramsey];
                measured[control * points + point] = measure q[control];
                measured[target * points + point] = measure q[target];
            }
        }
    }
}
