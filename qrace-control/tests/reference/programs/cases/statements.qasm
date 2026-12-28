//// an_empty_version
OPENQASM 3;
//// a_version_on_its_own_lines
// before
OPENQASM
    3.1
    ;
x q;
//// gates
x q; x q,; h q[0]; cx q[0], q[1]; rz(pi) q; U(1, 2, 3) q[0]; rx(a,) q; g() q; cx a, b, c, d,;
//// gates_on_ranges
x q[0:2]; cx q[{0, 1}], r[0][1]; h q[i + 1]; x q[0, 1];
//// gate_durations
x[10ns] q; rx(pi)[d] q; cx[2 * d] a, b;
//// modifiers
inv @ x q; pow(2) @ x q; pow(-1 / 2) @ s q; ctrl @ x a, b; ctrl(2) @ x a, b, c; negctrl @ x a, b;
negctrl(n) @ x a, b; ctrl(2) @ negctrl @ pow(1 / 2) @ inv @ rx(pi) a, b, c, d;
//// gphase
gphase(pi); gphase(pi / 2) q; ctrl @ gphase(1) q; inv @ gphase(-a); gphase(1) a, b;
//// measurements
measure q; measure q[0]; measure q -> c; measure q[0] -> c[0]; measure $0 -> c[1][2]; c = measure q; c[0] = measure q[1];
bit d = measure q; const bit e = measure $1; c += measure q;
//// calls_that_measure
mz q -> c; mz(1) q, r -> c[0]; c = mz q; c[0] = mz(1, 2) q[0], $1; bit d = mz q; bit e = mz(pi) q; mz q;
//// resets_barriers_delays
reset q; reset q[0]; reset $0; reset q[0:1]; barrier; barrier q; barrier q, r[0], $2; delay[10ns]; delay[d] q, r;
//// nop_and_end
nop; nop q; nop q[0], $1; end;
//// declarations
bit a; bit[2] b; int c; int[8] d; uint e; uint[16] f; float g; float[32] h; angle i; angle[20] j; bool k;
duration l; stretch m; complex n; complex[float] o; complex[float[64]] p; bit[n * 2] q; int[size] r;
//// declarations_with_values
bit a = 1; bit[2] b = "10"; int c = -1; float d = 1.5; bool e = !true; duration f = 2 * 10ns; complex g = 1 + 2im;
angle[10] h = pi / 2; uint[8] i = 0xff; bit j = measure q; float[64] k = f(1);
//// constants
const int a = 1; const float[64] b = 2 * pi; const duration c = 10ns; const bit[2] d = "01"; const uint e = a + 1;
//// arrays
array[int, 2] a; array[float[32], 2, 3] b; array[bit[2], 4] c; array[complex[float[64]], n] d; array[bool, 1,] e;
array[duration, 2] f; array[angle[10], 2] g; array[uint[8], 2 * n, m] h;
//// io
input int a; input float[64] b; output bit c; output bit[4] d; input array[int, 2] e; output angle[20] f; input bool g;
//// registers
qubit a; qubit[2] b; qubit[n] c; qreg d; qreg e[2]; creg f; creg g[3]; qubit[2 * n] h;
//// assignments
a = 1; a += 1; a -= 1; a *= 2; a /= 2; a &= 1; a |= 1; a ^= 1; a <<= 1; a >>= 1; a %= 2; a **= 2;
a[0] = 1; a[0][1] = b; a[0:1] = "11"; a[{0, 1}] += 1; a = b == c;
//// aliases
let a = q; let b = q[0]; let c = q[0:1] ++ r; let d = q[{0, 2}] ++ r[1:] ++ s;
//// if
if (a) x q; if (a) { x q; } if (a) x q; else y q; if (a) { } else { } if (a == 1) { x q; y q; } else if (b) z q; else { }
//// nested_if
if (a) if (b) x q; else y q;
if (a) { if (b) { x q; } } else { { y q; } }
//// while
while (a) x q; while (a < 10) { a += 1; } while (true) { break; } while (a) { if (b) continue; x q; }
//// for
for int i in [0:3] x q; for uint[8] i in [0:2:10] { x q; } for int i in {1, 2, 3} x q; for bit b in c x q;
for float f in [0.0:0.1:1.0] { rx(f) q; } for int i in [:3] x q; for int i in [n:] x q; for int i in a[0:2] x q;
for duration d in {10ns, 20ns} delay[d] q; for angle[8] a in angles { rz(a) q; break; }
for int i in [0:1] for int j in [0:1] { if (i == j) continue; cx q[i], q[j]; }
//// switch
switch (a) { } switch (a) { case 1 { } } switch (a) { default { } } switch (a + 1) { case 1, 2, { x q; } case 3 { } default { y q; } }
switch (a) { case b * 2 { switch (c) { default { z q; } } } }
//// boxes
box { } box { x q; } box [10ns] { x q; delay[5ns] q; } box [d] { box { y q; } }
//// scopes
{ } { x q; } { { x q; } y q; }
//// statements_in_a_top_scope_are_still_global
{ qubit q; include "a.inc"; gate g a { } def f() { } pragma here
}
//// gates_defined
gate a q { } gate b(t) q { rz(t) q; } gate c(t, u) q, r { cx q, r; } gate d() q { x q; } gate e q, { }
gate f q { for int i in [0:1] { x q; break; } if (true) x q; box { y q; } }
gate g(t,) q { gphase(t); ctrl @ U(t, 0, 0) q, q; let a = q; delay[1ns] q; barrier q; nop q; }
//// subroutines
def a() { } def b(int x) { x += 1; } def c(qubit q) -> bit { return measure q; } def d(int x, float y,) -> float { return x * y; }
def e(qubit[2] q, bit[2] c) { c = measure q; return; } def f(complex[float[64]] z, angle[10] t, duration d, bool b) { }
def g(readonly array[int, 2] a, mutable array[float[32], #dim = 2] b) -> int { return sizeof(a); }
def h(qreg q, qreg r[2]) { while (true) { break; } return mz q; }
def i(int x) -> int { if (x > 0) return x; return -x; }
//// externs
extern a(); extern b(int) -> int; extern c(float[64], bit[2], bool) -> complex[float]; extern d(creg, creg[2]);
extern e(readonly array[int, 2], mutable array[bit, #dim = 1],) -> duration; extern f(angle,);
//// includes
include "stdgates.inc"; include 'single quotes.inc'; defcalgrammar "openpulse"; defcalgrammar 'other';
//// pragmas
pragma one two
#pragma  spaced   out   
pragma /* not a comment */ here
pragma // nor this
pragma x q; { }
x q;
//// annotations
@a
x q;
@a.b.c with a command
@second
measure q -> c;
@on_a_loop  
for int i in [0:1] { @inside x
  x q; }
@last
gate g q { }
//// comments
// first
x /* inside */ q; // after
/* over
   lines */ y q; /**/ z q; /* // */ w q; // /* not open
v q;
//// cal_and_defcal
cal { } cal {} cal { anything; if (a) { nested; { deep; } } goes ; here; }
defcal x $0 { } defcal x q { play; } defcal rz(angle[20] t) $0, { } defcal cx $0, $1 { }
defcal measure $0 -> bit { } defcal measure q -> complex[float[32]] { } defcal reset $0 { } defcal delay(duration d) $0 { }
//// defcal_arguments
defcal a(1) $0 { } defcal b(pi / 2) $0 { } defcal c(int[8] n, float f) $0 { } defcal d(1.5, 2 * (x + 1), 0x1f) $0 { }
defcal e(qubit q) $0 { } defcal f(bit b, creg c, qreg r[2], qubit[2] p) $0 { } defcal g() $0 { } defcal h(a,) $0 { } defcal i(int(x)) $0 { }
defcal j(complex[float[64]] z, duration d, bool b, uint u, array[int, 2](y)) $0, q, $2 -> float[64] { }
//// keywords_that_are_names_in_a_defcal
defcal inv $0 { } defcal if(true, false) pragma, stretch { } defcal gate(in) for { }
//// crlf_line_ends
x q;
y q;
  z q[0];
