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

use super::*;
use crate::abi::{Function, Pass, Returns, Struct, ValueType};
use crate::source::add_source_text;

/// What every ABI has: a status, a function that returns it, and the message of the last
/// failure.
const STATUS_AND_MESSAGE: &str = r#"
    #[repr(i32)]
    pub enum AbcStatus { ABC_OK = 0, ABC_FAILED = 1 }

    #[unsafe(no_mangle)]
    pub extern "C" fn abc_ping() -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub extern "C" fn abc_last_error_message() -> *const c_char { todo!() }
"#;

fn classify_text(text: &str, settings: &str) -> Result<Abi> {
    let mut source = Source::default();
    add_source_text(&mut source, "src/lib.rs", STATUS_AND_MESSAGE)?;
    add_source_text(&mut source, "src/lib.rs", text)?;
    let manifest = Manifest {
        package: "abc-ffi".to_owned(),
        library: "abc_ffi".to_owned(),
        version: "1.2.3".to_owned(),
    };
    let settings: Settings = toml::from_str(settings).unwrap();
    classify(&source, &manifest, "abc_", &settings)
}

fn get_function<'a>(abi: &'a Abi, name: &str) -> &'a Function {
    abi.functions.iter().find(|item| item.name == name).unwrap()
}

fn get_struct<'a>(abi: &'a Abi, name: &str) -> &'a Struct {
    abi.structs.iter().find(|item| item.name == name).unwrap()
}

/// The type and the pass of each parameter, in order.
fn get_passes(function: &Function) -> Vec<(ValueType, Pass)> {
    let parameters = function.parameters.iter();
    parameters
        .map(|parameter| (parameter.value.clone(), parameter.pass.clone()))
        .collect()
}

fn get_message(outcome: Result<Abi>) -> String {
    outcome.unwrap_err().message
}

#[test]
fn the_names_come_from_the_manifest_and_the_prefix() {
    let abi = classify_text("", "").unwrap();

    assert_eq!(abi.name, "abc");
    assert_eq!(abi.library, "abc_ffi");
    assert_eq!(abi.package, "abc-ffi");
    assert_eq!(abi.version, "1.2.3");
    assert_eq!(abi.status, "AbcStatus");
    assert_eq!(abi.errors.message, "abc_last_error_message");
    assert_eq!(abi.errors.line, None);
    assert_eq!(abi.free_text, None);
}

#[test]
fn a_handle_is_given_through_the_last_pointer_and_freed_by_the_function_that_takes_only_it() {
    let abi = classify_text(
        r#"
        /// A document.
        pub struct AbcDocument(String);

        /// Reads a document.
        ///
        /// # Safety
        ///
        /// `text` must be a zero-terminated string.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_document_read(
            text: *const c_char,
            document: *mut *mut AbcDocument,
        ) -> AbcStatus { todo!() }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_document_free(document: *mut AbcDocument) {}
        "#,
        "",
    )
    .unwrap();

    let read = get_function(&abi, "abc_document_read");
    let document = ValueType::Handle("AbcDocument".to_owned());
    assert_eq!(read.returns, Returns::Status);
    assert_eq!(read.docs, "Reads a document.");
    assert_eq!(
        get_passes(read),
        [(ValueType::Text, Pass::Value), (document, Pass::Out)]
    );
    assert_eq!(abi.handles.len(), 1);
    assert_eq!(abi.handles[0].name, "AbcDocument");
    assert_eq!(abi.handles[0].docs, "A document.");
    assert_eq!(abi.handles[0].free, "abc_document_free");
}

#[test]
fn an_array_is_counted_by_the_length_named_for_it() {
    let abi = classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_add(
            qubits: *const *const c_char,
            qubit_count: usize,
            samples: *const f64,
            samples_length: usize,
        ) -> AbcStatus { todo!() }
        "#,
        "",
    )
    .unwrap();

    let qubit_count = "qubit_count".to_owned();
    let samples_length = "samples_length".to_owned();
    assert_eq!(
        get_passes(get_function(&abi, "abc_add")),
        [
            (
                ValueType::Text,
                Pass::Array {
                    length: qubit_count
                }
            ),
            (ValueType::Usize, Pass::Length),
            (
                ValueType::F64,
                Pass::Array {
                    length: samples_length
                }
            ),
            (ValueType::Usize, Pass::Length),
        ]
    );
}

#[test]
fn a_pointer_nothing_counts_is_a_value_that_may_be_left_out() {
    let abi = classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_pulse(duration: f64, sigma: *const f64) -> AbcStatus { todo!() }
        "#,
        "",
    )
    .unwrap();

    assert_eq!(
        get_passes(get_function(&abi, "abc_pulse")),
        [
            (ValueType::F64, Pass::Value),
            (ValueType::F64, Pass::Optional)
        ]
    );
}

