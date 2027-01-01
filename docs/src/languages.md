# What each language can do

The libraries are written in Rust and offer a C interface. Each language has a package on top of it that reads as
that language does: exceptions in Java, promises in JavaScript, errors as values in Go.

| Language | From version | qrace-sdk | qrace-control and the twin | qrace-tuner |
| --- | --- | --- | --- | --- |
| Python | 3.10 | [Reference](sdk/reference/python.md) | [Reference](control/reference/python.md) | [Reference](tuner/reference/python.md) |
| JavaScript, TypeScript | Node 22 | [Reference](sdk/reference/javascript.md) | [Reference](control/reference/javascript.md) | [Reference](tuner/reference/javascript.md) |
| Java | 22 | [Reference](sdk/reference/java.md) | [Reference](control/reference/java.md) | [Reference](tuner/reference/java.md) |
| C# | .NET 8 | [Reference](sdk/reference/csharp.md) | [Reference](control/reference/csharp.md) | [Reference](tuner/reference/csharp.md) |
| C++ | C++17 | [Reference](sdk/reference/cpp.md) | [Reference](control/reference/cpp.md) | [Reference](tuner/reference/cpp.md) |
| Go | 1.24 | [Reference](sdk/reference/go.md) | [Reference](control/reference/go.md) | [Reference](tuner/reference/go.md) |
| R | 4.3 | [Reference](sdk/reference/r.md) | [Reference](control/reference/r.md) | [Reference](tuner/reference/r.md) |
| Swift | 6.2 | [Reference](sdk/reference/swift.md) | [Reference](control/reference/swift.md) | [Reference](tuner/reference/swift.md) |
| Dart | 3.10 | [Reference](sdk/reference/dart.md) | [Reference](control/reference/dart.md) | [Reference](tuner/reference/dart.md) |
| Ruby | 3.2 | [Reference](sdk/reference/ruby.md) | [Reference](control/reference/ruby.md) | [Reference](tuner/reference/ruby.md) |
| C | C99 | [Reference](sdk/reference/c.md) | [Reference](control/reference/c-abi.md) | [Reference](tuner/reference/c-abi.md) |

Rust itself has the crate `qrace`, whose features `control`, `twin` and `tuner` bring in the other libraries.

Go and Swift fetch their packages from [qrace-go](https://github.com/qrace-org/qrace-go) and
[qrace-swift](https://github.com/qrace-org/qrace-swift), which have the documentation and the examples of the language too.

{{#include capabilities.md}}
