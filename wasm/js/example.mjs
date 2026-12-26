import { readFile } from 'node:fs/promises';
import { FluidFittingsError, load } from './fluid-fittings.js';

const m = await load(await readFile(process.argv[2]));
console.log(`cvToK(10, 0.1) = ${m.f64.cvToK(10, 0.1)}`);
console.log(`pressureDrop(0.5, 998, 2) [f32] = ${m.f32.pressureDrop(0.5, 998, 2)}`);
console.log(`expansionSudden(0.05, 0.1) = ${m.f64.expansionSudden(0.05, 0.1)}`);
console.log(`bendMiter(45) = ${m.f64.bendMiter(45)}`);
console.log(`orificeCoefficient(0.1, 0.05, 100000, 0) = ${m.f64.orificeCoefficient(0.1, 0.05, 100000, 0)}`);
try {
  m.f64.expansionSudden(-1, 0.1);
} catch (error) {
  if (!(error instanceof FluidFittingsError)) throw error;
  console.log(`expansionSudden(-1, 0.1): status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
