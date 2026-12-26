# Rust for Python readers

This page explains the Rust this code uses, for a reader who knows Python. It covers only what you meet here,
and links to [the Rust book](https://doc.rust-lang.org/book/) for the rest. The code itself comments each place
where one of these concepts does the work, and points here.

## Errors: `Result` and `?`

Python raises an exception, and any caller up the stack may catch it. Rust returns the error as a value: a
function that can fail returns `Result<T, Error>`, which is either `Ok(value)` or `Err(error)`.

```rust
fn read_circuit(path: &Path) -> Result<QuantumCircuit> {
    let text = std::fs::read_to_string(path)?; // on an error, return it to our caller
    let circuit = QuantumCircuit::from_qasm(&text)?;
    Ok(circuit)
}
```

`?` is the part that feels like an exception: on `Err` it returns the error at once, and on `Ok` it gives the
value. So a function reads as the happy path, and its signature tells you it can fail.

## Missing values: `Option`

`Option<T>` is either `Some(value)` or `None`: Python's `None`, except that the type says it may be missing,
and the compiler makes you deal with it before you use the value.

```rust
match registers.get("q") {
    Some(register) => measure(register),
    None => return Err(Error::new("no register q")),
}
```

`if let Some(register) = ...` is the short form when only one case matters.

## Ownership and borrowing: `&` and `&mut`

In Python every name is a reference to a shared object, and the garbage collector frees it. In Rust each value
has one owner, which frees it when it goes out of scope. Other code can *borrow* it:

- `&value` lets a function look at it: any number of these at once.
- `&mut value` lets a function change it: only one at a time, and no `&` while it lasts.

```rust
fn get_depth(circuit: &QuantumCircuit) -> usize { ... }  // reads the circuit
fn add_gate(circuit: &mut QuantumCircuit, gate: Gate) { ... }  // changes it; takes the gate over
```

Passing `gate` without `&` *moves* it: the caller can no longer use it. `.clone()` makes a copy when both
need it. These rules are what *the borrow checker* checks; they are why Rust needs no garbage collector, and
why two threads cannot change the same value at once by mistake.

## Lifetimes: `'a`

A borrow must not outlive the value it borrows. Usually the compiler works this out alone. When a struct
holds a borrow, it has to be told, with a lifetime parameter:

```rust
// A run looks at the circuit instead of copying it, so the run cannot outlive the circuit.
struct Run<'a> {
    circuit: &'a QuantumCircuit,
}
```

Read `'a` as "as long as the thing it was borrowed from". Where a copy costs little, this code owns the value
instead (`String` rather than `&'a str`), and there is no lifetime to follow.

## Sharing between threads: `Arc` and `Mutex`

`Arc<T>` (atomically reference-counted) is a value with several owners, freed when the last goes: the closest
thing to a Python object that several threads hold. `Mutex<T>` lets one thread at a time change what it holds,
as a `threading.Lock` around it would; `.lock()` takes the lock, and leaving the scope releases it.
`Arc<Mutex<T>>` together is a shared, lockable value. `Rc` and `RefCell` are the same for one thread only.

## Data and choices: `struct`, `enum` and `match`

A `struct` is a dataclass. An `enum` is a value that is one of several kinds, each with its own fields, like a
`Union` of dataclasses that the compiler checks:

```rust
enum Instruction {
    Gate { name: String, qubits: Vec<usize> },
    Measure { qubit: usize, bit: usize },
    Reset { qubit: usize },
}

match instruction {
    Instruction::Gate { qubits, .. } => qubits.len(),
    Instruction::Measure { .. } => 1,
    Instruction::Reset { .. } => 1,
}
```

A `match` must cover every kind, so adding one makes the compiler point at each place that needs to handle it.

## Behaviour: `impl` and traits

`impl QuantumCircuit { fn h(&mut self, ...) }` gives a struct methods, as a class does; `self` is Python's `self`.
A trait is a set of methods that several types provide, like a Python protocol or abstract base class:
`impl Display for Counts` lets counts be printed. This code writes traits rarely; it mostly implements Rust's
own, such as `Display`, `Debug` or `Serialize`.

## Loops and iterators

`for item in &items` loops over a collection without taking it over. Iterator methods are Python's
comprehensions and `map`/`filter`:

```rust
let names: Vec<String> = registers.iter().map(|register| register.name.clone()).collect();
// [register.name for register in registers]
```

`|register| ...` is a closure, Python's `lambda`. This code keeps such chains to one obvious step, and writes a
`for` loop for anything longer.

## `unsafe`

`unsafe` marks code the compiler cannot check, such as a pointer that C code passed in. It is for the C ABI
alone, where each block has a `// SAFETY:` comment saying why it is sound.
