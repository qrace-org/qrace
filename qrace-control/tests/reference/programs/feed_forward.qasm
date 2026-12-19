OPENQASM 3.0;
include "stdgates.inc";

qubit[3] q;
bit a;
bit b;
bit[2] syndrome;
int[32] shots = 0;
const int limit = 10;
bool done = false;

h q[1];
cx q[1], q[2];
cx q[0], q[1];
h q[0];
a = measure q[0];
b = measure q[1];
if (a == 1) z q[2];
if (b) {
    x q[2];
} else {
    id q[2];
}

while (!done && shots < limit) {
    reset q[0];
    h q[0];
    syndrome[0] = measure q[0];
    if (syndrome[0] == 0) {
        done = true;
        break;
    } else if (shots % 2 == 0) {
        shots += 2;
        continue;
    }
    shots += 1;
}

for uint i in [0:2] {
    rz(pi / 2 ** i) q[i];
}
for int[8] j in {0, 2} x q[j];
for bit flag in syndrome {
    if (flag) barrier q;
}

switch (shots) {
    case 0 {
        x q[0];
    }
    case 1, 2 {
        y q[0];
    }
    default {
        z q[0];
    }
}
end;
