# @qrace/language-server

A language server for OpenQASM 3 that runs in a page, as WebAssembly. It finds mistakes in a program, finishes words, shows
how a name is declared, goes to it, renames it, and formats the program. Nothing leaves the browser.

```js
import init, { LanguageServer } from "@qrace/language-server";

await init();
const server = new LanguageServer();
for (const answer of server.receive(message)) {
  show(JSON.parse(answer));
}
```

`receive` takes a message of the [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) as JSON, and
gives those to send back. An editor with a client of the protocol, as CodeMirror and Monaco have, needs no more than
these two calls.

`init` fetches `server.wasm` from beside the module. A bundler that puts it elsewhere gives its address:
`init({ module_or_path: url })`. A page with a Content-Security-Policy allows it with `script-src 'wasm-unsafe-eval'`.

Editors on a computer start [`qrace lsp`](https://qrace-org.github.io/qrace/sdk/reference/cli.html#qrace-lsp) instead.
