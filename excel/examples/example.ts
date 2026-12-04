import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import { grashof, nusselt, rank, reynolds, schmidt, weber } from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

// Test numbers in coherent SI units; these are not material property data.
const cells: [string, () => number][] = [
  ["=DIMENSIONAL.REYNOLDS(2,3,4,2)", (): number => reynolds(2, 3, 4, 2)],
  ["=DIMENSIONAL.WEBER(2,3,4,2)", (): number => weber(2, 3, 4, 2)],
  ["=DIMENSIONAL.NUSSELT(10,2,4)", (): number => nusselt(10, 2, 4)],
  ["=DIMENSIONAL.SCHMIDT(2,3)", (): number => schmidt(2, 3)],
  ["=DIMENSIONAL.GRASHOF(2,0.5,4,2,2)", (): number => grashof(2, 0.5, 4, 2, 2)],
  ["=DIMENSIONAL.REYNOLDS(2,3,4,0)", (): number => reynolds(2, 3, 4, 0)],
  ["=DIMENSIONAL.RANK({0,1})", (): number => rank([[0, 1]])],
];
console.log("Formula | Cell value (12 significant digits); error hover message");
for (const [formula, evaluate] of cells) {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
