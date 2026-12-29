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
use super::types::{get_constant_name, get_function_name, get_local_name};
use crate::abi::{Abi, InternalLayer};
use crate::languages::tests::{get_abi_with_required_scale, get_small_abi};

/// The text of the generated file of a class.
fn get_text(abi: &Abi, class_name: &str) -> String {
    let path = format!("abc/generated/{class_name}.java");
    let files = generate(abi).unwrap();
    let file = files.iter().find(|file| file.path == path);
    file.unwrap_or_else(|| panic!("no {path}")).text.clone()
}

#[test]
fn every_class_has_a_file_in_the_folder_of_its_package() {
    let files = generate(&get_small_abi()).unwrap();

    let mut paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    paths.sort_unstable();
    let expected = [
        "AbcApi",
        "AbcColor",
        "AbcDrawing",
        "AbcException",
        "AbcHandle",
        "AbcLine",
        "AbcPoint",
        "AbcStatus",
        "Memory",
        "Native",
    ];
    assert_eq!(
        paths,
        expected.map(|name| format!("abc/generated/{name}.java"))
    );
    for file in files {
        assert!(
            file.text.starts_with("// Part of abc.\n//\n"),
            "{}",
            file.path
        );
        assert!(file.text.contains("by qrace-control-bindgen. Do not edit."));
        assert!(file.text.contains("package abc.generated;"));
    }
}

#[test]
fn a_field_named_as_a_parameter_of_write_is_still_written() {
    let mut abi = get_small_abi();
    let point = abi.structs.iter_mut().find(|item| item.name == "AbcPoint");
    point.unwrap().fields[0].name = "offset".to_owned();

    let point = get_text(&abi, "AbcPoint");

    assert!(point.contains("void write(MemorySegment memory, long offset, Arena arena) {"));
    assert!(
        point.contains("memory.set(JAVA_DOUBLE, offset + 0, this.offset);"),
        "{point}"
    );
}

#[test]
fn a_handle_closes_itself_with_its_own_function() {
    let handle = get_text(&get_small_abi(), "AbcDrawing");

    assert!(handle.contains("public final class AbcDrawing extends AbcHandle {"));
    assert!(handle.contains("super(pointer, Native::abc_drawing_free, false);"));
}

#[test]
fn a_handle_says_whether_several_threads_may_read_it() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "AbcDrawing").contains("abc_drawing_free, false);"));

    abi.handles[0].is_shared = true;

    assert!(get_text(&abi, "AbcDrawing").contains("abc_drawing_free, true);"));
}

#[test]
fn a_function_is_declared_as_c_has_it() {
    let native = get_text(&get_small_abi(), "Native");

    assert!(native.contains("System.mapLibraryName(\"abc_ffi\")"));
    assert!(native.contains(
        "abc_drawing_render_handle = find(\"abc_drawing_render\", \
         FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BOOLEAN, ADDRESS));"
    ));
    assert!(native.contains(
        "static int abc_drawing_render(MemorySegment drawing, boolean isDark, MemorySegment svg) {"
    ));
}

#[test]
fn a_function_holds_its_handles_checks_its_status_and_returns_its_result() {
    let functions = get_text(&get_small_abi(), "AbcApi");

    assert!(functions.contains(
        "public static AbcDrawing drawingNew(String name, AbcLine[] lines, Double scale) {"
    ));
    assert!(
        functions.contains("long lineCountNative = Memory.length(\"line_count\", lines.length);")
    );
    assert!(functions.contains("return new AbcDrawing(drawingNative.get(ADDRESS, 0));"));
    assert!(
        functions
            .contains("public static String drawingRender(AbcDrawing drawing, boolean isDark) {")
    );
    assert!(functions.contains("MemorySegment drawingNative = uses.getPointer(drawing);"));
    assert!(functions.contains("return takeText(svgNative.get(ADDRESS, 0));"));
}

#[test]
fn a_call_takes_all_its_handles_at_once() {
    let functions = get_text(&get_small_abi(), "AbcApi");

    assert!(functions.contains("try (Memory.Uses uses = new Memory.Uses(drawing, other)) {"));
}

#[test]
fn several_results_are_returned_in_a_record() {
    let functions = get_text(&get_small_abi(), "AbcApi");

    assert!(
        functions.contains("public record DrawingGetSizeResult(double width, double height) {")
    );
    assert!(
        functions
            .contains("public static DrawingGetSizeResult drawingGetSize(AbcDrawing drawing) {")
    );
}

#[test]
fn a_failure_is_thrown_with_its_kind_line_and_column() {
    let functions = get_text(&get_small_abi(), "AbcApi");

    assert!(
        functions.contains("long line = Integer.toUnsignedLong(Native.abc_last_error_line());")
    );
    assert!(functions.contains("throw new AbcException(AbcStatus.of(status), "));
}

