# The language server

The language server helps an editor with OpenQASM 3 programs. It speaks the
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/), which most editors know.

| In the editor | |
|---|---|
| Diagnostics | The statements that do not parse, the names that are not declared or are declared twice, the gates with too few or too many angles or qubits, and what running the program would refuse, such as an index that is too large |
| Completion | The words of the language, the gates of `stdgates.inc`, the built-in functions, and the names of the program. With `defcalgrammar`, the functions of OpenPulse too |
| Hover | How a name is declared, and what a gate or a function does |
| Definition, references, rename | Of the names that the program declares |
| Outline | The registers, variables, gates and subroutines of the program |
| Formatting | As [`qrace fmt`](cli.md#qrace-fmt) does |
| Drawing | The circuit of the program, as [a request of its own](#the-drawing-of-a-circuit) |

What running would refuse is looked for [up to the first mistake that others may come from](evaluation.md), and up to the
first statement that does not parse. Of a program with inputs, and of what depends on a measurement, [`qrace draw` and
`qrace run`](cli.md) say it.

Names are not checked in a calibration, which may use the ports and frames that a device declares, nor in a program that
includes a file of its own. Of an OpenQASM 2 program only its syntax is checked, and formatting makes it OpenQASM 3.

## The drawing of a circuit

The request `qrace/draw` gives the circuit of an open program as SVG, for an editor that shows it beside the program:

```json
{"jsonrpc": "2.0", "id": 1, "method": "qrace/draw",
 "params": {"textDocument": {"uri": "file:///bell.qasm"}, "theme": "dark", "width": 600}}
```

| Parameter | |
|---|---|
| `theme` | `light`, unless given, or `dark` |
| `width` | The most that a row of the circuit is wide, in the units of the SVG: a longer circuit goes on in a row below. Without it there is one row |

The result has either the `svg`, one `<svg>` element, or the `reason` why there is none, for a person to read: `{"reason": "there
are no gates to draw"}`. That is the reason for a program of pulses alone, and the pulses of a program with gates are left out.
A program with a mistake in it has the mistake as its reason, with its line.

An editor waits for the answer, so a circuit of more than 1,000 gates or 100 qubits is not drawn. [`draw_svg`](drawing.md) draws
those.

## In an editor

An editor starts the command `qrace lsp`, which comes with the [Python wheel](python.md) and talks over its standard input
and output.

Neovim, from version 0.11, in `init.lua`:

```lua
vim.filetype.add({ extension = { qasm = "openqasm" } })
vim.lsp.config("qrace", { cmd = { "qrace", "lsp" }, filetypes = { "openqasm" } })
vim.lsp.enable("qrace")
```

Helix, in `languages.toml`:

```toml
[language-server.qrace]
command = "qrace"
args = ["lsp"]

[[language]]
name = "openqasm"
scope = "source.openqasm"
file-types = ["qasm"]
comment-token = "//"
language-servers = ["qrace"]
```

Another editor is told the same: the command, and the files it is for.

## In a page

The package `@qrace/language-server` is the same server in WebAssembly, for an editor in a page such as CodeMirror or Monaco.
Programs stay in the browser.

```js
import init, { LanguageServer } from "@qrace/language-server";

await init();
const server = new LanguageServer();
for (const answer of server.receive(message)) {
  show(JSON.parse(answer));
}
```

| | |
|---|---|
| `init()` | Fetches `server.wasm` from beside the module. `init({ module_or_path: url })` fetches it from another address, as a bundler may need |
| `new LanguageServer()` | A server for one editor |
| `receive(message)` | Takes a message of the protocol as JSON, and gives those to send back, in their order |

A page with a `Content-Security-Policy` allows WebAssembly with `script-src 'wasm-unsafe-eval'`.

It is a file of each [release](https://github.com/qrace-org/qrace/releases), `qrace-language-server-<version>.tgz`, which
`npm install` takes by its address.
