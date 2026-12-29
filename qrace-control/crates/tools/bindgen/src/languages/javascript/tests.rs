// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

use super::generate;
use super::types::{get_addon_name, get_constant_name, get_function_name, get_parameter_name};
use crate::abi::Abi;
use crate::languages::tests::{get_abi_with_copy_among_results, get_abi_with_required_scale};
use crate::languages::tests::{get_abi_with_memory, get_small_abi};

/// The text of one generated file.
fn get_text(abi: &Abi, path: &str) -> String {
    let files = generate(abi).unwrap();
    let file = files.iter().find(|file| file.path == path);
    file.unwrap_or_else(|| panic!("no {path}")).text.clone()
}

#[test]
fn the_layer_is_an_addon_a_script_and_its_declarations() {
    let files = generate(&get_small_abi()).unwrap();

    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let expected = [
        "addon/Cargo.toml",
        "addon/build.rs",
        "addon/src/lib.rs",
        "addon/src/generated.rs",
        "index.js",
        "index.d.ts",
    ];
    assert_eq!(paths, expected);
    for file in files {
        let mark = if file.path.ends_with(".toml") {
            "#"
        } else {
            "//"
        };
        assert!(
            file.text.starts_with(&format!("{mark} Part of abc.\n")),
            "{}",
            file.path
        );
        assert!(file.text.contains("by qrace-control-bindgen. Do not edit."));
    }
}

#[test]
fn the_addon_is_a_crate_that_links_the_library() {
    let manifest = get_text(&get_small_abi(), "addon/Cargo.toml");
    let addon = get_text(&get_small_abi(), "addon/src/generated.rs");

    assert!(manifest.contains("name = \"abc-node\""));
    assert!(manifest.contains("abc-ffi.workspace = true"));
    assert!(addon.contains("use abc_ffi as _;"));
    assert!(addon.contains(
        "pub fn abc_drawing_render(drawing: *mut c_void, is_dark: bool, svg: *mut *mut c_char) -> i32;"
    ));
}

#[test]
fn a_long_function_runs_off_the_event_loop_and_waits_for_its_handles() {
    let addon = get_text(&get_small_abi(), "addon/src/generated.rs");

    assert!(addon.contains(
        "pub fn abc_drawing_render<'env>(env: &'env Env, drawing: Option<&NativeHandle>, \
         is_dark: bool) -> Result<Object<'env>> {"
    ));
    assert!(addon.contains(
        "    let handles = vec![drawing.clone()];\n    \
         LongCall::start(env, handles, move || call_abc_drawing_render(drawing, is_dark, true))"
    ));
    assert!(addon.contains("let holds = Holds::new(&[(&drawing, \"AbcDrawing\")], is_waiting)?;"));
    assert!(addon.contains("let drawing_native = holds.get_pointer(&drawing);"));
}

#[test]
fn a_call_takes_all_its_handles_at_once() {
    let addon = get_text(&get_small_abi(), "addon/src/generated.rs");

    assert!(addon.contains(
        "let holds = Holds::new(&[(&drawing, \"AbcDrawing\"), (&other, \"AbcDrawing\")], is_waiting)?;"
    ));
}

#[test]
fn a_short_function_runs_at_once_and_gives_its_handle() {
    let addon = get_text(&get_small_abi(), "addon/src/generated.rs");

    assert!(addon.contains("-> Result<NativeHandle> {"));
    assert!(addon.contains("call_abc_drawing_new(name, lines, scale)"));
    assert!(addon.contains("let line_count_native = get_length(\"line_count\", &[lines.len()])?;"));
    assert!(addon.contains(
        "let drawing_read = make_handle(drawing_native, library::abc_drawing_free, \"AbcDrawing\", false, None);"
    ));
}

#[test]
fn a_handle_says_whether_several_threads_may_read_it() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "addon/src/generated.rs").contains("\"AbcDrawing\", false, None);"));

    abi.handles[0].is_shared = true;

    assert!(get_text(&abi, "addon/src/generated.rs").contains("\"AbcDrawing\", true, None);"));
}

#[test]
fn a_struct_is_an_object_copied_to_and_from_what_c_reads() {
    let addon = get_text(&get_small_abi(), "addon/src/generated.rs");

    assert!(addon.contains("pub struct AbcLineNative {"));
    assert!(addon.contains("tags: [u8; 2],"));
    assert!(addon.contains("#[napi(js_name = \"isClosed\")]"));
    assert!(addon.contains("pub points: Vec<AbcPoint>,"));
    assert!(
        addon.contains(
            "let color_native = check_enum(\"AbcColor\", &ABC_COLOR_VALUES, self.color)?;"
        )
    );
    assert!(addon.contains("unsafe fn from_native(native: &AbcLineNative) -> Result<Self> {"));
}

#[test]
fn the_script_wraps_handles_and_throws_the_error_of_the_abi() {
    let script = get_text(&get_small_abi(), "index.js");

    assert!(script.contains("process.env.ABC_ADDON ?? join(__dirname, 'abc.node')"));
    assert!(script.contains("class AbcError extends Error {"));
    assert!(script.contains("class AbcDrawing extends AbcHandle {}"));
    assert!(script.contains("RED: 0,"));
    assert!(script.contains("async function drawingRender(drawing, isDark) {"));
    assert!(script.contains(
        "return await addon.abcDrawingRender(unwrap(drawing, AbcDrawing, 'drawing'), isDark);"
    ));
    assert!(script.contains("return new AbcDrawing(addon.abcDrawingNew(name, lines, scale));"));
    assert!(script.contains("throw convert(error);"));
}

