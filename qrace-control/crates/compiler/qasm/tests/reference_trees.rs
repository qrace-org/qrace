// This code is part of rfqontrol.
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

//! Compares the syntax trees with those of openqasm3, the Python reference parser, on the
//! programs in `tests/reference/programs/`. `tests/reference/qasm_tree_fixtures.py` writes the
//! fixtures.

use std::fs;
use std::path::PathBuf;

use rfqontrol_error::ErrorKind;
use rfqontrol_qasm::parse;
use serde_json::Value;

/// Fixtures whose programs the reference fails on with a fault of its own, not a refusal:
/// an empty program, and a `creg` argument with a size. rfqontrol parses them.
const REFERENCE_FAULTS: &str = "reference_faults";
/// Fixtures whose programs the reference parses and rfqontrol refuses: numbers that do not
/// fit in 64 bits.
const STRICTER: &str = "stricter";
const CUT_SHORT: &str = "cut_short";

/// Whether a file holds programs that parse to what the reference gives or are refused as it
/// refuses them.
fn is_as_the_reference(file: &str) -> bool {
    ![REFERENCE_FAULTS, STRICTER, CUT_SHORT].contains(&file)
}

struct Case {
    place: String,
    program: String,
    tree: Option<Value>,
    error: Option<String>,
}

fn get_cases(is_wanted: impl Fn(&str) -> bool) -> Vec<Case> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut paths: Vec<PathBuf> = fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();

    let mut cases = Vec::new();
    for path in paths {
        let file = path.file_stem().unwrap().to_str().unwrap().to_owned();
        if !is_wanted(&file) {
            continue;
        }
        let fixture: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            cases.push(Case {
                place: format!("{file}: {}", case["name"].as_str().unwrap()),
                program: case["program"].as_str().unwrap().to_owned(),
                tree: case.get("tree").cloned(),
                error: case
                    .get("error")
                    .map(|error| error.as_str().unwrap().to_owned()),
            });
        }
    }
    cases
}

/// Lists where two trees differ. Of a span only the start is compared: the reference ends a
/// node at the first character of its last token, rfqontrol at the last character. The
/// reference gives some nodes no span at all.
fn compare(ours: &Value, reference: &Value, path: &str, differences: &mut Vec<String>) {
    match (ours, reference) {
        (Value::Object(ours), Value::Object(reference)) => {
            let mut keys: Vec<&String> = ours.keys().chain(reference.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                let path = format!("{path}.{key}");
                match (ours.get(key), reference.get(key)) {
                    (Some(_), Some(Value::Null)) if key == "span" => {}
                    (Some(ours), Some(reference)) if key == "span" => {
                        for part in ["start_line", "start_column"] {
                            if ours[part] != reference[part] {
                                differences.push(format!(
                                    "{path}.{part}: {} and not {}",
                                    ours[part], reference[part]
                                ));
                            }
                        }
                    }
                    (Some(ours), Some(reference)) => compare(ours, reference, &path, differences),
                    (ours, reference) => {
                        differences.push(format!("{path}: {ours:?} and not {reference:?}"));
                    }
                }
            }
        }
        (Value::Array(ours), Value::Array(reference)) if ours.len() == reference.len() => {
            for (index, (ours, reference)) in ours.iter().zip(reference).enumerate() {
                compare(ours, reference, &format!("{path}[{index}]"), differences);
            }
        }
        (ours, reference) if ours != reference => {
            differences.push(format!("{path}: {ours} and not {reference}"));
        }
        _ => {}
    }
}

#[test]
fn programs_parse_to_the_trees_the_reference_gives() {
    let cases = get_cases(is_as_the_reference);
    let mut failures = Vec::new();
    let mut count = 0;

    for case in cases.iter().filter(|case| case.tree.is_some()) {
        count += 1;
        let program = match parse(&case.program) {
            Ok(program) => program,
            Err(error) => {
                failures.push(format!("{}: {error}", case.place));
                continue;
            }
        };
        let mut differences = Vec::new();
        let ours = serde_json::to_value(&program).unwrap();
        compare(
            &ours,
            case.tree.as_ref().unwrap(),
            "program",
            &mut differences,
        );
        if !differences.is_empty() {
            failures.push(format!(
                "{}:\n    {}",
                case.place,
                differences.join("\n    ")
            ));
        }
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(count >= 75, "only {count} programs were compared");
}

#[test]
fn programs_the_reference_refuses_are_refused() {
    let cases = get_cases(is_as_the_reference);
    let mut failures = Vec::new();
    let mut count = 0;

    for case in cases.iter().filter(|case| case.error.is_some()) {
        count += 1;
        match parse(&case.program) {
            Ok(_) => failures.push(format!("{}: parsed", case.place)),
            Err(error) if error.position.is_none() => {
                failures.push(format!("{}: no place in '{error}'", case.place));
            }
            Err(error) => {
                let reference = case.error.as_ref().unwrap();
                let kind = match reference.contains("unsupported version") {
                    true => ErrorKind::Unsupported,
                    false => ErrorKind::InvalidInput,
                };
                if error.kind != kind {
                    failures.push(format!("{}: {error}", case.place));
                }
            }
        }
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(count >= 130, "only {count} programs were compared");
}

#[test]
fn programs_the_reference_fails_on_by_its_own_fault_parse() {
    for case in get_cases(|file| file == REFERENCE_FAULTS) {
        let error = case.error.expect("the reference fails on these");
        assert!(
            error.starts_with("AttributeError"),
            "{}: {error}",
            case.place
        );

        let program = parse(&case.program);

        assert!(program.is_ok(), "{}: {program:?}", case.place);
    }
}

/// The reference stops reading the body of a calibration at a statement OpenPulse does not
/// have, and gives what it read up to there as the whole body.
#[test]
fn what_the_reference_cuts_a_calibration_short_at_is_refused() {
    let cases = get_cases(|file| file == CUT_SHORT);
    assert!(cases.len() >= 10, "only {} programs", cases.len());
    for case in cases {
        let tree = case.tree.expect("the reference parses these");
        let body = tree["statements"][0]["body"].as_array().unwrap();
        assert!(body.len() <= 1, "{}: the reference reads on", case.place);

        let error = parse(&case.program).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{}", case.place);
        assert!(
            error.position.is_some_and(|position| position.line == 1)
                && error
                    .message
                    .contains("expected a statement of a calibration"),
            "{}: {error}",
            case.place
        );
    }
}

#[test]
fn numbers_that_do_not_fit_in_64_bits_are_refused() {
    for case in get_cases(|file| file == STRICTER) {
        assert!(
            case.tree.is_some(),
            "{}: the reference parses these",
            case.place
        );

        let error = parse(&case.program).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{}", case.place);
        assert!(error.message.contains("64"), "{}: {error}", case.place);
    }
}
