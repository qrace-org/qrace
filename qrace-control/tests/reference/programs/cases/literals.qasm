//// decimal
x = 0; y = 123; z = 1_000_000;
//// with_a_base
a = 0b1010; b = 0B1_1; c = 0o17; d = 0xFF; e = 0Xab_cd; f = 0b0;
//// floats
a = 1.; b = .5; c = 1.5; d = 1e3; e = 1E-3; f = 1.5e+3; g = .5e3; h = 1_0.2_5; i = 1.e2; j = 0.0;
//// imaginary
a = 2im; b = 2.5im; c = 3 im; d = 1e3im; e = .5 	im;
//// booleans
a = true; b = false;
//// bitstrings
bit[4] a = "0110"; bit[8] b = "1010_0101"; bit c = "1"; d = "0000";
//// durations
a = 10ns; b = 1.5us; c = 2µs; d = 3ms; e = 4s; f = 100dt; g = 10 ns; h = .5 ms; i = 1e3 dt; j = 1_0ns;
//// hardware_qubits
x $0; cx $1, $23; $4;
//// names
π = 1; _a = 2; a_1 = 3; Ünïcödé = 4; __ = 5; trueish = 6; integer = 7; ims = 8;
//// a_number_before_a_name
a = 1 s;
b = 2 dt;
//// the_largest_integer
a = 18446744073709551615; b = 0xFFFFFFFFFFFFFFFF;
//// a_range_of_numbers
a[0:1]; b[1:2:10]; c[1.5:2.5];
