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

use crate::abi::{Abi, Parameter, Pass, ValueType};
use crate::classify::{Settings, classify};
use crate::source::{Manifest, Source, add_source_text};

/// An ABI with one of each thing a language writes differently: a handle, a struct that
/// crosses both ways with arrays in it, a text given away, several results, a long call,
/// two handles in one call.
const SMALL_SOURCE: &str = r#"
    pub const ABC_MAX_TAGS: usize = 2;

    /// What a call came to.
    #[repr(i32)]
    pub enum AbcStatus {
        ABC_OK = 0,
        /// The caller passed a value that cannot be used.
        ABC_INVALID_INPUT = 1,
    }

    #[repr(C)]
    pub enum AbcColor { ABC_COLOR_RED = 0, ABC_COLOR_BLUE = 1 }

    /// A point of a line.
    #[repr(C)]
    pub struct AbcPoint {
        pub x: f64,
        pub label: *const c_char,
        pub weight: *const f64,
    }

    #[repr(C)]
    pub struct AbcLine {
        pub points: *const AbcPoint,
        pub point_count: usize,
        pub color: AbcColor,
        pub tags: [u8; ABC_MAX_TAGS],
        pub is_closed: bool,
    }

    /// A drawing.
    pub struct AbcDrawing(Vec<u8>);

    #[unsafe(no_mangle)]
    pub extern "C" fn abc_last_error_message() -> *const c_char { todo!() }
    #[unsafe(no_mangle)]
    pub extern "C" fn abc_last_error_line() -> u32 { 0 }
    #[unsafe(no_mangle)]
    pub extern "C" fn abc_last_error_column() -> u32 { 0 }
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_free_string(text: *mut c_char) {}

    /// Makes a drawing of lines.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_new(
        name: *const c_char,
        lines: *const AbcLine,
        line_count: usize,
        scale: *const f64,
        drawing: *mut *mut AbcDrawing,
    ) -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_get_line(
        drawing: *const AbcDrawing,
        index: usize,
        line: *mut AbcLine,
    ) -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_get_size(
        drawing: *const AbcDrawing,
        width: *mut f64,
        height: *mut f64,
    ) -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_get_weights(
        drawing: *const AbcDrawing,
        weights: *mut *const f64,
        weight_count: *mut usize,
    ) -> AbcStatus { todo!() }

    /// Renders a drawing, which may take long.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_render(
        drawing: *mut AbcDrawing,
        is_dark: bool,
        svg: *mut *mut c_char,
    ) -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_merge(
        drawing: *mut AbcDrawing,
        other: *const AbcDrawing,
    ) -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_free(drawing: *mut AbcDrawing) {}
"#;

/// Two functions for `SMALL_SOURCE`: one takes an array of an enum's values, and one gives one.
const COLORS_SOURCE: &str = r#"
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_set_colors(
        drawing: *mut AbcDrawing,
        colors: *const AbcColor,
        color_count: usize,
    ) -> AbcStatus { todo!() }

    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_get_colors(
        drawing: *const AbcDrawing,
        colors: *mut *const AbcColor,
        color_count: *mut usize,
    ) -> AbcStatus { todo!() }
"#;

/// A function for `SMALL_SOURCE` that says how many bytes a drawing holds.
const MEMORY_SOURCE: &str = r#"
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn abc_drawing_get_memory_size(drawing: *const AbcDrawing) -> usize { 0 }
"#;

/// The small ABI with the scale of a drawing a pointer that must be given.
pub fn get_abi_with_required_scale() -> Abi {
    let mut abi = get_small_abi();
    for function in &mut abi.functions {
        for parameter in &mut function.parameters {
            if parameter.name == "scale" {
                parameter.pass = Pass::Required;
            }
        }
    }
    abi
}

/// The small ABI with the colors of a drawing, an array of an enum's values, set and read.
pub fn get_abi_with_colors() -> Abi {
    get_abi(&[SMALL_SOURCE, COLORS_SOURCE])
}

/// The small ABI with a function that says how many bytes a drawing holds, stated as that.
pub fn get_abi_with_memory() -> Abi {
    let mut abi = get_abi(&[SMALL_SOURCE, MEMORY_SOURCE]);
    abi.handles[0].memory = Some("abc_drawing_get_memory_size".to_owned());
    abi
}

/// The small ABI with a copy of the drawing, a handle, among the results of
/// `abc_drawing_get_size`.
pub fn get_abi_with_copy_among_results() -> Abi {
    let mut abi = get_small_abi();
    let function = (abi.functions.iter_mut()).find(|item| item.name == "abc_drawing_get_size");
    function.unwrap().parameters.push(Parameter {
        name: "copy".to_owned(),
        value: ValueType::Handle("AbcDrawing".to_owned()),
        pass: Pass::Out,
    });
    abi
}

/// The ABI of `SMALL_SOURCE`, with a header on its files.
pub fn get_small_abi() -> Abi {
    get_abi(&[SMALL_SOURCE])
}

/// The ABI of the texts of a crate's source files, with a header on its files.
fn get_abi(texts: &[&str]) -> Abi {
    let mut source = Source::default();
    for (index, text) in texts.iter().enumerate() {
        add_source_text(&mut source, &format!("src/file{index}.rs"), text).unwrap();
    }
    let manifest = Manifest {
        package: "abc-ffi".to_owned(),
        library: "abc_ffi".to_owned(),
        version: "1.2.3".to_owned(),
    };
    let settings: Settings =
        toml::from_str("header = \"Part of abc.\"\nlong = [\"abc_drawing_render\"]").unwrap();
    classify(&source, &manifest, "abc_", &settings).unwrap()
}
