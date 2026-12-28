// Plays a gate that the device has no calibration of, and is refused.
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

bit[1] c;
teleport $0;
c[0] = measure $0;
