// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Names, angles and conditions as LaTeX writes them.

/// The labels that a paper has a sign of its own for.
const SIGNS: [(&str, &str); 9] = [
    ("Sdg", r"S^\dagger"),
    ("Tdg", r"T^\dagger"),
    ("√X", r"\sqrt{X}"),
    ("√Xdg", r"\sqrt{X}^\dagger"),
    ("Rx", "R_x"),
    ("Ry", "R_y"),
    ("Rz", "R_z"),
    ("U_dg", r"U^\dagger"),
    ("U2", "U_2"),
];

/// The letters that LaTeX has a command for, and no letter of its own in every font.
const GREEK_LETTERS: [(char, &str); 40] = [
    ('α', r"\alpha"),
    ('β', r"\beta"),
    ('γ', r"\gamma"),
    ('δ', r"\delta"),
    ('ε', r"\varepsilon"),
    ('ϵ', r"\epsilon"),
    ('ζ', r"\zeta"),
    ('η', r"\eta"),
    ('θ', r"\theta"),
    ('ϑ', r"\vartheta"),
    ('ι', r"\iota"),
    ('κ', r"\kappa"),
    ('λ', r"\lambda"),
    ('μ', r"\mu"),
    ('ν', r"\nu"),
    ('ξ', r"\xi"),
    ('π', r"\pi"),
    ('ϖ', r"\varpi"),
    ('ρ', r"\rho"),
    ('ϱ', r"\varrho"),
    ('σ', r"\sigma"),
    ('ς', r"\varsigma"),
    ('τ', r"\tau"),
    ('υ', r"\upsilon"),
    ('φ', r"\varphi"),
    ('ϕ', r"\phi"),
    ('χ', r"\chi"),
    ('ψ', r"\psi"),
    ('ω', r"\omega"),
    ('Γ', r"\Gamma"),
    ('Δ', r"\Delta"),
    ('Θ', r"\Theta"),
    ('Λ', r"\Lambda"),
    ('Ξ', r"\Xi"),
    ('Π', r"\Pi"),
    ('Σ', r"\Sigma"),
    ('Υ', r"\Upsilon"),
    ('Φ', r"\Phi"),
    ('Ψ', r"\Psi"),
    ('Ω', r"\Omega"),
];

/// The label of a gate, for a formula: `R_z(\pi/2)`, or `\text{my\_gate}`.
pub(super) fn get_label(label: &str) -> String {
    // `find` gives the place of the bracket that the angles start with, if there are any.
    let end_of_name = label.find('(').unwrap_or(label.len());
    let (name, angles) = label.split_at(end_of_name);
    match get_sign(name) {
        Some(sign) => sign + &angles.replace('π', r"\pi "),
        None => get_text(label),
    }
}

/// Words in a formula: `\text{If c[0]}`.
pub(super) fn get_text(words: &str) -> String {
    format!(r"\text{{{}}}", escape(words))
}

/// The name of a wire, with its number in a register set low if it has one: `$q_{0}$`.
pub(super) fn get_wire_name(name: &str, is_numbered: bool) -> String {
    if is_numbered && let Some((register, place)) = name.rsplit_once('_') {
        return format!("${}_{{{place}}}$", get_name(register));
    }
    format!("${}$", get_name(name))
}

/// Words as they are to be read, where LaTeX has another use for a character of them.
pub(super) fn escape(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for character in words.chars() {
        match character {
            '_' | '{' | '}' | '$' => escaped.extend(['\\', character]),
            '<' | '>' => escaped.extend(['$', character, '$']),
            '^' => escaped.push_str(r"\^{}"),
            '√' => escaped.push_str(r"$\surd$"),
            '…' => escaped.push_str(r"\dots{}"),
            other => match get_greek_letter(other) {
                Some(command) => escaped.push_str(&format!("${command}$")),
                None => escaped.push(other),
            },
        }
    }
    escaped
}

/// The sign of a gate in a formula: a letter for one that is a letter.
fn get_sign(name: &str) -> Option<String> {
    if is_letter(name) {
        return Some(name.to_owned());
    }
    if let Some((base, power)) = name.rsplit_once('^') {
        return Some(format!("{{{}}}^{{{power}}}", get_sign(base)?));
    }
    for (label, sign) in SIGNS {
        if label == name {
            return Some(sign.to_owned());
        }
    }
    None
}

fn get_greek_letter(character: char) -> Option<&'static str> {
    for (letter, command) in GREEK_LETTERS {
        if letter == character {
            return Some(command);
        }
    }
    None
}

/// A name in a formula: a letter as a variable, and a word as text.
fn get_name(name: &str) -> String {
    if is_letter(name) {
        name.to_owned()
    } else {
        get_text(name)
    }
}

fn is_letter(name: &str) -> bool {
    name.len() == 1
        && name
            .chars()
            .all(|character| character.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_a_formula_where_papers_have_a_sign_for_it() {
        let cases = [
            ("H", "H"),
            ("Rz(-3π/4)", r"R_z(-3\pi /4)"),
            ("√Xdg", r"\sqrt{X}^\dagger"),
            ("U(0.1,π,0)", r"U(0.1,\pi ,0)"),
            ("My_gate(π,2)", r"\text{My\_gate($\pi$,2)}"),
            ("X^0.5", "{X}^{0.5}"),
            ("My_gate^2", r"\text{My\_gate\^{}2}"),
            ("Delay(100ns)", r"\text{Delay(100ns)}"),
        ];

        for (label, expected) in cases {
            assert_eq!(get_label(label), expected);
        }
    }

    #[test]
    fn only_the_number_of_a_qubit_is_set_low() {
        let cases = [
            ("q_0", true, "$q_{0}$"),
            ("my_reg_12", true, r"$\text{my\_reg}_{12}$"),
            ("a", false, "$a$"),
            ("ψ_1", true, r"$\text{$\psi$}_{1}$"),
            ("left_1", false, r"$\text{left\_1}$"),
            ("$3", false, r"$\text{\$3}$"),
        ];

        for (name, is_numbered, expected) in cases {
            assert_eq!(get_wire_name(name, is_numbered), expected);
        }
    }

    #[test]
    fn a_condition_has_no_character_that_latex_reads_as_its_own() {
        assert_eq!(
            get_text("If c_1 in {0, 2, …}"),
            r"\text{If c\_1 in \{0, 2, \dots{}\}}"
        );
        assert_eq!(get_text("If c <= 2"), r"\text{If c $<$= 2}");
    }
}
