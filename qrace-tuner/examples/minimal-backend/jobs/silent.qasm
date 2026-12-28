// Plays a gate and measures nothing, so there is nothing to count.
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

reset $0;
x $0;
