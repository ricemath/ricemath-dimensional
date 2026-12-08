/** Status kinds shared with the C library. Core statuses also encode the argument position. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** An error reported by the module, or an invalid wrapper call. */
export class DimensionalError extends Error {
  /** @param {number} status Full C status. @param {string} code Status kind name.
   * @param {string} input Core detail field. @param {string} reason Detail reason. */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "DimensionalError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @typedef {{readonly exponents: readonly number[]}} Dimension */
/** @typedef {{readonly num: bigint, readonly den: bigint}} Rational */
/** @typedef {(...args: any[]) => any} Member */
/** @typedef {Record<string, Member> & {call: (name: string, args: ArrayLike<number>) => readonly number[]}} Functions */
// One table supplies every member, module name, and positional argument name.
const members = [
  ["reynolds", "reynolds", "rho v l mu"],
  ["reynoldsKinematic", "reynolds_kinematic", "v l nu"],
  ["mach", "mach", "v c"], ["froude", "froude", "v g l"], ["euler", "euler", "dp rho v"],
  ["strouhal", "strouhal", "f l v"], ["knudsen", "knudsen", "lambda l"],
  ["weber", "weber", "rho v l sigma"], ["capillary", "capillary", "mu v sigma"],
  ["bond", "bond", "drho g l sigma"], ["prandtl", "prandtl", "cp mu k"],
  ["nusselt", "nusselt", "h l k"], ["biot", "biot", "h l k"],
  ["peclet", "peclet", "v l alpha"], ["stanton", "stanton", "h rho v cp"],
  ["fourier", "fourier", "alpha t l"], ["schmidt", "schmidt", "nu d"],
  ["sherwood", "sherwood", "hm l d"], ["lewis", "lewis", "alpha d"],
  ["massPeclet", "mass_peclet", "v l d"], ["grashof", "grashof", "g beta dt l nu"],
  ["rayleigh", "rayleigh", "g beta dt l nu alpha"],
  ["richardson", "richardson", "g beta dt l v"], ["eckert", "eckert", "v cp dt"],
  ["echelonForm", "echelon_form", "vars"], ["rank", "rank", "vars"],
  ["productDimension", "product_dimension", "vars exponents"],
  ["nullspaceBasis", "nullspace_basis", "vars"], ["defaultRepeating", "default_repeating", "vars"],
  ["piGroups", "pi_groups", "vars repeating"],
  ["dimensionProduct", "dimension_product", "a b"], ["dimensionQuotient", "dimension_quotient", "a b"],
  ["dimensionPower", "dimension_power", "d exponent"], ["rationalNew", "rational_new", "num den"],
  ["rationalCheckedAdd", "rational_checked_add", "a b"], ["rationalCheckedSub", "rational_checked_sub", "a b"],
  ["rationalCheckedMul", "rational_checked_mul", "a b"], ["rationalCheckedDiv", "rational_checked_div", "a b"],
  ["rationalCheckedNeg", "rational_checked_neg", "a"], ["formatDimension", "format_dimension", "d bufferSize"], ["parseDimension", "parse_dimension", "text"],
  ["find", "find", "symbol"], ["catalog", "catalog", ""],
  ["archimedes", "archimedes", "rho drho g l mu"], ["galilei", "galilei", "g l nu"],
  ["morton", "morton", "g mu drho rho sigma"], ["ohnesorge", "ohnesorge", "mu rho sigma l"],
  ["dean", "dean", "rho v d mu dc"], ["rossby", "rossby", "v f l"], ["ekman", "ekman", "nu f l"],
  ["cauchy", "cauchy", "rho v k_bulk"], ["stokesNumber", "stokes_number", "tau v l"],
  ["hartmann", "hartmann", "b l sigma_e mu"], ["jakob", "jakob", "cp dt h_fg"],
  ["stefan", "stefan", "cp dt l_f"], ["graetz", "graetz", "v d x alpha"],
  ["boiling", "boiling", "q mass_flux h_fg"], ["damkohler", "damkohler", "k l v"],
  ["thieleModulus", "thiele_modulus", "l k d"], ["massStanton", "mass_stanton", "hm v"],
  ["massBiot", "mass_biot", "hm l d"],
  ["repeatingByPreference", "repeating_by_preference", "vars order"],
  ["isRepeatingSet", "is_repeating_set", "vars repeating"],
  ["piValue", "pi_value", "group values"],
  ["prototypeValue", "prototype_value", "group model prototype unknown"],
];
const encoder = new TextEncoder();
const decoder = new TextDecoder();
/** @param {string} reason */
function bad(reason) { return new DimensionalError(STATUS.BAD_CALL, "bad_call", "", reason); }
/** @param {any} value @returns {number[]} */
function flatten(value) {
  if (typeof value === "string") return Array.from(encoder.encode(value));
  if (typeof value === "number") return [value];
  if (typeof value === "bigint") {
    if (value < -9007199254740991n || value > 9007199254740991n) throw bad("integer exceeds safe input range");
    return [Number(value)];
  }
  if (typeof value === "object" && value && "exponents" in value) return flatten(value.exponents);
  if (typeof value === "object" && value && "num" in value && "den" in value) return [...flatten(value.num), ...flatten(value.den)];
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {ArrayLike<any>} */ (value)).flatMap(flatten);
  throw bad("unsupported argument");
}
/** File name of the module that the npm package ships next to this file. */
const PACKAGED_WASM = "dimensional.wasm";
/** Read the packaged module: from the file system in Node, with fetch elsewhere.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>} */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  const host = /** @type {{versions?: {node?: string}} | undefined} */ (Reflect.get(globalThis, "process"));
  if (host && host.versions && host.versions.node) {
    // Specifiers in variables: browsers and bundlers never resolve the Node modules.
    const fsModule = "node:fs/promises";
    const urlModule = "node:url";
    /** @type {{readFile: (path: string) => Promise<Uint8Array>}} */
    const {readFile} = await import(fsModule);
    /** @type {{fileURLToPath: (url: URL) => string}} */
    const {fileURLToPath} = await import(urlModule);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw bad(`cannot fetch ${PACKAGED_WASM}: HTTP ${response.status}`);
  return response.arrayBuffer();
}
/** The bytes to compile: a buffer as it is, a view as the same range of its buffer.
 * @param {ArrayBuffer | ArrayBufferView} bytes */
