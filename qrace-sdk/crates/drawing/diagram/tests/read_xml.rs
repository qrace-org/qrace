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

//! The reader of XML that the tests of the drawings check them with.

mod utils;

use crate::utils::xml::read_elements;

#[test]
fn a_document_that_is_well_formed_is_read() {
    let elements = read_elements("<a x=\"1 > 0\">\n<b y-z=\"&lt;\"/>\n<c>d &amp; e</c>\n</a>\n")
        .expect("a document that is read");

    let names: Vec<&str> = elements
        .iter()
        .map(|element| element.name.as_str())
        .collect();
    assert_eq!(names, ["a", "b", "c"]);
    assert_eq!(elements[0].get("x"), "1 > 0");
    assert_eq!(elements[1].get("y-z"), "&lt;");
    assert_eq!(elements[2].text, "d &amp; e");
}

#[test]
fn a_document_that_is_not_well_formed_is_refused() {
    let cases = [
        ("<a><b></a>", "</a> closes <b>"),
        ("<a>", "<a> is not closed"),
        ("<a/><b/>", "2 elements at the top"),
        ("<a x=1/>", "no attribute with a quoted value"),
        ("<a x=\"1/>", "has no >"),
        ("<a>b & c</a>", "a bare &"),
        ("<a x=\"b<c\"/>", "a bare <"),
        ("<a>b < c</a>", "no name of an element"),
        ("<a>b > c</a>", "a bare >"),
        ("</a>", "closes nothing"),
        ("a<b/>", "outside every element"),
    ];

    for (document, expected) in cases {
        let refusal = read_elements(document).expect_err(document);
        assert!(refusal.contains(expected), "{document}: {refusal}");
    }
}
