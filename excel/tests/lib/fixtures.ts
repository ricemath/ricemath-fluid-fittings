import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function fromBits(hex: string): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

export function toBits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function bitFields(field: string): string[] {
  return field === "-" ? [] : field.split(",");
}

export function fixtures(): Map<string, string[]> {
  const rows = new Map<string, string[]>();
  for (const stem of [
    "fixtures/values",
    "data/contraction_beveled",
    "data/diffuser_more",
    "data/entrance_orifice",
    "data/orifice_more",
  ]) {
    for (const suffix of ["", "_f32"]) {
      const file = `${stem}${suffix}.tsv`;
      let index = 0;
      for (const line of readFileSync(
        new URL(`../../../tests/${file}`, import.meta.url),
        "utf8",
      ).split("\n")) {
        if (!line || line.startsWith("#") || line.startsWith("function\t")) continue;
        index += 1;
        rows.set(`${file.slice(file.lastIndexOf("/") + 1)}:${String(index)}`, line.split("\t"));
      }
    }
  }
  return rows;
}

export function results(): string[][] {
  const path = process.env.RICEMATH_FLUID_FITTINGS_RESULTS;
  assert.ok(path, "RICEMATH_FLUID_FITTINGS_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trim().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`, "native replay must be complete");
  const rows = lines.map((line): string[] => line.split("\t"));
  for (const row of rows) {
    assert.equal(row.length, 8);
    assert.equal(row[0], "R");
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  return rows.filter((row): boolean => row[1] === "f64");
}
