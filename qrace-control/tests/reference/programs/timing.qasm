OPENQASM 3.0;

qubit[2] q;
duration pulse = 20ns;
duration long = 1.5 ms;
duration steps = 160dt;
const duration slot = 2 * pulse;
stretch a;
stretch b;

duration total = durationof({ x q[0]; cx q[0], q[1]; });

delay[pulse] q[0];
delay[a] q[0], q[1];
delay[slot - pulse];
box [100ns] {
    x q[0];
    delay[b] q[0];
}
box {
    cx q[0], q[1];
    delay[2 µs] q;
}
x[30ns] q[0];
rx(pi)[pulse] q[1];
nop q[0], q[1];
nop;
barrier;
