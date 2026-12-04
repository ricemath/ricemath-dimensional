import { readFile, readdir } from "node:fs/promises";

export function numbers(bits: string): number[] {
  if (bits === "-") return [];
  return bits.split(",").map((hex): number => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export async function fixtures(): Promise<Map<string, string[]>> {
  const rows = new Map<string, string[]>();
  for (const directory of ["fixtures", "data"]) {
    const root = new URL(`../../../tests/${directory}/`, import.meta.url);
    for (const file of await readdir(root)) {
      if (!file.endsWith(".tsv")) continue;
      const lines = (await readFile(new URL(file, root), "utf8"))
        .trimEnd()
        .split("\n")
        .filter((line): boolean => !line.startsWith("#"));
      for (const [index, line] of lines.slice(1).entries()) {
        rows.set(`${file.slice(0, -4)}:${String(index + 1)}`, line.split("\t"));
      }
    }
  }
  return rows;
}

export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_DIMENSIONAL_RESULTS;
  if (!path) throw new Error("RICEMATH_DIMENSIONAL_RESULTS must name the native results file");
  return (await readFile(path, "utf8"))
    .split("\n")
    .map((line): string[] => line.split("\t"))
    .filter((fields): boolean => fields[0] === "R" && fields[1] === "f64");
}
