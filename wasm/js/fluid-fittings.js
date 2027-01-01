// JavaScript wrapper of the fluid fittings WebAssembly module (ES module, Node 22 and browsers).
// Formula results come from the module; input conversions are checked here. See docs/wasm.md.
import { FORMS } from './number-forms.js';

/** Status kinds of the C library, and the status of a wrong call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NO_CONVERGENCE: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
  BAD_CALL: 100,
});

/**
 * @typedef {object} ErrorDetail
 * @property {number} code
 * @property {string} input
 * @property {string} reason
 */

/** An error of a call: the status, the kind name and the detail record of the module. */
export class FluidFittingsError extends Error {
  /**
   * @param {number} status The status of the call.
   * @param {string} code The kind name of the status.
   * @param {string} input The name of the argument at fault (the detail field), or "".
   * @param {string} reason The reason text of the detail record, or "".
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'FluidFittingsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * One row for each function: member name, function name of the module, argument names.
 * A function that gives a result struct would name its fields in a fourth item.
 * @type {ReadonlyArray<readonly [string, string, readonly string[]]>}
 */
const TABLE = [
  ['cvToKv', 'cv_to_kv', ['cv']],
  ['kvToCv', 'kv_to_cv', ['kv']],
  ['kToKv', 'k_to_kv', ['k', 'd']],
  ['kvToK', 'kv_to_k', ['kv', 'd']],
  ['kToCv', 'k_to_cv', ['k', 'd']],
  ['cvToK', 'cv_to_k', ['cv', 'd']],
  ['changeKBasis', 'change_k_basis', ['k1', 'd1', 'd2']],
  ['pressureDrop', 'pressure_drop', ['k', 'rho', 'v']],
  ['kFromPressureDrop', 'k_from_pressure_drop', ['dp', 'rho', 'v']],
  ['expansionSudden', 'expansion_sudden', ['d1', 'd2']],
  ['entranceSharp', 'entrance_sharp', []],
  ['exitNormal', 'exit_normal', []],
  ['entranceRounded', 'entrance_rounded', ['d', 'rc']],
  ['entranceAngled', 'entrance_angled', ['angle']],
  ['entranceBeveled', 'entrance_beveled', ['d', 'l', 'angle']],
  ['entranceDistance', 'entrance_distance', ['d', 't']],
  ['contractionSudden', 'contraction_sudden', ['d1', 'd2']],
  ['contractionRounded', 'contraction_rounded', ['d1', 'd2', 'rc']],
  ['contractionConical', 'contraction_conical', ['d1', 'd2', 'angle', 'fd']],
  ['diffuserConical', 'diffuser_conical', ['d1', 'd2', 'angle', 'fd']],
  ['bendRounded', 'bend_rounded', ['d', 'rc', 'angle', 'fd']],
  ['bendMiter', 'bend_miter', ['angle']],
  ['orificeExpansibility', 'orifice_expansibility', ['d', 'd_o', 'p1', 'p2', 'kappa']],
  ['orificePressureLoss', 'orifice_pressure_loss', ['d', 'd_o', 'c', 'dp']],
  ['orificeLossCoefficient', 'orifice_loss_coefficient', ['d', 'd_o', 'c']],
  ['isa1932NozzleCoefficient', 'isa_1932_nozzle_coefficient', ['d', 'd_o', 're_d']],
  ['longRadiusNozzleCoefficient', 'long_radius_nozzle_coefficient', ['d', 'd_o', 're_d']],
  ['venturiNozzleCoefficient', 'venturi_nozzle_coefficient', ['d', 'd_o']],
  ['nozzleExpansibility', 'nozzle_expansibility', ['d', 'd_o', 'p1', 'p2', 'kappa']],
  ['orificeCoefficient', 'orifice_coefficient', ['d', 'd_o', 're_d', 'taps']],
  ['massFlow', 'mass_flow', ['meter', 'd', 'd_o', 'dp', 'rho', 'mu', 'epsilon']],
  ['differentialPressure', 'differential_pressure', ['meter', 'd', 'd_o', 'qm', 'rho', 'mu', 'epsilon']],
  ['contractionBeveled', 'contraction_beveled', ['d1', 'd2', 'l', 'angle']],
  ['diffuserCurved', 'diffuser_curved', ['d1', 'd2', 'l']],
  ['diffuserPipeReducer', 'diffuser_pipe_reducer', ['d1', 'd2', 'l', 'fd1', 'fd2']],
  ['entranceBeveledOrifice', 'entrance_beveled_orifice', ['d', 'd_o', 'l', 'angle']],
  ['orificeQuarterCircleCoefficient', 'orifice_quarter_circle_coefficient', ['d', 'd_o']],
  ['orificeCoefficientFromLoss', 'orifice_coefficient_from_loss', ['d', 'd_o', 'k']],
];

/**
 * Validate a signed 64-bit part before any conversion to Number.
 * @param {any} value
 * @param {string} input
 * @returns {bigint}
 */
function integerPart(value, input) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    throw new FluidFittingsError(STATUS.INVALID_INPUT, 'invalid_input', input, 'must be a signed 64-bit bigint');
  }
  return value;
}

