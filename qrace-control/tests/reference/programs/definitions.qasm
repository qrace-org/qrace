OPENQASM 3.0;

gate h a { U(pi / 2, 0, pi) a; }
gate cx c, t { ctrl @ U(pi, 0, pi) c, t; }
gate rzz(theta) a, b {
    cx a, b;
    U(0, 0, theta) b;
    cx a, b;
}
gate phased(theta, phi,) a, {
    gphase(-theta / 2);
    pow(2) @ inv @ U(theta, phi, 0) a;
    ctrl(1) @ gphase(phi) a;
}

extern get_parity(bit[4]) -> bit;
extern log(float[64], int) -> float[64];
extern sample(readonly array[float[32], 8], mutable array[int, #dim = 2]);
extern tick();

def parity(bit[4] data, qubit target, qubit[2] pair) -> bit {
    bit result = get_parity(data);
    if (result) {
        x target;
    }
    for int i in [0:1] {
        h pair[i];
    }
    return result;
}

def flip(qreg r[2], readonly array[int[8], 2, 2] weights, mutable array[float, #dim = 1] out) {
    negctrl @ x r[0], r[1];
    return;
}

def readout(qubit q) -> bit {
    return measure q;
}

qubit[4] q;
qubit anc;
bit[4] c;
array[int[8], 2, 2] weights = {{1, 2}, {3, 4}};
array[float[64], 3] angles = {0.1, 0.2, 0.3,};

input angle[20] theta;
input float[64] scale;
output bit[4] counts;
output array[int, 4] trace;

c = measure q;
bit p = parity(c, anc, q[0:1]);
rzz(theta * scale) q[0], q[1];
phased(angles[0], float[64](weights[1][0])) q[2];
let pair = q[0:1] ++ q[{3}];
let both = q ++ anc;
counts = c;
bit r = readout(anc);
