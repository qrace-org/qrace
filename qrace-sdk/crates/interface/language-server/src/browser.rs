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

//! The server as JavaScript calls it in WebAssembly.

use wasm_bindgen::prelude::wasm_bindgen;

use crate::Server;

/// A language server for OpenQASM 3.
#[wasm_bindgen]
#[derive(Default)]
pub struct LanguageServer(Server);

#[wasm_bindgen]
impl LanguageServer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes a message of the Language Server Protocol, and gives those to send back, in their
    /// order.
    pub fn receive(&mut self, message: &str) -> Vec<String> {
        self.0.receive(message)
    }
}