/**
 * Round a ratio once, using an exact quotient and ties to even.
 * Both parts fit i64, so the result is normal and finite in f64.
 * @param {bigint} numerator
 * @param {bigint} denominator
 * @returns {number}
 */
function nearestRatio(numerator, denominator) {
  const negative = (numerator < 0n) !== (denominator < 0n);
  const n = numerator < 0n ? -numerator : numerator;
  const d = denominator < 0n ? -denominator : denominator;
  if (n === 0n) return 0;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent -= 1;
  const shift = 52 - exponent;
  const a = shift >= 0 ? n << BigInt(shift) : n;
  const b = shift >= 0 ? d : d << BigInt(-shift);
  let q = a / b;
  const remainder = a % b;
  if (2n * remainder > b || (2n * remainder === b && q % 2n !== 0n)) q += 1n;
  return (negative ? -Number(q) : Number(q)) * 2 ** (exponent - 52);
}

/**
 * Accept integers without loss and round explicit ratios only once.
 * @param {any} value
 * @param {string} input
 * @param {boolean} integerOnly
 * @returns {number}
 */
function ratioInput(value, input, integerOnly) {
  if (typeof value === 'bigint' || integerOnly) {
    const integer = integerPart(value, input);
    const number = Number(integer);
    if (BigInt(number) !== integer) {
      throw new FluidFittingsError(STATUS.INVALID_INPUT, 'invalid_input', input, 'integer is not exactly representable in f64');
    }
    return number;
  }
  if (typeof value !== 'object' || value === null) {
    throw new FluidFittingsError(STATUS.INVALID_INPUT, 'invalid_input', input, 'must be a bigint or { num, den }');
  }
  const num = integerPart(value.num, input);
  const den = integerPart(value.den, input);
  if (den === 0n) {
    throw new FluidFittingsError(STATUS.INVALID_INPUT, 'invalid_input', input, 'denominator must not be zero');
  }
  return nearestRatio(num, den);
}

const DECODER = new TextDecoder();

/**
 * Reads a zero-ended UTF-8 text of at most `max` bytes.
 * @param {WebAssembly.Memory} memory
 * @param {number} address
 * @param {number} max
 * @returns {string}
 */
function text(memory, address, max) {
  const bytes = new Uint8Array(memory.buffer, address, max);
  const end = bytes.indexOf(0);
  return DECODER.decode(end < 0 ? bytes : bytes.subarray(0, end));
}

/**
 * Makes the precision object of one call export.
 * @param {Record<string, any>} ex
 * @param {string} callExport
 * @param {readonly string[]} functionNames
 * @param {string | null} propagateExport
 */
