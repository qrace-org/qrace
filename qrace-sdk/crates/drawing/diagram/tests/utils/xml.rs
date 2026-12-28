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

//! A reader of the XML an SVG drawing is, strict enough to tell that it is well formed: every
//! tag closed, every attribute quoted, and no `<` or `&` left bare in what is written.

/// The entities a drawing writes the characters of XML as.
const ENTITIES: [&str; 4] = ["&amp;", "&lt;", "&gt;", "&quot;"];

/// One element of a document, without the elements inside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    /// What is written between its tags, as the file has it.
    pub text: String,
}

impl Element {
    /// The value of an attribute, or nothing if the element has none of the name.
    pub fn get(&self, attribute: &str) -> &str {
        for (name, value) in &self.attributes {
            if name == attribute {
                return value;
            }
        }
        ""
    }
}

/// The elements of a document in the order they start, or what is wrong with the document.
pub fn read_elements(xml: &str) -> Result<Vec<Element>, String> {
    let mut elements: Vec<Element> = Vec::new();
    // The places in `elements` of those that are open, the innermost last.
    let mut open: Vec<usize> = Vec::new();
    let mut root_count = 0;
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        add_text(&rest[..start], &open, &mut elements)?;
        let end = find_tag_end(&rest[start..])? + start;
        let tag = &rest[start + 1..end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            close(name, &mut open, &elements)?;
            continue;
        }
        if open.is_empty() {
            root_count += 1;
        }
        let is_closed = tag.ends_with('/');
        elements.push(read_tag(tag.trim_end_matches('/'))?);
        if !is_closed {
            open.push(elements.len() - 1);
        }
    }
    add_text(rest, &open, &mut elements)?;
    if let Some(index) = open.last() {
        return Err(format!("<{}> is not closed", elements[*index].name));
    }
    if root_count != 1 {
        return Err(format!(
            "{root_count} elements at the top, where there is to be 1"
        ));
    }
    Ok(elements)
}

/// Gives the text between two tags to the innermost open element.
fn add_text(text: &str, open: &[usize], elements: &mut [Element]) -> Result<(), String> {
    check_is_escaped(text)?;
    if text.contains('>') {
        return Err(format!("a bare > in {text:?}"));
    }
    match open.last() {
        Some(index) => elements[*index].text.push_str(text),
        None if text.trim().is_empty() => {}
        None => return Err(format!("{text:?} is outside every element")),
    }
    Ok(())
}

/// Where the `>` that ends a tag is. A `>` inside a quoted value does not end it.
fn find_tag_end(tag: &str) -> Result<usize, String> {
    let mut is_quoted = false;
    for (index, character) in tag.char_indices() {
        match character {
            '"' => is_quoted = !is_quoted,
            '>' if !is_quoted => return Ok(index),
            _ => {}
        }
    }
    Err(format!("{tag:?} has no >"))
}

fn close(name: &str, open: &mut Vec<usize>, elements: &[Element]) -> Result<(), String> {
    match open.pop() {
        Some(index) if elements[index].name == name => Ok(()),
        Some(index) => Err(format!("</{name}> closes <{}>", elements[index].name)),
        None => Err(format!("</{name}> closes nothing")),
    }
}

/// An element from what is between `<` and `>`: a name, then `name="value"` attributes.
fn read_tag(tag: &str) -> Result<Element, String> {
    let (name, mut rest) = match tag.split_once(char::is_whitespace) {
        Some((name, rest)) => (name, rest.trim_start()),
        None => (tag, ""),
    };
    if name.is_empty() || !name.chars().all(char::is_alphanumeric) {
        return Err(format!("{name:?} is no name of an element"));
    }
    let mut attributes = Vec::new();
    while !rest.is_empty() {
        let Some((attribute, after)) = rest.split_once("=\"") else {
            return Err(format!("{rest:?} is no attribute with a quoted value"));
        };
        let Some((value, after)) = after.split_once('"') else {
            return Err(format!("the value of {attribute} is not closed"));
        };
        check_is_name(attribute)?;
        check_is_escaped(value)?;
        attributes.push((attribute.to_owned(), value.to_owned()));
        rest = after.trim_start();
    }
    Ok(Element {
        name: name.to_owned(),
        attributes,
        text: String::new(),
    })
}

fn check_is_name(attribute: &str) -> Result<(), String> {
    let is_name = !attribute.is_empty()
        && attribute
            .chars()
            .all(|character| character.is_alphanumeric() || character == '-');
    if is_name {
        Ok(())
    } else {
        Err(format!("{attribute:?} is no name of an attribute"))
    }
}

/// The elements of a drawing. Panics, with the drawing, if it is not well formed.
pub fn read_drawing(svg: &str) -> Vec<Element> {
    read_elements(svg).unwrap_or_else(|refusal| panic!("{refusal} in\n{svg}"))
}

/// What is written in each element of a name, in the order of the document.
pub fn get_texts<'a>(elements: &'a [Element], name: &str) -> Vec<&'a str> {
    let mut texts = Vec::new();
    for element in elements {
        if element.name == name {
            texts.push(element.text.as_str());
        }
    }
    texts
}

/// Fails if a text has a `<`, or an `&` that does not start an entity.
fn check_is_escaped(text: &str) -> Result<(), String> {
    if text.contains('<') {
        return Err(format!("a bare < in {text:?}"));
    }
    for (index, _) in text.match_indices('&') {
        let from_ampersand = &text[index..];
        let is_entity = ENTITIES
            .iter()
            .any(|entity| from_ampersand.starts_with(entity));
        if !is_entity {
            return Err(format!("a bare & in {text:?}"));
        }
    }
    Ok(())
}