#[test]
fn the_declarations_say_what_each_function_takes_and_gives() {
    let declarations = get_text(&get_small_abi(), "index.d.ts");

    assert!(declarations.contains(
        "export declare function drawingRender(drawing: AbcDrawing | null, isDark: boolean): \
         Promise<string | null>;"
    ));
    assert!(declarations.contains(
        "export declare function drawingGetSize(drawing: AbcDrawing | null): \
         { width: number; height: number };"
    ));
    assert!(declarations.contains(
        "export declare function drawingGetWeights(drawing: AbcDrawing | null): Float64Array;"
    ));
    assert!(declarations.contains("label?: string;"));
    assert!(declarations.contains("weight?: number;"));
    assert!(
        declarations.contains("export type AbcColor = (typeof AbcColor)[keyof typeof AbcColor];")
    );
}

#[test]
fn a_type_with_the_name_of_one_the_layer_adds_is_refused() {
    let mut abi = get_small_abi();
    abi.handles[0].name = "NativeHandle".to_owned();

    let error = generate(&abi).err().unwrap();

    assert!(
        error
            .message
            .contains("`NativeHandle` is a type of the ABI"),
        "{}",
        error.message
    );
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_function_name(&abi, "abc_new"), "new_");
    assert_eq!(get_function_name(&abi, "abc_delete"), "delete_");
    assert_eq!(get_function_name(&abi, "abc_addon"), "addon_");
    assert_eq!(get_function_name(&abi, "abc_convert"), "convert_");
    assert_eq!(get_function_name(&abi, "abc_unwrap"), "unwrap_");
    assert_eq!(get_constant_name(&abi, "ABC_NATIVE"), "NATIVE_");
    assert_eq!(get_parameter_name("unwrap"), "unwrap_");
    assert_eq!(get_addon_name("arena"), "arena_");
}

#[test]
fn an_array_of_doubles_is_copied_to_memory_of_javascripts_own() {
    let addon = get_text(&get_small_abi(), "addon/src/generated.rs");

    assert!(addon.contains(
        "let weights_read = Floats(unsafe { read_array(weights_native, weight_count_native) });"
    ));
    assert!(addon.contains("impl ToNapiValue for Floats {"));
}

#[test]
fn a_failure_is_thrown_as_the_class_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    abi.error_classes.javascript = Some("../errors.js#DrawingError".to_owned());

    let script = get_text(&abi, "index.js");

    assert!(script.contains("const { DrawingError: WrapperError } = require('../errors.js');"));
    assert!(script.contains("return new WrapperError(fields.kind, fields.message, "));
    assert!(!script.contains("AbcError"));
    assert!(!get_text(&abi, "index.d.ts").contains("extends Error"));
}

#[test]
fn a_pointer_that_must_be_given_is_the_value_itself() {
    let abi = get_abi_with_required_scale();
    let addon = get_text(&abi, "addon/src/generated.rs");
    let types = get_text(&abi, "index.d.ts");

    assert!(addon.contains("lines: Vec<AbcLine>, scale: f64) -> Result<NativeHandle>"));
    assert!(addon.contains("let scale_native = arena.value(scale_native);"));
    assert!(types.contains("lines: AbcLine[], scale: number): AbcDrawing;"));
}

#[test]
fn a_handle_among_several_results_is_wrapped_in_its_class() {
    let abi = get_abi_with_copy_among_results();

    let addon = get_text(&abi, "addon/src/generated.rs");
    assert!(addon.contains("    #[napi(js_name = \"copy\")]\n    pub copy: NativeHandle,\n"));
    assert!(addon.contains(
        "let copy_read = make_handle(copy_native, library::abc_drawing_free, \"AbcDrawing\", false, None);"
    ));
    let script = get_text(&abi, "index.js");
    assert!(script.contains(
        "    const results = addon.abcDrawingGetSize(unwrap(drawing, AbcDrawing, 'drawing'));\n    \
         results.copy = new AbcDrawing(results.copy);\n    return results;\n"
    ));
    let declarations = get_text(&abi, "index.d.ts");
    assert!(declarations.contains("{ width: number; height: number; copy: AbcDrawing };"));
}

#[test]
fn a_handle_tells_the_collector_how_many_bytes_the_library_says_it_holds() {
    let abi = get_abi_with_memory();

    let addon = get_text(&abi, "addon/src/generated.rs");
    assert!(addon.contains(
        "make_handle(drawing_native, library::abc_drawing_free, \"AbcDrawing\", false, \
         Some(library::abc_drawing_get_memory_size))"
    ));
    let script = get_text(&abi, "index.js");
    assert!(script.contains(
        "class AbcDrawing extends AbcHandle {\n  constructor(native) {\n    super(native);\n    \
         native.tellMemory();\n  }\n}\n"
    ));
    let small = get_text(&get_small_abi(), "addon/src/generated.rs");
    assert!(small.contains("\"AbcDrawing\", false, None)"));
}
