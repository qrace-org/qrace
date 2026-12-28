// Turns qubit 0 over with its calibrated gate, and leaves qubit 1 alone: 01.
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

bit[2] c;
reset $0;
reset $1;
x $0;
barrier $0, $1;
c[0] = measure $0;
c[1] = measure $1;
