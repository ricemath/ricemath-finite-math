# @ricemath/finite-math

Time value of money and finite mathematics for JavaScript: a thin wrapper over the
ricemath-finite-math WebAssembly module. The package holds the module (`finite-math.wasm`); the
wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/finite-math
```

## Example (Node 22 or later)

```js
import { load, FiniteMathError } from "@ricemath/finite-math";

const m = await load(); // loads finite-math.wasm from the package
console.log(m.f64.pmt(0.05 / 12, 360, 200000, 0)); // monthly payment
try {
  m.f64.fv(-1, 12, -100, -100);
} catch (error) {
  if (error instanceof FiniteMathError) console.log(error.code, error.input);
}
```

`load(bytes)` also accepts module bytes or a compiled `WebAssembly.Module` that you supply. In a
browser, `load()` fetches `finite-math.wasm` next to `finite-math.js`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-finite-math-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