#[test]
fn a_length_no_array_names_is_refused_until_the_settings_state_its_arrays() {
    let text = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_stretch(
            names: *const *const c_char,
            factors: *const f64,
            count: usize,
        ) -> AbcStatus { todo!() }
    "#;

    let message = get_message(classify_text(text, ""));
    assert!(
        message.starts_with("src/lib.rs: abc_stretch: `names`: it is an array of texts"),
        "{message}"
    );

    let settings = r#"arrays.abc_stretch = { names = "count", factors = "count" }"#;
    let abi = classify_text(text, settings).unwrap();
    let count = || "count".to_owned();
    assert_eq!(
        get_passes(get_function(&abi, "abc_stretch")),
        [
            (ValueType::Text, Pass::Array { length: count() }),
            (ValueType::F64, Pass::Array { length: count() }),
            (ValueType::Usize, Pass::Length),
        ]
    );
}

#[test]
fn a_length_that_counts_no_array_is_refused_rather_than_passed_as_a_number() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_add(values: *const f64, count: usize) -> AbcStatus { todo!() }
        "#,
        "",
    ));

    assert!(
        message.starts_with("src/lib.rs: abc_add: `count`: it reads as the length of an array"),
        "{message}"
    );
}

#[test]
fn an_array_the_library_keeps_is_given_with_a_length_it_writes() {
    let abi = classify_text(
        r#"
        pub struct AbcNumbers(Vec<u64>);

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_numbers_get(
            numbers: *const AbcNumbers,
            values: *mut *const u64,
            value_count: *mut usize,
        ) -> AbcStatus { todo!() }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_numbers_free(numbers: *mut AbcNumbers) {}
        "#,
        "",
    )
    .unwrap();

    let passes = get_passes(get_function(&abi, "abc_numbers_get"));
    let length = "value_count".to_owned();
    assert_eq!(passes[1], (ValueType::U64, Pass::OutArray { length }));
    assert_eq!(passes[2], (ValueType::Usize, Pass::OutLength));
}

#[test]
fn a_text_the_library_gives_away_is_freed_by_free_string() {
    let text = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_to_json(json: *mut *mut c_char) -> AbcStatus { todo!() }
    "#;
    let free_string = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_free_string(text: *mut c_char) {}
    "#;

    let message = get_message(classify_text(text, ""));
    assert_eq!(
        message,
        "a function gives a text away, and there is no `abc_free_string` to free it with"
    );

    let abi = classify_text(&format!("{text}{free_string}"), "").unwrap();
    assert_eq!(abi.free_text.as_deref(), Some("abc_free_string"));
    assert_eq!(
        get_passes(get_function(&abi, "abc_to_json")),
        [(ValueType::OwnedText, Pass::Out)]
    );
}

#[test]
fn a_text_the_library_keeps_is_given_as_a_pointer_to_a_constant_text() {
    let abi = classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_get_name(index: usize, name: *mut *const c_char) -> AbcStatus {
            todo!()
        }
        "#,
        "",
    )
    .unwrap();

    assert_eq!(
        get_passes(get_function(&abi, "abc_get_name")),
        [
            (ValueType::Usize, Pass::Value),
            (ValueType::Text, Pass::Out)
        ]
    );
}

#[test]
fn a_struct_is_marked_by_the_way_it_crosses_and_one_nothing_passes_is_left_out() {
    let abi = classify_text(
        r#"
        pub const ABC_MAX_POINTS: usize = 3;

        #[repr(C)]
        pub struct AbcPoint { pub x: f64, pub y: f64 }

        /// A line.
        #[repr(C)]
        pub struct AbcLine {
            /// Its points.
            pub points: [AbcPoint; ABC_MAX_POINTS],
            pub count: usize,
            pub label: *const c_char,
            pub width: *const f64,
        }

        #[repr(C)]
        pub struct AbcColor { pub red: u8 }

        #[repr(C)]
        pub struct AbcUnused { pub value: u32 }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_get_line(index: usize, line: *mut AbcLine) -> AbcStatus {
            todo!()
        }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_set_color(color: AbcColor) -> AbcStatus { todo!() }
        "#,
        r#"arrays.AbcLine = { points = "count" }"#,
    )
    .unwrap();

    let names: Vec<&str> = abi.structs.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["AbcColor", "AbcLine", "AbcPoint"]);
    let line = get_struct(&abi, "AbcLine");
    assert_eq!((line.is_input, line.is_output), (false, true));
    assert_eq!(line.docs, "A line.");
    assert_eq!(line.fields[0].docs, "Its points.");
    assert_eq!(
        line.fields[0].pass,
        Pass::FixedArray {
            size: 3,
            length: Some("count".to_owned())
        }
    );
    assert_eq!(line.fields[1].pass, Pass::Length);
    assert_eq!(line.fields[2].value, ValueType::Text);
    assert_eq!(line.fields[3].pass, Pass::Optional);
    let point = get_struct(&abi, "AbcPoint");
    assert_eq!((point.is_input, point.is_output), (false, true));
    let color = get_struct(&abi, "AbcColor");
    assert_eq!((color.is_input, color.is_output), (true, false));
}

