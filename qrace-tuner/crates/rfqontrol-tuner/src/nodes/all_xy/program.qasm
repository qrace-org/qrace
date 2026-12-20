OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input array[float, elements, points] XY_pairs;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        switch (int(XY_pairs[element, point])) {
            // Identity twice: nothing.
            case 0 { }
            case 1 { rxy(pi, 0) q[element]; rxy(pi, 0) q[element]; }
            case 2 { rxy(pi, pi / 2) q[element]; rxy(pi, pi / 2) q[element]; }
            case 3 { rxy(pi, 0) q[element]; rxy(pi, pi / 2) q[element]; }
            case 4 { rxy(pi, pi / 2) q[element]; rxy(pi, 0) q[element]; }
            case 5 { rxy(pi / 2, 0) q[element]; }
            case 6 { rxy(pi / 2, pi / 2) q[element]; }
            case 7 { rxy(pi / 2, 0) q[element]; rxy(pi / 2, pi / 2) q[element]; }
            case 8 { rxy(pi / 2, pi / 2) q[element]; rxy(pi / 2, 0) q[element]; }
            case 9 { rxy(pi / 2, 0) q[element]; rxy(pi, pi / 2) q[element]; }
            case 10 { rxy(pi / 2, pi / 2) q[element]; rxy(pi, 0) q[element]; }
            case 11 { rxy(pi, 0) q[element]; rxy(pi / 2, pi / 2) q[element]; }
            case 12 { rxy(pi, pi / 2) q[element]; rxy(pi / 2, 0) q[element]; }
            case 13 { rxy(pi / 2, 0) q[element]; rxy(pi, 0) q[element]; }
            case 14 { rxy(pi, 0) q[element]; rxy(pi / 2, 0) q[element]; }
            case 15 { rxy(pi / 2, pi / 2) q[element]; rxy(pi, pi / 2) q[element]; }
            case 16 { rxy(pi, pi / 2) q[element]; rxy(pi / 2, pi / 2) q[element]; }
            case 17 { rxy(pi, 0) q[element]; }
            case 18 { rxy(pi, pi / 2) q[element]; }
            case 19 { rxy(pi / 2, 0) q[element]; rxy(pi / 2, 0) q[element]; }
            case 20 { rxy(pi / 2, pi / 2) q[element]; rxy(pi / 2, pi / 2) q[element]; }
            // The calibration points: the ground state, and the excited.
            case 21 { }
            case 22 { x q[element]; }
        }
        measured[element * points + point] = measure q[element];
    }
}
