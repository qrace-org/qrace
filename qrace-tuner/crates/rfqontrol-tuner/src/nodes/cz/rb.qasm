OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

// The elements are the qubits of the couplers, each coupler's control then its target. A run plays one
// sequence of each coupler's: its steps, each a CZ or a turn of each qubit's, then each qubit measured.
input int elements;
input int points;
input int seeds_points;
input int interleaved_cliffords_points;
input int number_of_cliffords_points;
input array[float, elements, seeds_points] seeds;
input array[float, elements, interleaved_cliffords_points] interleaved_cliffords;
input array[float, elements, number_of_cliffords_points] number_of_cliffords;
// Each qubit's turns, and where each step's end; a step whose kind is 1 is a CZ, its turns none.
input int rxy_thetas_points;
input int rxy_phis_points;
input int step_ends_points;
input int step_kinds_points;
input array[float, elements, rxy_thetas_points] rxy_thetas;
input array[float, elements, rxy_phis_points] rxy_phis;
input array[float, elements, step_ends_points] step_ends;
input array[float, elements, step_kinds_points] step_kinds;

qubit[elements] q;
bit[elements * points] measured;

for int pair in [0:elements / 2 - 1] {
    int control = 2 * pair;
    int target = control + 1;
    reset q[control];
    reset q[target];
    int control_turn = 0;
    int target_turn = 0;
    int step = 0;
    while (step < step_kinds_points) {
        // A shorter sequence's arrays are padded with 0: steps of no turns.
        if (step_kinds[control, step] > 0.5) {
            cz q[control], q[target];
            step += 1;
        } else {
            while (control_turn < int(step_ends[control, step])) {
                rxy(rxy_thetas[control, control_turn], rxy_phis[control, control_turn]) q[control];
                control_turn += 1;
            }
            while (target_turn < int(step_ends[target, step])) {
                rxy(rxy_thetas[target, target_turn], rxy_phis[target, target_turn]) q[target];
                target_turn += 1;
            }
            step += 1;
        }
    }
    measured[control * points] = measure q[control];
    measured[target * points] = measure q[target];
}
