# JavaScript and TypeScript

The low layer of rfqontrol and of its twin for Node, and whatever else loads a Node-API addon.

- `generated/` is written by the [wrapper generator](../../docs/src/reference/bindgen.md) from the `abi.json`
  of each C ABI: an addon in Rust, `index.js` and `index.d.ts`. Do not edit it: change the generator, then
  run `RFQONTROL_UPDATE_BINDINGS=1 cargo test -p rfqontrol-bindgen --test generated`.
- `tests/` is a test in TypeScript that loads the built addons and checks the layer end to end, and the
  script that builds, type-checks and runs it.

The wrapper a JavaScript user is meant to call, written by hand over this layer, and the package that holds a
built addon for each system, are still to come.

Run the test in the toolchain image, at the root of the repository:

```sh
tools/toolchains/image.sh run bindings/javascript/tests/run.sh
```