function precision(ex, callExport, functionNames, propagateExport) {
  const memory = ex.memory;
  /** @param {number} status */
  const fail = (status) => {
    const d = ex.rm_fluidfittings_wasm_error_ptr();
    const view = new DataView(memory.buffer);
    const code = view.getInt32(d, true);
    const kind = text(memory, ex.rm_fluidfittings_wasm_status_name(status), 64);
    return new FluidFittingsError(code, kind, text(memory, d + 48, 32), text(memory, d + 80, 128));
  };
  /**
   * @param {string} name
   * @param {ArrayLike<number>} args
   * @param {string} [target]
   */
  const call = (name, args, target = callExport) => {
    const number = functionNames.indexOf(name);
    if (number < 0) {
      throw new FluidFittingsError(STATUS.BAD_CALL, 'bad_call', '', `unknown function name: ${name}`);
    }
    const list = Array.from(args);
    const at = ex.rm_fluidfittings_wasm_args(list.length);
    if (at === 0 && list.length > 0) throw fail(STATUS.BAD_CALL);
    // The memory can grow during a call: make each view after the export call.
    new Float64Array(memory.buffer, at, list.length).set(list);
    const status = ex[target](number);
    if (status !== 0) throw fail(status);
    const n = ex.rm_fluidfittings_wasm_result_len();
    const values = new Float64Array(memory.buffer, ex.rm_fluidfittings_wasm_result_ptr(), n);
    return n === 1 ? values[0] : Object.freeze(Array.from(values));
  };
  /**
   * The call with measured inputs: `{ value, stdDev }` records mixed with plain numbers.
   * Without a record this is the plain call. Only f64 has the propagation export.
   * @param {string} name
   * @param {ArrayLike<any>} args
   */
  const measured = (name, args) => {
    const list = Array.from(args);
    const isRecord = (/** @type {any} */ x) =>
      typeof x === 'object' && x !== null && 'value' in x && 'stdDev' in x;
    const isUncertain = (/** @type {any} */ x) =>
      typeof x === 'object' && x !== null && 'value' in x && 'std_dev' in x && !('stdDev' in x);
    if (list.some(isUncertain)) {
      throw new FluidFittingsError(
        STATUS.INVALID_INPUT, 'invalid_input', '',
        'an Uncertain object loses the correlation of its inputs: pass { value, stdDev } records',
      );
    }
    if (!list.some(isRecord)) return call(name, list);
    const number = functionNames.indexOf(name);
    if (number < 0) {
      throw new FluidFittingsError(STATUS.BAD_CALL, 'bad_call', '', `unknown function name: ${name}`);
    }
    if (propagateExport === null) {
      throw new FluidFittingsError(STATUS.BAD_CALL, 'bad_call', '', 'measured inputs need the f64 object');
    }
    const row = TABLE.find((r) => r[1] === name);
    const argNames = row ? row[2] : [];
    /** @type {number[]} */
    const values = [];
    /** @type {number[]} */
    const deviations = [];
    list.forEach((x, i) => {
      const plainEnum = argNames[i] === 'taps' || argNames[i] === 'meter';
      if (isRecord(x) && !plainEnum) {
        values.push(x.value);
        deviations.push(x.stdDev);
      } else {
        values.push(isRecord(x) ? x.value : x);
        if (!plainEnum) deviations.push(0);
      }
    });
    const all = values.concat(deviations);
    const at = ex.rm_fluidfittings_wasm_args(all.length);
    if (at === 0 && all.length > 0) throw fail(STATUS.BAD_CALL);
    new Float64Array(memory.buffer, at, all.length).set(all);
    const status = ex[propagateExport](number);
    if (status !== 0) throw fail(status);
    const n = ex.rm_fluidfittings_wasm_result_len();
    const r = Array.from(new Float64Array(memory.buffer, ex.rm_fluidfittings_wasm_result_ptr(), n));
    const real = (row ? row[2] : []).filter((a) => a !== 'taps' && a !== 'meter');
    const warnings = [];
    if (r[2] > 0) {
      warnings.push(`near_limit: ${real[r[2] - 1]}`);
      console.warn(warnings[0]);
    }
    return Object.freeze({
      value: r[0],
      stdDev: r[1],
      gradient: Object.freeze(r.slice(3)),
      warnings: Object.freeze(warnings),
      unavailable: Object.freeze({}),
    });
  };
  /**
   * @type {{call: Function} & Record<string, Function>}
   */
  const object = { call: (/** @type {string} */ name, /** @type {ArrayLike<any>} */ args) => {
    for (let i = 0; i < args.length; i += 1) {
      if (typeof args[i] !== 'number') return measured(name, args);
    }
    return call(name, args);
  } };
  for (const [member, name] of TABLE) {
    object[member] = (/** @type {any[]} */ ...args) => {
      for (let i = 0; i < args.length; i += 1) {
        if (typeof args[i] !== 'number') return measured(name, args);
      }
      return call(name, args);
    };
  }
  for (const row of FORMS) {
    for (const form of ['f32', 'ratio', 'integer']) {
      const member = row[/** @type {'f32' | 'ratio' | 'integer'} */ (form)];
      if (member === undefined) continue;
      object[member] = (/** @type {any[]} */ ...args) => {
        if (args.length !== row.args.length) {
          throw new FluidFittingsError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
        }
        const values = args.map((value, i) => {
          const input = row.args[i];
          if (input === 'taps' || input === 'meter') {
            if (typeof value !== 'number') {
              throw new FluidFittingsError(STATUS.INVALID_INPUT, 'invalid_input', input, 'enum must be a number');
            }
            return value;
          }
          if (form !== 'f32') return ratioInput(value, input, form === 'integer');
          if (typeof value !== 'number' || !Number.isFinite(Math.fround(value))) {
            throw new FluidFittingsError(STATUS.INVALID_INPUT, 'invalid_input', input, 'must be finite in f32');
          }
          return Math.fround(value);
        });
        const result = call(row.name, values, form === 'f32' ? 'rm_fluidfittings_wasm_call_f32' : 'rm_fluidfittings_wasm_call');
        return form === 'f32' ? Math.fround(result) : result;
      };
    }
  }
  return Object.freeze(object);
}

