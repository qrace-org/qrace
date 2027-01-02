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

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";
import init, { LanguageServer } from "@qrace/language-server";

const URI = "file:///bell.qasm";

before(async () => {
  const file = new URL(import.meta.resolve("@qrace/language-server/server.wasm"));
  await init({ module_or_path: await readFile(file) });
});

test("a mistake in a program is reported where it is", () => {
  const [answer] = open(new LanguageServer(), "qubit q;\nhadamard q;\n");

  const { diagnostics } = JSON.parse(answer).params;
  assert.equal(diagnostics.length, 1);
  assert.equal(diagnostics[0].message, "there is no gate named 'hadamard'");
  assert.deepEqual(diagnostics[0].range.start, { line: 1, character: 0 });
});

test("a program is formatted", () => {
  const server = new LanguageServer();
  open(server, "qubit   q;h q;");

  const [answer] = send(server, { id: 1, method: "textDocument/formatting", params: { textDocument: { uri: URI } } });

  assert.equal(JSON.parse(answer).result[0].newText, "qubit q;\nh q;\n");
});

test("a circuit is drawn, or the reason is given why it is not", () => {
  const server = new LanguageServer();
  const draw = (text) => {
    open(server, text);
    const params = { textDocument: { uri: URI }, theme: "dark", width: 400 };
    const [answer] = send(server, { id: 1, method: "qrace/draw", params });
    return JSON.parse(answer).result;
  };

  assert.match(draw("qubit q; reset q;").svg, /^<svg /);
  assert.deepEqual(draw("qubit q;"), { reason: "there are no gates to draw" });
});

test("two servers know nothing of each other", () => {
  const server = new LanguageServer();
  open(new LanguageServer(), "qubit q;");

  const [answer] = send(server, { id: 1, method: "textDocument/formatting", params: { textDocument: { uri: URI } } });

  assert.match(JSON.parse(answer).error.message, /is not open/);
});

function open(server, text) {
  const textDocument = { uri: URI, languageId: "openqasm", version: 1, text };
  return send(server, { method: "textDocument/didOpen", params: { textDocument } });
}

function send(server, message) {
  return server.receive(JSON.stringify({ jsonrpc: "2.0", ...message }));
}
