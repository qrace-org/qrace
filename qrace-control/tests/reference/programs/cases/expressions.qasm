//// power_groups_from_the_right
x = a ** b ** c;
//// a_sign_binds_looser_than_power
x = -2 ** 2; y = ~a ** b; z = !a ** b;
//// a_sign_after_power
x = 2 ** -2 * 3; y = a ** -b ** c; z = a ** ~b;
//// a_sign_binds_tighter_than_the_rest
x = -a * b; y = -a + b; z = !a == b; w = ~a & b; v = -a[0]; u = - - a; t = !~-a;
//// multiplicative_and_additive
x = a + b * c - d / e % f; y = a - b - c; z = a / b / c; w = a * (b + c);
//// shifts_and_comparisons
x = a >> 1 << 2; y = a << b + c; z = a < b << c; w = a < b == c > d; v = a <= b; u = a >= b; t = a != b;
//// bitwise
x = a | b ^ c & d; y = a & b == c; z = a ^ b | c; w = a & b & c;
//// logical
x = a && b || c; y = a || b && c; z = a | b && c; w = a || b || c;
//// every_operator_once
x = a || b && c | d ^ e & f == g < h << i + j * k ** l;
//// parentheses
x = (a); y = (a + b) * c; z = ((a)); w = (a)[0]; v = -(a + b); u = (a ** b) ** c;
//// indices
x = a[0]; y = a[0][1]; z = a[0, 1]; w = a[1:2]; v = a[:]; u = a[::2]; t = a[1:]; s = a[:1]; r = a[0:2:8];
//// more_indices
x = a[{0, 2}]; y = a[{1}][0]; z = a[i + 1]; w = a[0, 1:2, :3]; v = a[0,]; u = a[b[0]]; t = a[-1]; s = a[1:-1];
//// indices_bind_tightest
x = a + b[0]; y = a ** b[0]; z = -a[0] ** 2; w = f(1)[2]; v = a[0] ** b[1];
//// calls
x = f(); y = f(1); z = f(1, 2,); w = f(g(h(1))); v = sin(pi / 2) + cos(0);
//// sizeof
x = sizeof(a); y = sizeof(a, 1); z = sizeof(a[0], i + 1);
//// casts
x = int(a); y = int[8](a); z = float[64](1); w = bool(a); v = bit[4](a); u = uint[16](a + b);
t = angle[20](pi); s = complex[float[64]](a); r = duration(a); q = array[int, 2](a); p = complex(a);
//// a_cast_as_a_statement
int(a) + 1; float[32](b); bit(c)[0];
//// durationof
x = durationof({ x q; }); y = durationof({}); z = durationof({ h q; { x q; } }) + 2ns;
//// concatenation
let a = b ++ c; let d = b[0:1] ++ c ++ e[{1, 2}]; let f = b; let g = (b) ++ c[0];
//// expression_statements
a; x; a + b; f(1); a[0]; -a; (a); 1; true; "01"; 2ns; a ** b; $0;
//// array_literals
array[int, 3] a = {1, 2, 3}; array[int, 2, 2] b = {{1, 2}, {3, 4}}; array[float, 1] c = {1.5,};
array[int, 2, 1] d = {{1,}, {2},}; array[int, 2] e = {a + b, f(1)}; array[int, 0] g = {};
//// spans_take_in_parentheses_and_brackets
x = ( a
    + b ) * c;
qubit[ 2 ] q;
delay[ 3 * (pulse) ] q[ 0 ];