#[test]
fn a_struct_is_a_record_read_and_written_at_the_offsets_of_c() {
    let line = get_text(&get_small_abi(), "AbcLine");

    assert!(line.contains(
        "public record AbcLine(AbcPoint[] points, AbcColor color, int[] tags, boolean isClosed) {"
    ));
    assert!(line.contains("MemoryLayout.sequenceLayout(2, JAVA_BYTE)"));
    assert!(line.contains("MemoryLayout.paddingLayout(1));"));
    assert!(line.contains("memory.set(JAVA_INT, offset + 16, this.color.value);"));
    assert!(
        line.contains("memory.set(JAVA_BYTE, offset + 20 + i * 1L, Memory.toU8(this.tags[i]));")
    );
    assert!(line.contains("boolean isClosedNativeRead = memory.get(JAVA_BOOLEAN, offset + 22);"));
}

#[test]
fn an_enums_variants_lose_the_words_they_share() {
    let color = get_text(&get_small_abi(), "AbcColor");

    assert!(color.contains("public enum AbcColor {"));
    assert!(color.contains("RED(0),"));
    assert!(color.contains("BLUE(1);"));
}

#[test]
fn a_type_with_the_name_of_one_the_layer_adds_is_refused() {
    let mut abi = get_small_abi();
    abi.structs[0].name = "Memory".to_owned();

    let error = generate(&abi).err().unwrap();

    assert!(
        error.message.contains("`Memory` is a type of the ABI"),
        "{}",
        error.message
    );
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_function_name(&abi, "abc_new"), "new_");
    assert_eq!(get_function_name(&abi, "abc_check"), "check_");
    assert_eq!(get_function_name(&abi, "abc_wait"), "wait_");
    assert_eq!(get_constant_name(&abi, "ABC_VERSION"), "VERSION_");
    assert_eq!(get_local_name("error"), "error_");
    assert_eq!(get_local_name("hash_code"), "hashCode_");
}

#[test]
fn a_failure_is_thrown_as_the_class_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    abi.error_classes.java = Some("abc.AbcException".to_owned());

    let files = generate(&abi).unwrap();

    assert!(files.iter().all(|file| !file.path.contains("Exception")));
    assert!(get_text(&abi, "AbcApi").contains("throw new abc.AbcException(AbcStatus.of(status), "));
}

#[test]
fn an_internal_layer_is_one_class_in_the_package_of_the_wrapper() {
    let mut abi = get_small_abi();
    abi.internal = vec![InternalLayer::Java];
    abi.error_classes.java = Some("abc.AbcException".to_owned());

    let files = generate(&abi).unwrap();

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "abc/AbcLayer.java");
    let text = &files[0].text;
    assert!(text.starts_with("// Part of abc.\n//\n"));
    assert_eq!(text.matches("package abc;\n").count(), 1);
    assert_eq!(text.matches("import java.lang.foreign.Arena;").count(), 1);
    assert!(text.contains("\nfinal class AbcLayer {\n    private AbcLayer() {}\n"));
    assert!(text.contains("\n    public static final class AbcDrawing extends AbcHandle {\n"));
    assert!(
        text.contains("\n    public abstract static class AbcHandle implements AutoCloseable {")
    );
    assert!(text.contains("\n    static final class Memory {\n"));
    assert!(text.contains("\n    public enum AbcColor {\n"));
    assert!(text.contains("\n    public record AbcPoint("));
    assert!(!text.contains("\npublic "));
}

#[test]
fn an_internal_layer_is_refused_a_class_to_throw_that_is_in_no_package() {
    let mut abi = get_small_abi();
    abi.internal = vec![InternalLayer::Java];
    abi.error_classes.java = Some("AbcException".to_owned());

    let message = generate(&abi).err().unwrap().message;

    assert!(message.contains("`AbcException`, must be in a package"));
}

#[test]
fn a_type_named_as_the_class_of_an_internal_layer_is_refused() {
    let mut abi = get_small_abi();
    abi.internal = vec![InternalLayer::Java];
    abi.error_classes.java = Some("abc.AbcException".to_owned());
    abi.handles[0].name = "AbcLayer".to_owned();

    let message = generate(&abi).err().unwrap().message;

    assert!(message.contains("`AbcLayer` is a type of the ABI"));
}

#[test]
fn a_pointer_that_must_be_given_is_the_value_itself() {
    let abi = get_abi_with_required_scale();
    let api = get_text(&abi, "AbcApi");

    assert!(api.contains("drawingNew(String name, AbcLine[] lines, double scale)"));
    assert!(api.contains("scaleNative.set(JAVA_DOUBLE, 0, scale);"));
}
