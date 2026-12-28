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
use crate::abi::{Function, InternalLayer, Pass, Returns, Struct, ValueType};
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
fn a_pointer_beside_what_reads_as_a_length_is_refused_rather_than_taken_for_one_value() {
    let functions = [
        "fn abc_sum(values: *const f64, n: usize, total: *mut f64)",
        "fn abc_sum(values: *const f64, values_count: u32)",
        "fn abc_sum(len: usize, values: *mut f64)",
        "fn abc_sum(values: *const AbcStatus, num_values: i64)",
    ];
    for function in functions {
        let text =
            format!("#[unsafe(no_mangle)] pub unsafe extern \"C\" {function} -> AbcStatus {{}}");
        let message = get_message(classify_text(&text, ""));
        assert!(
            message.starts_with("src/lib.rs: abc_sum: `values`: it is taken for one value, and `"),
            "{function}: {message}"
        );
    }
}

#[test]
fn a_field_beside_what_reads_as_a_length_is_refused_too() {
    let message = get_message(classify_text(
        r#"
        #[repr(C)]
        pub struct AbcBuffer { pub data: *const f64, pub size: usize }
        "#,
        "",
    ));

    assert!(
        message.starts_with("AbcBuffer: `data`: it is taken for one value, and `size` beside it"),
        "{message}"
    );
}

