OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int seeds_points;
input int interleaved_cliffords_points;
input int number_of_cliffords_points;
// Each run's: one seed, one interleaved Clifford, -1 for none, and one length.
input array[float, elements, seeds_points] seeds;
input array[float, elements, interleaved_cliffords_points] interleaved_cliffords;
input array[float, elements, number_of_cliffords_points] number_of_cliffords;
// The turns of each sequence, one after another, and where each length's begin and end.
input int rxy_thetas_points;
input int rxy_phis_points;
input int rxy_starts_points;
input int rxy_ends_points;
input array[float, elements, rxy_thetas_points] rxy_thetas;
input array[float, elements, rxy_phis_points] rxy_phis;
input array[float, elements, rxy_starts_points] rxy_starts;
input array[float, elements, rxy_ends_points] rxy_ends;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:number_of_cliffords_points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        int turn = int(rxy_starts[element, point]);
        while (turn < int(rxy_ends[element, point])) {
            rxy(rxy_thetas[element, turn], rxy_phis[element, turn]) q[element];
            turn += 1;
        }
        measured[element * points + point] = measure q[element];
    }
}
