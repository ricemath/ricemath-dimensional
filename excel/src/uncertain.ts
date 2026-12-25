import { DimensionalError } from "../../wasm/js/dimensional.js";
import { call, cellError, engine } from "./engine.ts";

/** One cell of a _U result row: a number, a text, or an error value for an unavailable output. */
export type Cell = number | string | Error;

const UNAVAILABLE = 8;

/**
 * Propagate standard deviations through one function and give the row value, std_dev, note.
 * An empty standard deviation cell counts as 0. A bad standard deviation is refused with the
 * error of a bad input; an output without a linear uncertainty gives #N/A in the first two cells
 * and the reason in the note cell.
 */
export function propagate(
  name: string,
  inputs: readonly string[],
  values: readonly number[],
  spreads: readonly (number | null | undefined)[],
): Cell[][] {
  const deviations = spreads.map((spread): number => spread ?? 0);
  return call((): Cell[][] => {
    deviations.forEach((spread, index): void => {
      if (Number.isFinite(spread) && spread >= 0) return;
      const input = inputs[index] ?? "";
      throw new DimensionalError(
        6 + 256 * (index + 1),
        "invalid_input",
        input,
        `std_dev of input ${input} is negative, infinite or NaN`,
      );
    });
    try {
      const [value = NaN, stdDev = NaN, place = 0] = engine().f64.call(`${name}_propagate`, [
        ...values,
        ...deviations,
      ]);
      return [[value, stdDev, place > 0 ? `near_limit: ${inputs[place - 1] ?? ""}` : ""]];
    } catch (error: unknown) {
      if (!(error instanceof DimensionalError) || (error.status & 255) !== UNAVAILABLE) throw error;
      const missing = cellError("#N/A", error.reason);
      return [[missing, missing, error.reason]];
    }
  });
}
