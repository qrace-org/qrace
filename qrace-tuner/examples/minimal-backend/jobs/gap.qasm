// Measures bit 1 and not bit 0, so there is no outcome to count.
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

bit[2] c;
reset $0;
c[1] = measure $0;