/** File name of the module packaged next to this file (see wasm/build-npm.sh). */
const WASM_FILE = 'fluid-fittings.wasm';

/**
 * Reads the bytes of the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  /** @type {any} */
  const global = globalThis;
  if (global.process?.versions?.node !== undefined) {
    // Specifiers in variables: the type check of this file has no Node types.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = await import(fsName);
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiates the module. With no argument, loads the module file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  let instance;
  if (source instanceof WebAssembly.Module) {
    instance = await WebAssembly.instantiate(source, {});
  } else {
    instance = (await WebAssembly.instantiate(/** @type {BufferSource} */ (source), {})).instance;
  }
  /**
   * @typedef {WebAssembly.Exports & {
   *   memory: WebAssembly.Memory,
   *   rm_fluidfittings_wasm_function_count: () => number,
   *   rm_fluidfittings_wasm_function_name: (index: number) => number,
   *   rm_fluidfittings_wasm_version: () => number
   * }} ModuleExports
   */
  const ex = /** @type {ModuleExports} */ (instance.exports);
  const memory = ex.memory;
  const functionNames = [];
  const count = ex.rm_fluidfittings_wasm_function_count();
  for (let i = 0; i < count; i += 1) {
    functionNames.push(text(memory, ex.rm_fluidfittings_wasm_function_name(i), 128));
  }
  return {
    version: text(memory, ex.rm_fluidfittings_wasm_version(), 64),
    exports: ex,
    functionNames: Object.freeze(functionNames),
    f64: precision(ex, 'rm_fluidfittings_wasm_call', functionNames, 'rm_fluidfittings_wasm_propagate'),
    f32: precision(ex, 'rm_fluidfittings_wasm_call_f32', functionNames, null),
  };
}
