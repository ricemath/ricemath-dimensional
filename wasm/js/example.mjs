import {readFileSync} from 'node:fs';
import {load, DimensionalError} from './dimensional.js';

const m = await load(readFileSync(process.argv[2]));
console.log(`version ${m.version}`);
console.log(`reynolds(2, 3, 5, 2) = ${m.f64.reynolds(2, 3, 5, 2)}`);
console.log(`f32 mach(6, 2) = ${m.f32.mach(6, 2)}`);
console.log(`nusselt(10, 2, 4) = ${m.f64.nusselt(10, 2, 4)}`);
console.log(`archimedes(1000, 10, 9.81, 0.5, 0.001) = ${m.f64.archimedes(1000, 10, 9.81, 0.5, 0.001)}`);
console.log(`format ${m.f64.formatDimension(m.f64.parseDimension('L T^-1'), 64)}`);
try {
  m.f64.reynolds(1, 1, 1, 0);
} catch (e) {
  if (!(e instanceof DimensionalError)) throw e;
  console.log(`error: status ${e.status}, code ${e.code}, input ${e.input}, reason ${e.reason}`);
}
