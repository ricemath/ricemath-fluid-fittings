import { FluidFittingsError, STATUS } from "../../wasm/js/fluid-fittings.js";
import type { Module } from "../../wasm/js/fluid-fittings.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Module): void {
  currentEngine = value;
}

export function engine(): Module {
  if (!currentEngine) throw new Error("The fluid fittings engine has not been initialized");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof FluidFittingsError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
