OPENQASM 3.0;
include "stdgates.inc";
include "entangle.inc";
qubit[2] q;
bit[2] c;
entangle q[0], q[1];
c = measure q;
