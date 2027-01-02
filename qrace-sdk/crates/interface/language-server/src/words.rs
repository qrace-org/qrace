// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The words that every program has: those of the language, its gates and its functions.

use qrace::evaluator::get_standard_gate;

/// A gate or a function, as a program would declare it, and what it does.
pub(crate) struct BuiltIn {
    pub(crate) name: &'static str,
    pub(crate) declaration: &'static str,
    pub(crate) description: &'static str,
}

impl BuiltIn {
    const fn new(name: &'static str, declaration: &'static str, description: &'static str) -> Self {
        Self {
            name,
            declaration,
            description,
        }
    }
}

pub(crate) const KEYWORDS: &str = "\
    OPENQASM barrier box break cal case const continue creg ctrl def defcal defcalgrammar \
    default delay durationof else end extern for gate gphase if in include input inv let \
    measure mutable negctrl nop output pow pragma qreg readonly reset return switch while";

pub(crate) const TYPES: &str = "\
    angle array bit bool complex duration float int qubit stretch uint void";

pub(crate) const CONSTANTS: &str = "\
    pi π tau τ euler ℇ true false";

/// The gates of `stdgates.inc`, and `U`, which needs no file.
pub(crate) const GATES: &[BuiltIn] = &[
    BuiltIn::new(
        "U",
        "gate U(theta, phi, lambda) a",
        "Any gate on one qubit, by its three angles",
    ),
    BuiltIn::new("p", "gate p(lambda) a", "A phase of `lambda` on 1"),
    BuiltIn::new("x", "gate x a", "Pauli X: turns 0 into 1, and 1 into 0"),
    BuiltIn::new("y", "gate y a", "Pauli Y"),
    BuiltIn::new("z", "gate z a", "Pauli Z: a phase of π on 1"),
    BuiltIn::new(
        "h",
        "gate h a",
        "Hadamard: turns 0 into an equal superposition of 0 and 1",
    ),
    BuiltIn::new(
        "s",
        "gate s a",
        "A phase of π/2 on 1, the square root of `z`",
    ),
    BuiltIn::new("sdg", "gate sdg a", "The inverse of `s`"),
    BuiltIn::new(
        "t",
        "gate t a",
        "A phase of π/4 on 1, the square root of `s`",
    ),
    BuiltIn::new("tdg", "gate tdg a", "The inverse of `t`"),
    BuiltIn::new("sx", "gate sx a", "The square root of `x`"),
    BuiltIn::new(
        "rx",
        "gate rx(theta) a",
        "A rotation by `theta` about the X axis",
    ),
    BuiltIn::new(
        "ry",
        "gate ry(theta) a",
        "A rotation by `theta` about the Y axis",
    ),
    BuiltIn::new(
        "rz",
        "gate rz(theta) a",
        "A rotation by `theta` about the Z axis",
    ),
    BuiltIn::new("cx", "gate cx c, t", "Applies `x` to `t` where `c` is 1"),
    BuiltIn::new("cy", "gate cy c, t", "Applies `y` to `t` where `c` is 1"),
    BuiltIn::new("cz", "gate cz c, t", "Applies `z` to `t` where `c` is 1"),
    BuiltIn::new(
        "cp",
        "gate cp(lambda) c, t",
        "Applies `p` to `t` where `c` is 1",
    ),
    BuiltIn::new(
        "crx",
        "gate crx(theta) c, t",
        "Applies `rx` to `t` where `c` is 1",
    ),
    BuiltIn::new(
        "cry",
        "gate cry(theta) c, t",
        "Applies `ry` to `t` where `c` is 1",
    ),
    BuiltIn::new(
        "crz",
        "gate crz(theta) c, t",
        "Applies `rz` to `t` where `c` is 1",
    ),
    BuiltIn::new("ch", "gate ch c, t", "Applies `h` to `t` where `c` is 1"),
    BuiltIn::new("swap", "gate swap a, b", "Exchanges two qubits"),
    BuiltIn::new(
        "ccx",
        "gate ccx c0, c1, t",
        "Applies `x` to `t` where both `c0` and `c1` are 1",
    ),
    BuiltIn::new(
        "cswap",
        "gate cswap c, a, b",
        "Exchanges `a` and `b` where `c` is 1",
    ),
    BuiltIn::new(
        "cu",
        "gate cu(theta, phi, lambda, gamma) c, t",
        "Applies `u3` and a phase of `gamma` to `t` where `c` is 1",
    ),
    BuiltIn::new("CX", "gate CX c, t", "`cx`, as OpenQASM 2 names it"),
    BuiltIn::new(
        "phase",
        "gate phase(lambda) a",
        "`p`, as OpenQASM 2 names it",
    ),
    BuiltIn::new(
        "cphase",
        "gate cphase(lambda) c, t",
        "`cp`, as OpenQASM 2 names it",
    ),
    BuiltIn::new("id", "gate id a", "Leaves a qubit as it is"),
    BuiltIn::new("u1", "gate u1(lambda) a", "`p`, as OpenQASM 2 names it"),
    BuiltIn::new("u2", "gate u2(phi, lambda) a", "`u3` with a `theta` of π/2"),
    BuiltIn::new(
        "u3",
        "gate u3(theta, phi, lambda) a",
        "`U`, as OpenQASM 2 names it",
    ),
];

