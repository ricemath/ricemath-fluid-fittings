import { call, engine } from "./engine.ts";

type Cell = number | string;
interface Record2 {
  value: number;
  stdDev: number;
}
interface Measured {
  value: number;
  stdDev: number;
  warnings: readonly string[];
  unavailable: Record<string, string>;
}
type Invoke = (...args: (number | Record2)[]) => Measured;

/**
 * Run a function of the engine with a standard deviation for each real input.
 * The result is one row: value, std_dev, note. A deviation cell that is empty counts as 0.
 * @param member The name of the function member of the f64 object.
 * @param inputs All inputs in the order of the plain function.
 * @param deviations One standard deviation for each input that is not an integer code.
 * @param isCode True for each input that is an integer code (taps, meter): it has no deviation.
 */
export function uncertain(
  member: string,
  inputs: number[],
  deviations: (number | undefined)[],
  isCode: boolean[],
): Cell[][] {
  let next = 0;
  const args = inputs.map((value, i) => {
    if (isCode[i] === true) return value;
    const stdDev = deviations[next] ?? 0;
    next += 1;
    return { value, stdDev };
  });
  const f64 = engine().f64 as unknown as Record<string, Invoke>;
  const invoke = f64[member];
  if (invoke === undefined) throw new Error(`unknown function member ${member}`);
  const result = call(() => invoke(...args));
  const unavailable = Object.values(result.unavailable);
  if (unavailable.length > 0) return [["#N/A", "#N/A", unavailable.join("; ")]];
  return [[result.value, result.stdDev, result.warnings.join("; ")]];
}
