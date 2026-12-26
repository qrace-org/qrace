# Java

The low layer of rfqontrol and of its twin for Java 22 or later.

- `generated/` is written by the [wrapper generator](../../docs/src/reference/bindgen.md) from the `abi.json`
  of each C ABI, one source folder for each. Do not edit it: change the generator, then run
  `RFQONTROL_UPDATE_BINDINGS=1 cargo test -p rfqontrol-bindgen --test generated`.
- `tests/` is a program that loads the built libraries and checks the layer end to end, and the script that
  compiles and runs it.

The wrapper a Java user is meant to call, written by hand over this layer, is still to come.

Run the test in the toolchain image, at the root of the repository:

```sh
tools/toolchains/image.sh run cargo build --release -p rfqontrol-ffi -p rfqontrol-twin-ffi
tools/toolchains/image.sh run bindings/java/tests/run.sh
```