#[test]
fn the_settings_state_what_is_one_value_though_it_reads_as_an_array_or_its_length() {
    let text = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_bin(width: *const f64, num_bins: u32, mean: *mut f64) -> AbcStatus {}
    "#;

    let by_pointers = classify_text(text, r#"values.abc_bin = ["width", "mean"]"#).unwrap();
    let by_number = classify_text(text, r#"values.abc_bin = ["num_bins"]"#).unwrap();

    assert_eq!(by_pointers, by_number);
    assert_eq!(
        get_passes(get_function(&by_number, "abc_bin")),
        [
            (ValueType::F64, Pass::Optional),
            (ValueType::U32, Pass::Value),
            (ValueType::F64, Pass::Out),
        ]
    );
    let message = get_message(classify_text(text, r#"values.abc_bin = ["widths"]"#));
    assert!(
        message.contains("`widths`: bindings.toml lists it under [values]"),
        "{message}"
    );
}

#[test]
fn a_number_named_as_a_length_with_no_pointer_beside_it_is_a_number() {
    let abi = classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_resize(size: usize, num_bins: u32) -> AbcStatus { todo!() }
        "#,
        "",
    )
    .unwrap();

    assert_eq!(
        get_passes(get_function(&abi, "abc_resize")),
        [
            (ValueType::Usize, Pass::Value),
            (ValueType::U32, Pass::Value)
        ]
    );
}

#[test]
fn a_pointer_to_bytes_that_nothing_counts_is_refused_until_the_settings_say_it_is_one() {
    let text = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_greet(name: *const u8) -> AbcStatus { todo!() }
    "#;

    let message = get_message(classify_text(text, ""));
    assert!(
        message.starts_with("src/lib.rs: abc_greet: `name`: it points to bytes"),
        "{message}"
    );

    let abi = classify_text(text, r#"values.abc_greet = ["name"]"#).unwrap();
    assert_eq!(
        get_passes(get_function(&abi, "abc_greet")),
        [(ValueType::U8, Pass::Optional)]
    );
}

#[test]
fn a_length_named_for_a_text_is_refused_until_the_settings_say_it_counts_something_else() {
    let functions = [
        "fn abc_text(text: *const c_char, text_length: usize)",
        "fn abc_text(text: *const c_char, text_len: u32)",
        "fn abc_text(text: *mut *const c_char, text_size: *mut usize)",
        "fn abc_text(text: *mut *mut c_char, text_count: *mut i32)",
    ];
    for function in functions {
        let text = format!(
            r#"
            #[unsafe(no_mangle)]
            pub unsafe extern "C" {function} -> AbcStatus {{ todo!() }}
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn abc_free_string(text: *mut c_char) {{}}
            "#
        );

        let message = get_message(classify_text(&text, ""));

        assert!(message.contains("abc_text: `text_"), "{message}");
        assert!(
            message.contains("the length of the text `text`"),
            "{message}"
        );
    }

    let text = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_find(word: *const c_char, word_count: usize) -> AbcStatus { todo!() }
    "#;
    let abi = classify_text(text, r#"values.abc_find = ["word_count"]"#).unwrap();
    assert_eq!(
        get_passes(get_function(&abi, "abc_find")),
        [
            (ValueType::Text, Pass::Value),
            (ValueType::Usize, Pass::Value)
        ]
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
fn what_frees_a_handle_is_told_by_its_name_or_stated() {
    let text = r#"
        pub struct AbcThing(String);

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_new(thing: *mut *mut AbcThing) -> AbcStatus { todo!() }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_reset(thing: *mut AbcThing) {}

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_release(thing: *mut AbcThing) {}
    "#;
    let free = r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_free(thing: *mut AbcThing) {}
    "#;

    let message = get_message(classify_text(text, ""));
    assert!(
        message.starts_with("nothing frees a `AbcThing`"),
        "{message}"
    );

    let by_name = classify_text(&format!("{text}{free}"), "").unwrap();
    assert_eq!(by_name.handles[0].free, "abc_thing_free");

    let stated = classify_text(text, r#"free.AbcThing = "abc_thing_release""#).unwrap();
    assert_eq!(stated.handles[0].free, "abc_thing_release");

    let message = get_message(classify_text(text, r#"free.AbcThing = "abc_thing_new""#));
    assert!(
        message.starts_with("bindings.toml: `abc_thing_new` under [free] is no function"),
        "{message}"
    );
    let message = get_message(classify_text(text, r#"free.AbcGone = "abc_thing_release""#));
    assert_eq!(
        message,
        "bindings.toml: `AbcGone` under [free] names no handle"
    );
}

#[test]
fn a_handle_is_read_by_one_thread_at_a_time_unless_the_settings_share_it() {
    let text = r#"
        pub struct AbcThing(u8);

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_new(thing: *mut *mut AbcThing) -> AbcStatus { todo!() }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_free(thing: *mut AbcThing) {}
    "#;

    let own = classify_text(text, "").unwrap();
    let shared = classify_text(text, r#"shared = ["AbcThing"]"#).unwrap();
    let message = get_message(classify_text(text, r#"shared = ["AbcGone"]"#));

    assert!(!own.handles[0].is_shared);
    assert!(shared.handles[0].is_shared);
    assert_eq!(
        message,
        "bindings.toml: `AbcGone` under `shared` names no handle"
    );
}

#[test]
fn the_settings_state_which_function_says_how_many_bytes_a_handle_holds() {
    let text = r#"
        pub struct AbcThing(u8);

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_new(thing: *mut *mut AbcThing) -> AbcStatus { todo!() }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_get_memory_size(thing: *const AbcThing) -> usize { 0 }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_get_count(thing: *const AbcThing) -> u32 { 0 }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_thing_free(thing: *mut AbcThing) {}
    "#;
    let state = |function: &str| format!("[memory]\nAbcThing = \"{function}\"");

    let own = classify_text(text, "").unwrap();
    let stated = classify_text(text, &state("abc_thing_get_memory_size")).unwrap();
    let wrong = get_message(classify_text(text, &state("abc_thing_get_count")));
    let gone = get_message(classify_text(
        text,
        "[memory]\nAbcGone = \"abc_thing_get_count\"",
    ));

    assert_eq!(own.handles[0].memory, None);
    let memory = stated.handles[0].memory.as_deref();
    assert_eq!(memory, Some("abc_thing_get_memory_size"));
    assert_eq!(
        wrong,
        "bindings.toml: `abc_thing_get_count` under [memory] is no function that takes only a \
         `AbcThing` and returns a `usize`"
    );
    assert_eq!(
        gone,
        "bindings.toml: `AbcGone` under [memory] names no handle"
    );
}

#[test]
fn a_function_that_returns_a_value_and_writes_a_result_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_count(scale: f64, mean: *mut f64) -> usize { todo!() }
        "#,
        "",
    ));

    assert!(
        message.starts_with("src/lib.rs: abc_count: `mean`: the function writes it and returns"),
        "{message}"
    );
}

#[test]
fn a_function_named_as_the_version_of_the_layers_is_refused() {
    let message = get_message(classify_text(
        r#"
        #[unsafe(no_mangle)]
        pub extern "C" fn abc_version() -> *const c_char { todo!() }
        "#,
        "",
    ));

    assert!(
        message.starts_with("src/lib.rs: abc_version: every layer has a constant of this name"),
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
        "bindings.toml: `AbcGone` under [arrays] names no function or struct"
    );

    let message = get_message(classify_text("", r#"values.abc_gone = ["a"]"#));
    assert_eq!(
        message,
        "bindings.toml: `abc_gone` under [values] names no function or struct"
    );

    let message = get_message(classify_text("", r#"required.abc_gone = ["a"]"#));
    assert_eq!(
        message,
        "bindings.toml: `abc_gone` under [required] names no function"
    );
}

#[test]
fn the_settings_state_which_pointer_to_one_value_must_be_given() {
    let text = r#"
        #[repr(C)]
        pub struct AbcPoint { pub x: f64 }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn abc_move(point: *const AbcPoint, by: *const f64, name: *const c_char) -> AbcStatus {}
    "#;

    let abi = classify_text(text, r#"required.abc_move = ["point"]"#).unwrap();

    assert_eq!(
        get_passes(get_function(&abi, "abc_move")),
        [
            (ValueType::Struct("AbcPoint".to_owned()), Pass::Required),
            (ValueType::F64, Pass::Optional),
            (ValueType::Text, Pass::Value),
        ]
    );
    let cases = [
        (
            "name",
            "`name`: bindings.toml lists it under [required], and it is no pointer to one value",
        ),
        (
            "gone",
            "`gone`: bindings.toml lists it under [required], and there is no `gone`",
        ),
    ];
    for (name, expected) in cases {
        let settings = format!(r#"required.abc_move = ["{name}"]"#);
        let message = get_message(classify_text(text, &settings));
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn what_the_settings_skip_is_left_out_with_the_types_only_it_reaches() {
    let text = r#"
        pub struct AbcTwin(u8);
        #[repr(C)] pub struct AbcRack { pub port: u16 }
        #[repr(C)] pub enum AbcTwinKind { ABC_SLOW = 0 }
        #[repr(C)] pub struct AbcTwinOptions { pub kind: AbcTwinKind }
        #[no_mangle] pub unsafe extern "C" fn abc_twin_get_rack(twin: *const AbcTwin, rack: *mut AbcRack) -> AbcStatus {}
        #[no_mangle] pub unsafe extern "C" fn abc_twin_stop(twin: *mut AbcTwin) {}
    "#;

    let whole = classify_text(text, "").unwrap();
    let abi = classify_text(
        text,
        r#"skip = ["abc_twin_*", "AbcTwinKind", "AbcTwinOptions"]"#,
    )
    .unwrap();

    assert!(whole.handles.iter().any(|handle| handle.name == "AbcTwin"));
    let names = serde_json::to_string(&abi).unwrap();
    assert!(
        !names.contains("win") && !names.contains("AbcRack"),
        "{names}"
    );
    let message = get_message(classify_text("", r#"skip = ["abc_gone"]"#));
    assert!(message.contains("`abc_gone` under `skip`"), "{message}");
    let message = get_message(classify_text(text, r#"skip = ["AbcTwinKind"]"#));
    assert!(message.contains("`AbcTwinKind` is no type"), "{message}");
    assert!(
        message.ends_with("that `skip` in bindings.toml does not name"),
        "{message}"
    );
}

#[test]
fn the_settings_name_the_class_a_failure_is_thrown_as() {
    let settings = r#"
        [errors]
        dart = "../../errors.dart#AbcException"
        java = "abc.AbcException"
        javascript = "../errors.js#AbcError"
        python = "..errors#AbcError"
    "#;

    let abi = classify_text("", settings).unwrap();

    assert_eq!(abi.error_classes.csharp, None);
    assert_eq!(
        abi.error_classes.dart.as_deref(),
        Some("../../errors.dart#AbcException")
    );
    assert_eq!(abi.error_classes.java.as_deref(), Some("abc.AbcException"));
    assert_eq!(
        abi.error_classes.javascript.as_deref(),
        Some("../errors.js#AbcError")
    );
    assert_eq!(
        abi.error_classes.python.as_deref(),
        Some("..errors#AbcError")
    );
}

#[test]
fn an_error_class_that_no_language_could_name_is_refused() {
    for name in ["", "Abc.", "Abc Exception", "Abc.1st"] {
        let message = get_message(classify_text("", &format!("errors.csharp = \"{name}\"")));
        assert_eq!(
            message,
            format!("bindings.toml: `{name}` under [errors] is no name of a class")
        );
    }
    for name in ["AbcError", "#AbcError", "../errors.js#", "a'b#AbcError"] {
        let message = get_message(classify_text(
            "",
            &format!("errors.javascript = \"{name}\""),
        ));
        assert!(message.contains("is no module, `#` and class"), "{message}");
    }
    for name in ["AbcError", "#AbcError", "..errors#", "../errors#AbcError"] {
        let message = get_message(classify_text("", &format!("errors.python = \"{name}\"")));
        assert!(message.contains("is no module, `#` and class"), "{message}");
    }
    for path in ["", "abc failure", "abc\\failure"] {
        let message = get_message(classify_text("", &format!("errors.go = '{path}'")));
        assert_eq!(
            message,
            format!("bindings.toml: `{path}` under [errors] is no path of a package of Go")
        );
    }
}

#[test]
fn the_settings_name_the_languages_whose_layer_is_internal() {
    let settings: Settings = toml::from_str(r#"internal = ["csharp", "java"]"#).unwrap();
    assert_eq!(
        settings.internal,
        [InternalLayer::Csharp, InternalLayer::Java]
    );

    let error = toml::from_str::<Settings>(r#"internal = ["ruby"]"#).unwrap_err();
    assert!(error.message().contains("ruby"), "{error}");
}

#[test]
fn an_internal_layer_with_no_error_class_of_the_wrapper_is_refused() {
    for language in ["csharp", "java"] {
        let settings = format!(r#"internal = ["{language}"]"#);
        let message = get_message(classify_text("", &settings));
        let expected = format!("`{language}` under [errors]");
        assert!(message.contains(&expected), "{message}");
    }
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
