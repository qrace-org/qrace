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

//! Lines of code being written, each indented as deep as the block it is in.

use crate::files::GENERATED_MARK;

pub struct Code {
    text: String,
    indent: &'static str,
    depth: usize,
}

impl Code {
    /// `indent` is what one level of a block is indented by.
    pub fn new(indent: &'static str) -> Self {
        Self {
            text: String::new(),
            indent,
            depth: 0,
        }
    }

    /// Adds a line at the depth of the block being written. An empty one stays empty.
    pub fn line(&mut self, line: &str) {
        if !line.is_empty() {
            for _ in 0..self.depth {
                self.text.push_str(self.indent);
            }
            self.text.push_str(line);
        }
        self.text.push('\n');
    }

    /// Adds a line that opens a block: what follows is one level deeper.
    pub fn open(&mut self, line: &str) {
        self.line(line);
        self.open_block();
    }

    /// Opens a block whose first line is written: what follows is one level deeper.
    pub fn open_block(&mut self) {
        self.depth += 1;
    }

    /// Adds a line that closes a block, at the depth of the line that opened it.
    pub fn close(&mut self, line: &str) {
        self.close_block();
        self.line(line);
    }

    /// Closes a block that no line closes, as one of Python.
    pub fn close_block(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// The text of every line added.
    pub fn finish(self) -> String {
        self.text
    }
}

/// A template without the notice its own file starts with: the comment at its top, and the
/// empty line after it. What is written from it starts with the notice of the ABI.
pub fn get_template_body(template: &str) -> &str {
    let mut body = template;
    while let Some((line, rest)) = body.split_once('\n') {
        if !line.starts_with("//") && !line.starts_with('#') {
            break;
        }
        body = rest;
    }
    body.strip_prefix('\n').unwrap_or(body)
}

/// Every generated file's first lines: the ABI's header and a note that the file is
/// generated, each line after `mark`, the language's mark for a comment.
pub fn get_file_header(header: &str, abi_name: &str, mark: &str) -> String {
    let mut code = Code::new("");
    for line in header.lines() {
        code.line(format!("{mark} {line}").trim_end());
    }
    if !header.is_empty() {
        code.line(mark);
    }
    code.line(&format!(
        "{mark} Generated from the abi.json of {abi_name} {GENERATED_MARK}"
    ));
    code.finish()
}

#[cfg(test)]
mod tests {
    use super::get_template_body;

    #[test]
    fn a_template_is_written_without_its_own_notice() {
        let template = "// A notice.\n//\n// Its end.\n\n// What it is.\nclass Thing {}\n";
        assert_eq!(
            get_template_body(template),
            "// What it is.\nclass Thing {}\n"
        );
        assert_eq!(get_template_body("# A notice.\n\nx = 1\n"), "x = 1\n");
        assert_eq!(get_template_body("'use strict';\n"), "'use strict';\n");
    }
}
