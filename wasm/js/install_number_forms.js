// Lossless transport helpers for the generated number-form adapters.
import {forms} from "./number_forms_generated.js";

/** @param {bigint} value @param {(reason: string) => Error} bad */
function limbs(value, bad) {
  if (typeof value !== "bigint" || value < -(1n << 63n) || value >= (1n << 63n)) throw bad("integer is outside signed 64-bit range");
  const bits = BigInt.asUintN(64, value);
  return [Number(bits & 0xffffffffn), Number(bits >> 32n)];
}

/** @param {any} value @param {boolean} integer @param {(reason: string) => Error} bad */
function input(value, integer, bad) {
  if (typeof value === "bigint") return [...limbs(value, bad), 1, 0];
  if (!integer && value && typeof value === "object" && typeof value.num === "bigint" && typeof value.den === "bigint") {
    return [...limbs(value.num, bad), ...limbs(value.den, bad)];
  }
  throw bad("expected a bigint or a ratio with bigint parts");
}

/** @param {readonly number[]} parts */
function whole(parts) {
  let bits = 0n;
  for (let i = parts.length - 1; i >= 0; i -= 1) bits = (bits << 32n) | BigInt(parts[i]);
  return BigInt.asIntN(128, bits);
}

/** Install the generated suffix forms before the precision group is frozen.
 * @param {Record<string, (...args: any[]) => any>} functions
 * @param {(name: string, args: number[], mode: string) => readonly number[]} call
 * @param {(reason: string) => Error} bad
 * @param {Record<string, (...args: any[]) => any>} singles */
export function installNumberForms(functions, call, bad, singles) {
  for (const form of forms) {
    if (form.structured && form.f32) {
      const single = singles[form.member];
      functions[form.f32] = (...args) => single(...args);
      continue;
    }
    if (form.f32) functions[form.f32] = (...args) => {
      if (args.length !== form.args.length || args.some((v) => typeof v !== "number")) throw bad("wrong f32 arguments");
      return Math.fround(call(form.name, args.map(Math.fround), "call_f32")[0]);
    };
    for (const [name, integer] of [[form.ratio, false], [form.integer, true]]) {
      if (typeof name !== "string") continue;
      functions[name] = (...args) => {
        if (args.length !== form.args.length) throw bad("wrong ratio argument count");
        const result = call(form.name, args.flatMap((v) => input(v, Boolean(integer), bad)), "call_ratio");
        if (result.length === 1) return result[0];
        return Object.freeze({num: whole(result.slice(0, 4)), den: whole(result.slice(4))});
      };
    }
  }
}