function moduleBytes(bytes) {
  if (bytes instanceof ArrayBuffer) return bytes;
  return new Uint8Array(/** @type {ArrayBuffer} */ (bytes.buffer), bytes.byteOffset, bytes.byteLength);
}
/** Load supplied bytes or a compiled module. With no argument, load the module packaged next to
 * this file. The module itself makes no imports or network requests.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [given]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Functions, f32: Functions}>} */
export async function load(given) {
  const source = given === undefined ? await packagedBytes() : given;
  // WebAssembly.Module has no members in the types, so the checker needs the type of the other branch.
  const compiled = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    moduleBytes(/** @type {ArrayBuffer | ArrayBufferView} */ (source)));
  const instance = await WebAssembly.instantiate(compiled, {});
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {number[]} args @returns {number} */
  const invoke = (name, ...args) => /** @type {Function} */ (exports[`rm_dimensional_wasm_${name}`])(...args);
  /** @param {number} ptr @param {number} [limit] */
  const text = (ptr, limit = memory.buffer.byteLength - ptr) => {
    const bytes = new Uint8Array(memory.buffer, ptr, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(bytes.subarray(0, end < 0 ? bytes.length : end));
  };
  const count = invoke("function_count");
  const functionNames = Object.freeze(Array.from({length: count}, (_, i) => text(invoke("function_name", i))));
  const version = text(invoke("version"));
  /** @param {boolean} single @returns {Functions} */
  const precision = (single) => {
    /** @param {string} name @param {ArrayLike<number>} args @returns {readonly number[]} */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw bad("unknown function name");
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216) throw bad("invalid argument count");
      const ptr = invoke("args", args.length);
      if (!ptr && args.length) throw bad("argument buffer unavailable");
      new Float64Array(memory.buffer, ptr, args.length).set(args);
      const status = invoke(single ? "call_f32" : "call", number);
      if (status !== STATUS.OK) {
        const detail = invoke("error_ptr");
        const kind = status === STATUS.BAD_CALL ? status : status & 255;
        const codePtr = invoke("status_name", kind);
        throw new DimensionalError(status, codePtr ? text(codePtr) : "unknown_error", text(detail + 48, 32), text(detail + 80, 128));
      }
      const resultPtr = invoke("result_ptr");
      const length = invoke("result_len");
      return Object.freeze(Array.from(new Float64Array(memory.buffer, resultPtr, length)));
    };
    /** @type {Functions} */
    const functions = {call};
    for (const [member, name, parameters] of members) {
      functions[member] = (...args) => {
        if (args.length !== (parameters ? parameters.split(" ").length : 0)) throw bad("wrong member argument count");
        const counted = ["product_dimension", "pi_groups", "repeating_by_preference", "is_repeating_set", "pi_value", "prototype_value"];
        const values = args.flatMap(flatten);
        if (counted.includes(name)) values.unshift(args[0].length);
        const result = call(name, values);
        if (["parse_dimension", "product_dimension", "dimension_product", "dimension_quotient", "dimension_power"].includes(name)) {
          return Object.freeze({exponents: result});
        }
        if (name === "format_dimension") return decoder.decode(Uint8Array.from(result));
        if (name === "is_repeating_set") return result[0] !== 0;
        if (name === "nullspace_basis" || name === "pi_groups") {
          const width = args[0].length * (name === "pi_groups" ? 2 : 1);
          const rows = [];
          for (let i = 0; i < result.length; i += width) {
            const row = result.slice(i, i + width);
            if (name === "nullspace_basis") rows.push(Object.freeze(row));
            else {
              const group = [];
              for (let j = 0; j < row.length; j += 2) group.push(Object.freeze({num: BigInt(row[j]), den: BigInt(row[j + 1])}));
              rows.push(Object.freeze(group));
            }
          }
          return Object.freeze(rows);
        }
        if (["default_repeating", "repeating_by_preference"].includes(name)) return result;
        return result[0];
      };
    }
    return Object.freeze(functions);
  };
  return Object.freeze({version, exports, functionNames, f64: precision(false), f32: precision(true)});
}