#[test]
fn the_functions_that_read_an_error_are_found_by_their_names() {
    let abi = classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_last_error_detail() -> *const c_char { todo!() }
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_last_error_line() -> u32 { 0 }
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_last_error_column() -> u32 { 0 }
        "#,
        "",
    )
    .unwrap();

    assert_eq!(abi.errors.detail.as_deref(), Some("abc_last_error_detail"));
    assert_eq!(abi.errors.line.as_deref(), Some("abc_last_error_line"));
    assert_eq!(abi.errors.column.as_deref(), Some("abc_last_error_column"));
    let offered = (abi.functions.iter()).filter(|item| crate::abi::is_called_by_users(&abi, item));
    let offered: Vec<&str> = offered.map(|item| item.name.as_str()).collect();
    assert_eq!(offered, ["abc_ping"]);
}

#[test]
fn the_functions_are_sorted_by_name_and_marked_long_by_the_settings() {
    let abi = classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_run() -> AbcStatus { todo!() }
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_check() -> AbcStatus { todo!() }
        "#,
        r#"long = ["abc_r*"]"#,
    )
    .unwrap();

    let names: Vec<&str> = abi
        .functions
        .iter()
        .map(|item| item.name.as_str())
        .collect();
    assert_eq!(
        names,
        ["abc_check", "abc_last_error_message", "abc_ping", "abc_run"]
    );
    assert!(get_function(&abi, "abc_run").is_long);
    assert!(!get_function(&abi, "abc_check").is_long);
}

#[test]
fn a_function_that_does_not_start_with_the_prefix_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn xyz_run() -> AbcStatus { todo!() }
        "#,
        "",
    ));

    assert_eq!(
        message,
        "src/lib.rs: xyz_run: its name does not start with `abc_`"
    );
}

#[test]
fn a_parameter_that_is_a_callback_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_watch(callback: extern "C" fn(u32)) -> AbcStatus { todo!() }
        "#,
        "",
    ));

    assert_eq!(
        message,
        "src/lib.rs: abc_watch: parameter `callback`: its type is no name, pointer or array"
    );
}

#[test]
fn a_type_the_generator_does_not_know_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_set(value: f32) -> AbcStatus { todo!() }
        "#,
        "",
    ));

    assert!(
        message.starts_with("src/lib.rs: abc_set: `value`: `f32` is no type the generator knows"),
        "{message}"
    );
}

#[test]
fn a_handle_nothing_frees_is_refused() {
    let message = get_message(classify_text(
        r#"
        pub struct AbcDocument(String);

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_document_new(document: *mut *mut AbcDocument) -> AbcStatus {
            todo!()
        }
        "#,
        "",
    ));

    assert!(
        message.starts_with("nothing frees a `AbcDocument`"),
        "{message}"
    );
}

#[test]
fn a_result_before_an_input_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_get(value: *mut f64, index: u32) -> AbcStatus { todo!() }
        "#,
        "",
    ));

    assert!(
        message.starts_with("src/lib.rs: abc_get: `value`: it is a pointer the function may write"),
        "{message}"
    );
}

#[test]
fn a_function_that_returns_a_struct_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[repr(C)]
        pub struct AbcPoint { pub x: f64 }

        #[unsafe(no_mangle)]
        pub extern "C" fn abc_get_point() -> AbcPoint { todo!() }
        "#,
        "",
    ));

    assert_eq!(
        message,
        "src/lib.rs: abc_get_point: it returns what is no status, number or text the library keeps"
    );
}

#[test]
fn a_setting_that_names_nothing_is_refused() {
    let message = get_message(classify_text("", r#"long = ["abc_gone"]"#));
    assert_eq!(
        message,
        "bindings.toml: `abc_gone` under `long` names no function"
    );

    let message = get_message(classify_text("", r#"arrays.AbcGone = { a = "b" }"#));
    assert_eq!(
        message,
        "bindings.toml: [arrays.AbcGone] names no function or struct"
    );
}

#[test]
fn an_abi_without_a_message_for_a_failure_is_refused() {
    let mut source = Source::default();
    let text = r#"
        #[repr(C)]
        pub enum AbcStatus { ABC_OK = 0 }

        #[unsafe(no_mangle)]
        pub extern "C" fn abc_ping() -> AbcStatus { todo!() }
    "#;
    add_source_text(&mut source, "src/lib.rs", text).unwrap();
    let manifest = Manifest {
        package: "abc-ffi".to_owned(),
        library: "abc_ffi".to_owned(),
        version: "1.2.3".to_owned(),
    };

    let outcome = classify(&source, &manifest, "abc_", &Settings::default());

    assert!(
        get_message(outcome).starts_with("there is no `abc_last_error_message`"),
        "the ABI was taken"
    );
}
