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

//! A language server for OpenQASM 3: an editor tells it what is typed, and asks it about that.
//!
//! The two speak the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
//! in messages of JSON. A [`Server`] takes one and gives its answers, and leaves it to others how
//! they come and go: the command `qrace lsp` reads and writes them, and a page in a browser calls
//! the server in WebAssembly.
//!
//! ```
//! use qrace_language_server::Server;
//!
//! let mut server = Server::default();
//! let answers = server.receive(r#"{"jsonrpc": "2.0", "id": 1, "method": "shutdown"}"#);
//!
//! assert_eq!(answers, [r#"{"id":1,"jsonrpc":"2.0","result":null}"#]);
//! ```

#[cfg(target_family = "wasm")]
mod browser;
mod completion;
mod document;
mod drawing;
mod names;
mod server;
mod text;
mod words;

pub use server::Server;
