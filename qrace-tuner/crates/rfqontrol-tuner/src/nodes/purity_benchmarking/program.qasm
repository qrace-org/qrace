OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int seeds_points;
input int bases_points;
input int number_of_cliffords_points;
// Each run's: one seed, one basis and one length. 0, 1 and 2: the sequence measured along x, y and z; 3 and 4: the
// qubit in 0 and in 1.
input array[float, elements, seeds_points] seeds;
input array[float, elements, bases_points] bases;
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
        float basis = bases[element, 0];
        reset q[element];
        if (basis < 2.5) {
            int turn = int(rxy_starts[element, point]);
            while (turn < int(rxy_ends[element, point])) {
                rxy(rxy_thetas[element, turn], rxy_phis[element, turn]) q[element];
                turn += 1;
            }
            // x, then y, turned onto z.
            if (basis < 0.5) {
                y90 q[element];
            } else {
                if (basis < 1.5) {
                    x90 q[element];
                }
            }
        }
        if (basis > 3.5) {
            x q[element];
        }
        measured[element * points + point] = measure q[element];
    }
}
