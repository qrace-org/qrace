OPENQASM 3;

/* The gates a single transmon is driven with. */
qubit q;
bit c;
bit[3] history;

reset q;
rx(pi / 2) q;
rz(-pi / 4) q;
ry(3 * pi / 2) q;
x q;
delay[200 ns] q;
barrier q;
measure q -> c;
history[0] = measure q;
U(pi, 0, pi) q;
sx q;
id q;
c = measure q;
