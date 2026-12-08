# @ricemath/fluid-fittings

Pipe fitting pressure loss coefficients, valve Cv and Kv conversions, and ISO 5167 orifice and nozzle
flow meters in JavaScript, over a WebAssembly module of the Rust crate `ricemath-fluid-fittings`.
The wrapper computes nothing: every number comes from the module.

## Install

```sh
npm install @ricemath/fluid-fittings
```

## Example (Node 22 or later)

```js
import { load, FluidFittingsError } from '@ricemath/fluid-fittings';

const m = await load(); // loads the packaged fluid-fittings.wasm
console.log(m.version);
console.log(m.f64.cvToKv(10));
try {
  m.f64.kToKv(-1, 0.1);
} catch (e) {
  if (e instanceof FluidFittingsError) console.log(e.code, e.input);
}
```

`load(bytes)` with the bytes or a compiled `WebAssembly.Module` of the module also works. In a browser,
`load()` fetches `fluid-fittings.wasm` next to `fluid-fittings.js`.

The full description of the functions, the statuses and the errors is in
[docs/wasm.md](https://github.com/ricemath/ricemath-fluid-fittings-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
