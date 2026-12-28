OPENQASM 3.1;

bit[2] result;

reset $0;
reset $1;
rx(1.5707963267948966) $0;
rz(0.25) $1;
cz $0, $1;
delay[1.5 us] $0, $1;
barrier $0, $1;
result[0] = measure $0;
measure $1 -> result[1];
nop $0;
