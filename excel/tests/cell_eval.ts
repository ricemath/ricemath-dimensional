import * as functions from "../src/functions.ts";
import * as uncertainFunctions from "../src/uncertain_functions.ts";

type Cell = number | string | number[][];
type Callable = (...args: never[]) => unknown;

export interface CellResult {
  text: string;
  raw: unknown;
}

function splitTop(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let quoted = false;
  let current = "";
  for (const char of text) {
    if (char === '"') quoted = !quoted;
    if (!quoted && char === "{") depth++;
    if (!quoted && char === "}") depth--;
    if (!quoted && depth === 0 && char === ",") {
      parts.push(current);
      current = "";
    } else {
      current += char;
    }
  }
  if (current.trim() !== "") parts.push(current);
  return parts.map((part): string => part.trim());
}

function parseArgument(text: string): Cell {
  if (text.startsWith('"')) return text.slice(1, -1);
  if (text.startsWith("{"))
    return text
      .slice(1, -1)
      .split(";")
      .map((row): number[] => row.split(",").map(Number));
  return Number(text);
}

function show(value: unknown): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (typeof value === "string") return value;
  if (Array.isArray(value))
    return (value as unknown[][])
      .map((row): string =>
        row
          .map((cell): string =>
            typeof cell === "number"
              ? Number.isInteger(cell)
                ? String(cell)
                : cell.toPrecision(12)
              : show(cell),
          )
          .join(", "),
      )
      .join("; ");
  return String(value);
}

/** Run one worksheet formula through the add-in wrapper code and print the cell text. */
export function evaluateCell(formula: string): CellResult {
  const match = /^=DIMENSIONAL\.([A-Z_]+)\((.*)\)$/.exec(formula);
  if (!match) throw new Error(`Not a DIMENSIONAL formula: ${formula}`);
  const name = (match[1] ?? "").toLowerCase();
  const members = { ...functions, ...uncertainFunctions } as unknown as Record<
    string,
    Callable | undefined
  >;
  const target = members[name];
  if (!target) throw new Error(`Unknown function: ${name}`);
  const args = splitTop(match[2] ?? "").map(parseArgument);
  try {
    const raw = (target as (...values: Cell[]) => unknown)(...args);
    return { text: show(raw), raw };
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!): /.test(error.message)) throw error;
    return { text: error.message, raw: null };
  }
}
