import { load } from "../../wasm/js/dimensional.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertainFunctions from "./uncertain_functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(
    id: string,
    member:
      | (typeof functions)[keyof typeof functions]
      | (typeof uncertainFunctions)[keyof typeof uncertainFunctions],
  ): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = Object.fromEntries(
  Object.entries({ ...functions, ...uncertainFunctions }).map(([name, member]) => [
    name.toUpperCase(),
    member,
  ]),
);
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_dimensional_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, member] of Object.entries(registrations)) CustomFunctions.associate(id, member);
});
