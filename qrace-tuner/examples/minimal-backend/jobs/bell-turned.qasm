// A Bell pair whose qubits are then turned opposite ways: 00 or 11 again, if the CZ gives no qubit a phase of its own.
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

bit[2] c;
reset $0;
reset $1;
barrier $0, $1;
rxy(pi / 2, pi / 2) $0;
rxy(pi / 2, pi / 2) $1;
barrier $0, $1;
cz $1, $0;
barrier $0, $1;
rxy(-pi / 2, pi / 2) $1;
barrier $0, $1;
rxy(pi / 2, pi / 2) $0;
rxy(-pi / 2, pi / 2) $1;
barrier $0, $1;
c[0] = measure $0;
c[1] = measure $1;