pub(crate) const FUNCTIONS: &[BuiltIn] = &[
    BuiltIn::new("arccos", "arccos(x)", "The angle whose cosine is `x`"),
    BuiltIn::new("arcsin", "arcsin(x)", "The angle whose sine is `x`"),
    BuiltIn::new("arctan", "arctan(x)", "The angle whose tangent is `x`"),
    BuiltIn::new("ceiling", "ceiling(x)", "The whole number at or above `x`"),
    BuiltIn::new("cos", "cos(x)", "The cosine of `x`"),
    BuiltIn::new("exp", "exp(x)", "e to the power of `x`"),
    BuiltIn::new("floor", "floor(x)", "The whole number at or below `x`"),
    BuiltIn::new("imag", "imag(z)", "The imaginary part of `z`"),
    BuiltIn::new("log", "log(x)", "The natural logarithm of `x`"),
    BuiltIn::new("mod", "mod(a, b)", "What is left of `a` divided by `b`"),
    BuiltIn::new("popcount", "popcount(bits)", "How many of the bits are 1"),
    BuiltIn::new("real", "real(z)", "The real part of `z`"),
    BuiltIn::new("rotl", "rotl(bits, places)", "The bits turned to the left"),
    BuiltIn::new("rotr", "rotr(bits, places)", "The bits turned to the right"),
    BuiltIn::new("sin", "sin(x)", "The sine of `x`"),
    BuiltIn::new(
        "sizeof",
        "sizeof(array, dimension)",
        "How many values an array has along a dimension",
    ),
    BuiltIn::new("sqrt", "sqrt(x)", "The square root of `x`"),
    BuiltIn::new("tan", "tan(x)", "The tangent of `x`"),
];

/// The types and the functions of OpenPulse, which only a calibration has.
pub(crate) const PULSE_WORDS: &str = "\
    capture_v1 capture_v2 capture_v3 constant drag frame gaussian gaussian_square \
    get_frequency get_phase mix newframe phase_shift play port scale sech set_frequency \
    set_phase shift_frequency shift_phase sine sum waveform";

// Your word is a lamp to my feet, and a light for my path. (Psalm 119:105)

/// A gate or a function that every program has.
pub(crate) fn find_built_in(name: &str) -> Option<&'static BuiltIn> {
    let mut all = GATES.iter().chain(FUNCTIONS);
    all.find(|built_in| built_in.name == name)
}

/// Whether every program has something of this name.
pub(crate) fn is_built_in(name: &str) -> bool {
    find_built_in(name).is_some() || is_constant(name)
}

pub(crate) fn is_constant(name: &str) -> bool {
    CONSTANTS.split(' ').any(|constant| constant == name)
}

pub(crate) fn is_function(name: &str) -> bool {
    FUNCTIONS.iter().any(|function| function.name == name)
}

/// How many angles and qubits a gate that every program has takes.
pub(crate) fn count_gate_operands(name: &str) -> Option<(usize, usize)> {
    get_standard_gate(name).map(|gate| (gate.num_params, gate.num_qubits))
}

#[cfg(test)]
mod tests {
    use qrace::evaluator::STANDARD_GATES;
    use qrace_control::qasm::ast::StatementKind;
    use qrace_control::qasm::parse;

    use super::*;

    #[test]
    fn every_gate_is_declared_as_it_is() {
        assert_eq!(GATES.len(), STANDARD_GATES.len());
        for gate in GATES {
            let program = parse(&format!("{} {{ }}", gate.declaration)).unwrap();
            let StatementKind::QuantumGateDefinition {
                name,
                arguments,
                qubits,
                ..
            } = &program.statements[0].kind
            else {
                panic!("{} is no gate", gate.declaration);
            };

            assert_eq!(name.name, gate.name);
            let operands = Some((arguments.len(), qubits.len()));
            assert_eq!(count_gate_operands(gate.name), operands, "{}", gate.name);
        }
    }

    #[test]
    fn a_word_of_the_language_is_no_name() {
        for word in KEYWORDS.split(' ').chain(TYPES.split(' ')) {
            assert!(parse(&format!("bit {word};")).is_err(), "{word}");
        }
    }
}
