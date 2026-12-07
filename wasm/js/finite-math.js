/** Stable module statuses, plus malformed wrapper or ABI calls. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, LENGTH_MISMATCH: 2, SINGULAR: 3, NO_VALUE: 4,
  NO_SOLUTION: 5, NULL_POINTER: 6, PANIC: 7, UNKNOWN_ERROR: 8, BAD_CALL: 100,
});

/** A module error, including the last call's input and length details. */
export class FiniteMathError extends Error {
  /** @override */
  name = "FiniteMathError";
  /** @param {number} status @param {string} code @param {string} [input]
   * @param {string} [reason] @param {number} [expected] @param {number} [found] */
  constructor(status, code, input = "", reason = "", expected = 0, found = 0) {
    const detail = [input, reason].filter(Boolean).join(": ");
    super(`${code} (status ${status})${detail ? `: ${detail}` : ""}`);
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.expected = expected;
    this.found = found;
  }
}

// Member name, module name, numeric argument count, payment timing parameter.
/** @type {ReadonlyArray<readonly [string, string, number, boolean]>} */
const scalars = [
  ["fv", "fv", 4, true], ["pv", "pv", 4, true], ["pmt", "pmt", 4, true],
  ["nper", "nper", 4, true], ["rate", "rate", 4, true],
  ["ipmt", "ipmt", 5, true], ["ppmt", "ppmt", 5, true],
  ["simpleInterest", "simple_interest", 3, false],
  ["compoundAmount", "compound_amount", 4, false],
  ["continuousAmount", "continuous_amount", 3, false],
  ["effectiveRate", "effective_rate", 2, false], ["nominalRate", "nominal_rate", 2, false],
  ["timeToMultiple", "time_to_multiple", 2, false],
  ["annuityPv", "annuity_pv", 3, true], ["annuityFv", "annuity_fv", 3, true],
  ["growingAnnuityPv", "growing_annuity_pv", 4, false],
  ["perpetuity", "perpetuity", 2, true], ["growingPerpetuity", "growing_perpetuity", 3, false],
  ["sinkingFundPayment", "sinking_fund_payment", 3, true],
  ["balanceAfter", "balance_after", 4, false], ["totalInterest", "total_interest", 3, false],
  ["totalPaid", "total_paid", 3, false], ["straightLine", "straight_line", 3, false],
  ["decliningBalance", "declining_balance", 4, false],
  ["doubleDecliningBalance", "double_declining_balance", 4, false],
  ["sumOfYearsDigits", "sum_of_years_digits", 4, false],
];

/** File name of the module that the npm package holds next to this file. */
const packagedModule = "finite-math.wasm";

/** Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(packagedModule, import.meta.url);
  const host = /** @type {{process?: {versions?: {node?: string}}}} */ (globalThis);
  if (url.protocol === "file:" && host.process?.versions?.node) {
    // Specifiers in variables: the wrapper keeps no static Node import, so it also loads in a browser.
    const fsName = "node:fs/promises", urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate caller-supplied bytes or a compiled module without host imports.
 * With no argument, load the module packaged next to this file (finite-math.wasm).
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: ReadonlyArray<string>, f64: Object<string, Function>, f32: Object<string, Function>}>}
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const loaded = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(input, {})
  );
  const instance = loaded instanceof WebAssembly.Instance ? loaded : loaded.instance;
  const exports = /** @type {WebAssembly.Exports & {
   * memory: WebAssembly.Memory,
   * rm_finite_wasm_version: () => number,
   * rm_finite_wasm_function_count: () => number,
   * rm_finite_wasm_function_name: (index: number) => number,
   * rm_finite_wasm_status_name: (status: number) => number,
   * rm_finite_wasm_args: (length: number) => number,
   * rm_finite_wasm_error_ptr: () => number,
   * rm_finite_wasm_result_len: () => number,
   * rm_finite_wasm_result_ptr: () => number,
   * rm_finite_wasm_call: (id: number, when: number) => number,
   * rm_finite_wasm_call_f32: (id: number, when: number) => number
   * }} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [limit] @returns {string} */
  function text(address, limit) {
    const bytes = new Uint8Array(exports.memory.buffer);
    const end = Math.min(bytes.length, limit === undefined ? bytes.length : address + limit);
    let stop = address;
    while (stop < end && bytes[stop] !== 0) stop++;
    return decoder.decode(bytes.subarray(address, stop));
  }
  const version = text(exports.rm_finite_wasm_version());
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_finite_wasm_function_count() },
    (_, i) => text(exports.rm_finite_wasm_function_name(i)),
  ));
  /** @param {string} input @param {string} reason @returns {FiniteMathError} */
  function badCall(input, reason) {
    return new FiniteMathError(STATUS.BAD_CALL,
      text(exports.rm_finite_wasm_status_name(STATUS.BAD_CALL)), input, reason);
  }
  /** @param {Function} run @returns {Record<string, Function>} */
  function functions(run) {
    /** @param {string} name @param {ArrayLike<number>} args @param {string | number} [when]
     * @returns {Float64Array} */
    function call(name, args, when = "end") {
      const id = functionNames.indexOf(name);
      if (id < 0) throw badCall("name", "unknown function");
      const timing = when === "end" || when === 0 ? 0 : when === "begin" || when === 1 ? 1 : -1;
      if (timing < 0) throw badCall("when", "must be end, begin, 0 or 1");
      const address = exports.rm_finite_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const status = run(id, timing);
      if (status !== STATUS.OK) {
        const pointer = exports.rm_finite_wasm_error_ptr();
        const record = new DataView(exports.memory.buffer, pointer, 128);
        const expected = Number(record.getBigUint64(0, true));
        const found = Number(record.getBigUint64(8, true));
        const errorStatus = record.getInt32(16, true);
        const input = text(pointer + 20, 28);
        const reason = text(pointer + 48, 80);
        const code = text(exports.rm_finite_wasm_status_name(errorStatus));
        throw new FiniteMathError(errorStatus, code, input, reason, expected, found);
      }
      const length = exports.rm_finite_wasm_result_len();
      const pointer = exports.rm_finite_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    }
    /** @type {Record<string, (...args: any[]) => any>} */
    const api = { call };
    for (const [member, name, count, hasWhen] of scalars) {
      api[member] = (/** @type {number[]} */ ...args) => call(name, args.slice(0, count), hasWhen ? args[count] : "end")[0];
    }
    /** @type {Record<string, (...args: any[]) => any>} */
    const methods = {
      npv: (rate, values) => call("npv", [rate, ...Array.from(values)])[0],
      irr: (values) => call("irr", values)[0],
      mirr: (values, financeRate, reinvestRate) => call("mirr", [financeRate, reinvestRate, ...Array.from(values)])[0],
      determinant: (n, a) => call("determinant", [n, ...Array.from(a)])[0],
      add: (rows, cols, a, b) => call("add", [rows, cols, ...Array.from(a), ...Array.from(b)]),
      multiply: (m, k, p, a, b) => call("multiply", [m, k, p, ...Array.from(a), ...Array.from(b)]),
      power: (n, a, e) => call("power", [n, e, ...Array.from(a)]),
      solve: (n, a, b) => call("solve", [n, ...Array.from(a), ...Array.from(b)]),
      inverse: (n, a) => call("inverse", [n, ...Array.from(a)]),
      isRowStochastic: (n, p, tol) => call("is_row_stochastic", [n, tol, ...Array.from(p)])[0] !== 0,
      distributionAfter: (n, p, start, steps) => call("distribution_after", [n, steps, ...Array.from(p), ...Array.from(start)]),
      stationaryDistribution: (n, p) => call("stationary_distribution", [n, ...Array.from(p)]),
      fundamentalMatrix: (t, q) => call("fundamental_matrix", [t, ...Array.from(q)]),
      expectedSteps: (t, q) => call("expected_steps", [t, ...Array.from(q)]),
      absorptionProbabilities: (t, a, q, r) => call("absorption_probabilities", [t, a, ...Array.from(q), ...Array.from(r)]),
      schedule: (rate, nper, principal) => {
        const result = call("schedule", [rate, nper, principal, 0]);
        return Array.from({ length: result.length / 4 }, (_, i) => ({
          number: i + 1, payment: result[i * 4], interest: result[i * 4 + 1],
          principal: result[i * 4 + 2], balance: result[i * 4 + 3],
        }));
      },
    };
    Object.assign(api, methods);
    return api;
  }
  return { version, exports, functionNames,
    f64: functions(exports.rm_finite_wasm_call), f32: functions(exports.rm_finite_wasm_call_f32) };
}
