import { DimensionalError } from "../../wasm/js/dimensional.js";
import type { Dimensional } from "../../wasm/js/dimensional.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: Dimensional | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Dimensional): void {
  currentEngine = value;
}

export function engine(): Dimensional {
  if (!currentEngine) throw new Error("Dimensional engine is not set");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Make the error value of a cell, such as #N/A, with the reason as its text. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof DimensionalError)) throw error;
    const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
