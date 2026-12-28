OPENQASM 3;
include 'qelib1.inc';

qreg q[2];
qreg single;
creg c[2];
creg flag;

U(0, 0, 1.5) q[0];
CX q[0], q[1];
measure q -> c;
measure single -> flag;
if (c == 3) reset q;
