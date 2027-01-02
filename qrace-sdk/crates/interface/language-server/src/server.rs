// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The messages of the Language Server Protocol, and what is done with each.

use std::collections::HashMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::completion::get_completions;
use crate::document::Document;
use crate::drawing::Page;
use crate::text::Place;

// What the protocol numbers.
const PARSE_ERROR: i32 = -32700;
const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const REQUEST_FAILED: i32 = -32803;
/// The editor sends the whole text with every change, and not the change alone.
const WHOLE_TEXT: u8 = 1;

/// A server for one editor. It keeps the programs that are open in it.
#[derive(Default)]
pub struct Server {
    /// By the addresses that the editor gives them.
    documents: HashMap<String, Document>,
    is_shut_down: bool,
    has_ended: bool,
}

impl Server {
    /// Takes a message of the editor, and gives those to send back to it, in their order: an
    /// answer if it asks, and what is wrong with a program if it changes one.
    pub fn receive(&mut self, message: &str) -> Vec<String> {
        let answers = match serde_json::from_str::<Message>(message) {
            Ok(message) => self.handle(message),
            Err(error) => vec![get_error(&Value::Null, PARSE_ERROR, &error.to_string())],
        };
        answers.iter().map(Value::to_string).collect()
    }

    /// Whether the editor has asked the server to shut down, as it does before it tells it to end.
    pub fn is_shut_down(&self) -> bool {
        self.is_shut_down
    }

    /// Whether the editor has told the server to end.
    pub fn has_ended(&self) -> bool {
        self.has_ended
    }

    fn handle(&mut self, message: Message) -> Vec<Value> {
        let Message { id, method, params } = message;
        // The editor answers, and the server has asked nothing.
        let Some(method) = method else {
            return Vec::new();
        };
        let Some(id) = id else {
            return self.notify(&method, params).into_iter().collect();
        };
        let answer = match self.answer(&method, params) {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(Refusal { code, message }) => get_error(&id, code, &message),
        };
        vec![answer]
    }

    /// Takes what the editor tells. A notification that is not known, or not understood, has no
    /// answer to say so in.
    fn notify(&mut self, method: &str, params: Value) -> Option<Value> {
        match method {
            "exit" => self.has_ended = true,
            "textDocument/didOpen" => {
                let DidOpen { text_document } = read(params).ok()?;
                return Some(self.set_text(text_document.uri, text_document.text));
            }
            "textDocument/didChange" => {
                let change: DidChange = read(params).ok()?;
                let text = change.content_changes.into_iter().next_back()?.text;
                return Some(self.set_text(change.text_document.uri, text));
            }
            "textDocument/didClose" => {
                let Of { text_document } = read(params).ok()?;
                self.documents.remove(&text_document.uri);
                return Some(get_diagnostics_message(&text_document.uri, Vec::new()));
            }
            _ => {}
        }
        None
    }

    /// Keeps the text of a program, and gives the message of what is wrong with it.
    fn set_text(&mut self, uri: String, text: String) -> Value {
        let document = self.documents.entry(uri.clone()).or_default();
        document.set_text(text);
        get_diagnostics_message(&uri, document.get_diagnostics())
    }

    fn answer(&mut self, method: &str, params: Value) -> Result<Value, Refusal> {
        if self.is_shut_down {
            let message = "the server is shut down";
            return Err(Refusal::new(INVALID_REQUEST, message));
        }
        match method {
            "initialize" => Ok(get_capabilities()),
            "shutdown" => {
                self.is_shut_down = true;
                Ok(Value::Null)
            }
            "textDocument/completion" => {
                let At {
                    text_document,
                    position,
                } = read(params)?;
                Ok(get_completions(self.find(&text_document)?, position))
            }
            "textDocument/hover" => {
                let At {
                    text_document,
                    position,
                } = read(params)?;
                Ok(self.find(&text_document)?.get_hover(position))
            }
            "textDocument/definition" => {
                let At {
                    text_document,
                    position,
                } = read(params)?;
                let document = self.find(&text_document)?;
                Ok(document.get_definition(&text_document.uri, position))
            }
            "textDocument/references" => {
                let References {
                    text_document,
                    position,
                    context,
                } = read(params)?;
                let document = self.find(&text_document)?;
                let with_declaration = context.include_declaration;
                Ok(document.get_references(&text_document.uri, position, with_declaration))
            }
            "textDocument/rename" => {
                let Rename {
                    text_document,
                    position,
                    new_name,
                } = read(params)?;
                let document = self.find(&text_document)?;
                document
                    .rename(&text_document.uri, position, &new_name)
                    .map_err(|message| Refusal::new(REQUEST_FAILED, message))
            }
            "textDocument/documentSymbol" => {
                let Of { text_document } = read(params)?;
                Ok(self.find(&text_document)?.get_symbols())
            }
            "textDocument/formatting" => {
                let Of { text_document } = read(params)?;
                Ok(self.find(&text_document)?.format().into())
            }
            // Not of the protocol, so its name starts with the server's.
            "qrace/draw" => {
                let Draw {
                    text_document,
                    theme,
                    width,
                } = read(params)?;
                Ok(self.find(&text_document)?.draw(theme, width))
            }
            _ => Err(Refusal::new(
                METHOD_NOT_FOUND,
                format!("there is no method '{method}'"),
            )),
        }
    }

    fn find(&self, document: &DocumentId) -> Result<&Document, Refusal> {
        self.documents.get(&document.uri).ok_or_else(|| {
            let message = format!("'{}' is not open", document.uri);
            Refusal::new(INVALID_PARAMS, message)
        })
    }
}

/// A message of the editor. One with an `id` and a method is a request, which is answered.
#[derive(Deserialize)]
struct Message {
    id: Option<Value>,
    method: Option<String>,
    #[serde(default)]
    params: Value,
}

/// Why a request is not done.
struct Refusal {
    code: i32,
    message: String,
}

impl Refusal {
    fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

// The parameters of the messages, each with what is used of it.

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidOpen {
    text_document: OpenedDocument,
}

#[derive(Deserialize)]
struct OpenedDocument {
    uri: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidChange {
    text_document: DocumentId,
    content_changes: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    text: String,
}

#[derive(Deserialize)]
struct DocumentId {
    uri: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Of {
    text_document: DocumentId,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct At {
    text_document: DocumentId,
    position: Place,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct References {
    text_document: DocumentId,
    position: Place,
    context: ReferenceContext,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReferenceContext {
    include_declaration: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rename {
    text_document: DocumentId,
    position: Place,
    new_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Draw {
    text_document: DocumentId,
    #[serde(default)]
    theme: Page,
    width: Option<f64>,
}

fn read<T: DeserializeOwned>(params: Value) -> Result<T, Refusal> {
    serde_json::from_value(params).map_err(|error| Refusal::new(INVALID_PARAMS, error.to_string()))
}

fn get_capabilities() -> Value {
    json!({
        "capabilities": {
            "textDocumentSync": WHOLE_TEXT,
            "completionProvider": {},
            "hoverProvider": true,
            "definitionProvider": true,
            "referencesProvider": true,
            "renameProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
        },
        "serverInfo": {"name": "qrace", "version": env!("CARGO_PKG_VERSION")},
    })
}

fn get_diagnostics_message(uri: &str, diagnostics: Vec<Value>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {"uri": uri, "diagnostics": diagnostics},
    })
}

fn get_error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}
