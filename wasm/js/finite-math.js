// @generated number-form regions by tools/wasm/gen_number_forms.py.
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


// Module name -> [positions of the real inputs in the plain call, their names]. Other arguments are exact selectors.
/** @type {Readonly<Record<string, readonly [ReadonlyArray<number>, ReadonlyArray<string>]>>} */
const measuredInputs = {
  fv: [[0, 1, 2, 3], ["rate", "nper", "pmt", "pv"]], pv: [[0, 1, 2, 3], ["rate", "nper", "pmt", "fv"]],
  pmt: [[0, 1, 2, 3], ["rate", "nper", "pv", "fv"]], nper: [[0, 1, 2, 3], ["rate", "pmt", "pv", "fv"]],
  rate: [[0, 1, 2, 3], ["nper", "pmt", "pv", "fv"]],
  ipmt: [[0, 2, 3, 4], ["rate", "nper", "pv", "fv"]], ppmt: [[0, 2, 3, 4], ["rate", "nper", "pv", "fv"]],
  simple_interest: [[0, 1, 2], ["principal", "rate", "time"]],
  compound_amount: [[0, 1, 3], ["principal", "annual_rate", "years"]],
  continuous_amount: [[0, 1, 2], ["principal", "annual_rate", "years"]],
  effective_rate: [[0], ["nominal_rate"]], nominal_rate: [[0], ["effective_rate"]],
  time_to_multiple: [[0, 1], ["rate", "multiple"]],
  annuity_pv: [[0, 1, 2], ["rate", "nper", "payment"]], annuity_fv: [[0, 1, 2], ["rate", "nper", "payment"]],
  growing_annuity_pv: [[0, 1, 2, 3], ["rate", "growth", "nper", "payment"]],
  perpetuity: [[0, 1], ["rate", "payment"]], growing_perpetuity: [[0, 1, 2], ["rate", "growth", "payment"]],
  sinking_fund_payment: [[0, 1, 2], ["rate", "nper", "future_value"]],
  balance_after: [[0, 2], ["rate", "principal"]], total_interest: [[0, 2], ["rate", "principal"]],
  total_paid: [[0, 2], ["rate", "principal"]],
  straight_line: [[0, 1], ["cost", "salvage"]], declining_balance: [[0, 1], ["cost", "salvage"]],
  double_declining_balance: [[0, 1], ["cost", "salvage"]], sum_of_years_digits: [[0, 1], ["cost", "salvage"]],
};

/** Convention name -> code of the day count function. @type {Readonly<Record<string, number>>} */
const conventionCodes = {
  "30/360": 0, "30E/360": 1, "Actual/360": 2, "Actual/365": 3, "Actual/364": 4, "Actual/Actual ISDA": 5, "Actual/Actual ICMA": 6,
};

/** The six numbers of a bond in call order.
 * @param {{face: number, couponRate: number, frequency: number, periods: number, redemption: number, nextCouponFraction: number}} b
 * @returns {number[]} */
function bondArgs(b) {
  return [b.face, b.couponRate, b.frequency, b.periods, b.redemption, b.nextCouponFraction];
}

/** A measured input: a plain object with a value and a standard deviation.
 * @param {unknown} v @returns {v is {value: number, stdDev: number}} */
function isRecord(v) {
  return typeof v === "object" && v !== null && typeof /** @type {any} */ (v).value === "number"
    && "stdDev" in v;
}

/** A RiceMath Uncertain object keeps correlations that one record cannot carry.
 * @param {unknown} v @returns {boolean} */
function isUncertainObject(v) {
  if (typeof v !== "object" || v === null) return false;
  const o = /** @type {any} */ (v);
  return o.constructor?.name === "Uncertain" || "correlations" in o || "correlation" in o
    || ("std_dev" in o && !("stdDev" in o));
}

/** Names of the dated cash flow functions, in the order of the module's dated numbers. */
const wholeNames = ["loan_summary", "loan_compare", "extra_payment_effect", "savings_goal"];
const datedNames = ["npv_dated", "irr_dated", "xnpv", "xnpv_with", "xirr", "xirr_all", "xnpv_u", "xirr_u"];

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
   * rm_finite_wasm_call_f32: (id: number, when: number) => number,
   * rm_finite_wasm_call_u: (id: number, when: number) => number,
   * rm_finite_wasm_call_f32_u: (id: number, when: number) => number,
   * rm_finite_wasm_lp_solve: () => number,
   * rm_finite_wasm_lp_solve_exact: () => number,
   * rm_finite_wasm_lp_solve_steps: () => number,
   * rm_finite_wasm_call_whole: (id: number, when: number) => number,
   * rm_finite_wasm_call_whole_f32: (id: number, when: number) => number,
   * rm_finite_wasm_call_dated: (id: number, when: number) => number,
   * rm_finite_wasm_call_dated_f32: (id: number, when: number) => number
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
  /** @returns {FiniteMathError} */
  function readError() {
    const pointer = exports.rm_finite_wasm_error_ptr();
    const record = new DataView(exports.memory.buffer, pointer, 128);
    const expected = Number(record.getBigUint64(0, true));
    const found = Number(record.getBigUint64(8, true));
    const errorStatus = record.getInt32(16, true);
    const input = text(pointer + 20, 28);
    const reason = text(pointer + 48, 80);
    const code = text(exports.rm_finite_wasm_status_name(errorStatus));
    return new FiniteMathError(errorStatus, code, input, reason, expected, found);
  }
  /** @param {Function} run @param {Function} runMeasured @param {Function} runDated @param {Function} runWhole @returns {Record<string, Function>} */
  function functions(run, runMeasured, runDated, runWhole) {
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
      if (status !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const pointer = exports.rm_finite_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    }
    /** @type {Record<string, (...args: any[]) => any>} */
    const api = { call };
    /** Run a call whose real inputs include measured records (reached only after numeric dispatch fails).
     * @param {string} name @param {any[]} args @param {string | number} when */
    function measuredCall(name, args, when = "end") {
      const id = functionNames.indexOf(name);
      const [positions, names] = measuredInputs[name] ?? [[], []];
      const plain = args.map((a) => (typeof a === "number" ? a : NaN));
      /** @type {number[]} */
      const sds = [];
      positions.forEach((p, k) => {
        const a = args[p];
        if (isUncertainObject(a)) {
          throw badCall(names[k] ?? "", "an Uncertain object holds correlations that this call would lose; pass { value, stdDev } and use the gradient");
        }
        if (isRecord(a)) {
          plain[p] = a.value;
          sds.push(Number(a.stdDev));
        } else sds.push(0);
      });
      const timing = when === "end" || when === 0 ? 0 : when === "begin" || when === 1 ? 1 : -1;
      if (timing < 0) throw badCall("when", "must be end, begin, 0 or 1");
      const all = [...plain, ...sds];
      const address = exports.rm_finite_wasm_args(all.length);
      new Float64Array(exports.memory.buffer, address, all.length).set(all);
      const status = runMeasured(id, timing);
      if (status !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const r = new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_finite_wasm_result_ptr(), length));
      const hit = r[2] ?? -1;
      const near = hit >= 0 ? (names[hit] ?? null) : null;
      const warnings = near === null ? [] : [`near_limit: ${near}`];
      for (const w of warnings) console.warn(w);
      return { value: r[0], stdDev: r[1], gradient: Array.from(r.subarray(3)), near_limit: near, warnings, unavailable: {} };
    }
    const relationCodes = { "<=": 0, ">=": 1, "=": 2 };
    const statusNames = ["optimal", "infeasible", "unbounded"];
    /** Exact linear programming. Each number is taken as its exact binary fraction, so the optimum is exact.
     * @param {"max" | "min"} sense @param {ArrayLike<number>} c @param {ArrayLike<number>} a
     * @param {ReadonlyArray<"<=" | ">=" | "=">} relations @param {ArrayLike<number>} b */
    api.lpSolve = (sense, c, a, relations, b) => {
      if (sense !== "max" && sense !== "min") throw badCall("sense", "must be max or min");
      const codes = relations.map((r) => /** @type {Record<string, number>} */ (relationCodes)[r]);
      if (codes.some((k) => k === undefined)) throw badCall("relations", "each must be <=, >= or =");
      const n = c.length, m = b.length;
      const all = [sense === "max" ? 0 : 1, n, m, ...Array.from(c), ...Array.from(a), ...codes, ...Array.from(b)];
      const address = exports.rm_finite_wasm_args(all.length);
      new Float64Array(exports.memory.buffer, address, all.length).set(all);
      if (exports.rm_finite_wasm_lp_solve() !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const r = new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_finite_wasm_result_ptr(), length));
      return {
        status: statusNames[r[0]], objective: r[1], pivots: r[2], alternativeOptima: r[3] === 1,
        x: Array.from(r.subarray(4, 4 + n)), slack: Array.from(r.subarray(4 + n, 4 + n + m)),
        dual: Array.from(r.subarray(4 + n + m, 4 + n + 2 * m)),
        reducedCost: Array.from(r.subarray(4 + n + 2 * m, 4 + 2 * n + 2 * m)),
      };
    };
    /** A fraction input: a whole number, a "p/q" text or a [p, q] pair, as numerator and denominator.
     * @param {any} v @param {string} name @returns {[number, number]} */
    function fractionPart(v, name) {
      /** @type {[number, number]} */
      let pair;
      if (typeof v === "number") pair = [v, 1];
      else if (typeof v === "string") {
        const t = v.trim().split("/");
        pair = [Number(t[0]), t.length === 2 ? Number(t[1]) : 1];
        if (t.length > 2 || t.some((x) => x.trim() === "")) throw badCall(name, "must be a whole number or a text p/q");
      } else if (Array.isArray(v) && v.length === 2) pair = [Number(v[0]), Number(v[1])];
      else throw badCall(name, "must be a whole number, a text p/q or a [p, q] pair");
      const limit = Number.MAX_SAFE_INTEGER;
      if (!pair.every((k) => Number.isInteger(k) && Math.abs(k) <= limit)) throw badCall(name, "each part must be a whole number of at most 2^53");
      return pair;
    }
    /** @param {any} sense @param {ArrayLike<any>} c @param {ArrayLike<any>} a @param {ReadonlyArray<string>} relations @param {ArrayLike<any>} b */
    function exactArguments(sense, c, a, relations, b) {
      if (sense !== "max" && sense !== "min") throw badCall("sense", "must be max or min");
      const codes = relations.map((r) => /** @type {Record<string, number>} */ (relationCodes)[r]);
      if (codes.some((k) => k === undefined)) throw badCall("relations", "each must be <=, >= or =");
      const n = c.length, m = b.length;
      const cp = Array.from(c, (v) => fractionPart(v, "c")), ap = Array.from(a, (v) => fractionPart(v, "a")), bp = Array.from(b, (v) => fractionPart(v, "b"));
      const all = [sense === "max" ? 0 : 1, n, m, ...cp.map((p) => p[0]), ...cp.map((p) => p[1]), ...ap.map((p) => p[0]), ...ap.map((p) => p[1]),
        ...codes, ...bp.map((p) => p[0]), ...bp.map((p) => p[1])];
      const address = exports.rm_finite_wasm_args(all.length);
      new Float64Array(exports.memory.buffer, address, all.length).set(all);
      return { n, m };
    }
    /** @param {Float64Array} r @param {number} at @returns {{ num: number, den: number }} */
    const fractionAt = (r, at) => ({ num: r[at], den: r[at + 1] });
    /** Exact linear programming with fractions in and out. Each value is a whole number, a text "p/q" or a [p, q] pair; parts are at most 2^53.
     * @param {"max" | "min"} sense @param {ArrayLike<any>} c @param {ArrayLike<any>} a
     * @param {ReadonlyArray<"<=" | ">=" | "=">} relations @param {ArrayLike<any>} b */
    api.lpSolveExact = (sense, c, a, relations, b) => {
      const { n, m } = exactArguments(sense, c, a, relations, b);
      if (exports.rm_finite_wasm_lp_solve_exact() !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const r = new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_finite_wasm_result_ptr(), length));
      const out = { status: statusNames[r[0]], pivots: r[1], alternativeOptima: r[2] === 1, objective: { num: 0, den: 1 }, x: /** @type {any[]} */ ([]), slack: /** @type {any[]} */ ([]), dual: /** @type {any[]} */ ([]), reducedCost: /** @type {any[]} */ ([]) };
      if (r[0] !== 0) return out;
      let at = 3;
      out.objective = fractionAt(r, at); at += 2;
      for (const [list, k] of /** @type {[any[], number][]} */ ([[out.x, n], [out.slack, m], [out.dual, m], [out.reducedCost, n]])) {
        for (let i = 0; i < k; i++, at += 2) list.push(fractionAt(r, at));
      }
      return out;
    };
    /** Exact linear programming that shows each tableau. `onTableau` is called with
     * { phase, entering, leaving, rows, cols, cells } before each pivot and at the end (entering and leaving are null when none);
     * `cells` is (rows+1) rows of (cols+1) fractions, the last row the cost row, the last column the right side.
     * @param {"max" | "min"} sense @param {ArrayLike<any>} c @param {ArrayLike<any>} a
     * @param {ReadonlyArray<"<=" | ">=" | "=">} relations @param {ArrayLike<any>} b
     * @param {(t: { phase: number, entering: number | null, leaving: number | null, rows: number, cols: number, cells: { num: number, den: number }[][] }) => void} onTableau */
    api.lpSolveSteps = (sense, c, a, relations, b, onTableau) => {
      if (typeof onTableau !== "function") throw badCall("onTableau", "must be a function");
      exactArguments(sense, c, a, relations, b);
      if (exports.rm_finite_wasm_lp_solve_steps() !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const r = new Float64Array(new Float64Array(exports.memory.buffer, exports.rm_finite_wasm_result_ptr(), length));
      let at = 4;
      for (let t = 0; t < r[3]; t++) {
        const [phase, entering, leaving, rows, cols] = [r[at], r[at + 1], r[at + 2], r[at + 3], r[at + 4]];
        at += 5;
        const cells = [];
        for (let i = 0; i <= rows; i++) {
          const row = [];
          for (let j = 0; j <= cols; j++, at += 2) row.push(fractionAt(r, at));
          cells.push(row);
        }
        onTableau({ phase, entering: entering < 0 ? null : entering, leaving: leaving < 0 ? null : leaving, rows, cols, cells });
      }
      return { status: statusNames[r[0]], pivots: r[1], alternativeOptima: r[2] === 1 };
    };
    for (const [member, name, count, hasWhen] of scalars) {
      api[member] = (/** @type {any[]} */ ...args) => {
        // Numeric dispatch first: all real inputs numbers is the plain path, unchanged.
        let numeric = true;
        for (let i = 0; i < count; i++) if (typeof args[i] !== "number") { numeric = false; break; }
        if (!numeric && measuredInputs[name] && args.slice(0, count).some((a) => isRecord(a) || isUncertainObject(a))) {
          return measuredCall(name, args.slice(0, count), hasWhen ? args[count] : "end");
        }
        return call(name, args.slice(0, count), hasWhen ? args[count] : "end")[0];
      };
    }
    /** The dated functions: scalars, the count, then the lists, in one argument array.
     * @param {string} name @param {number[]} args @returns {Float64Array} */
    function callDated(name, args) {
      const id = datedNames.indexOf(name);
      const address = exports.rm_finite_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      if (runDated(id, 0) !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const pointer = exports.rm_finite_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    }
    /** One whole-task call: the arguments in order, then the results as numbers.
     * @param {string} name @param {number[]} args @param {number} [timing] @returns {Float64Array} */
    function callWhole(name, args, timing = 0) {
      const id = wholeNames.indexOf(name);
      const address = exports.rm_finite_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      if (runWhole(id, timing) !== STATUS.OK) throw readError();
      const length = exports.rm_finite_wasm_result_len();
      const pointer = exports.rm_finite_wasm_result_ptr();
      return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
    }
    /** A date as [year, month, day] from that array or from a Date (the UTC calendar day).
     * @param {number[] | Date} d @returns {number[]} */
    const dateParts = (d) => (d instanceof Date ? [d.getUTCFullYear(), d.getUTCMonth() + 1, d.getUTCDate()] : Array.from(d));
    /** @param {Record<string, number>} t @returns {number[]} */
    const termsArgs = (t) => [t.principal, t.ratePercentPerYear, t.paymentsPerYear, t.payments, t.fees];
    /** Day numbers from numbers (whole days) or Date objects (the UTC calendar day).
     * @param {ArrayLike<number | Date>} days @returns {number[]} */
    const dayNumbers = (days) => Array.from(days, (d) => (d instanceof Date ? Math.floor(d.getTime() / 86400000) : d));
    /** @param {ArrayLike<number>} a @returns {number[]} */
    const list = (a) => Array.from(a);
    /** @type {Record<string, (...args: any[]) => any>} */
    const methods = {
      loanSummary: (x) => {
        const r = callWhole("loan_summary", [x.principal, x.ratePercentPerYear, x.paymentsPerYear, x.payments, ...dateParts(x.firstPayment)]);
        return { payment: r[0], totalPaid: r[1], totalInterest: r[2], firstInterest: r[3], firstPrincipal: r[4], lastPayment: [r[5], r[6], r[7]] };
      },
      loanCompare: (x) => {
        const r = callWhole("loan_compare", [...termsArgs(x.a), ...termsArgs(x.b)]);
        return { paymentA: r[0], paymentB: r[1], totalCostA: r[2], totalCostB: r[3], paymentDifference: r[4], costDifference: r[5],
          cheaper: ["first", "second", "equal"][r[6]] };
      },
      extraPaymentEffect: (x) => {
        const r = callWhole("extra_payment_effect", [x.principal, x.ratePercentPerYear, x.paymentsPerYear, x.payments, x.extraPayment]);
        return { payment: r[0], paymentsBefore: r[1], paymentsAfter: r[2], paymentsSaved: r[3], interestBefore: r[4], interestAfter: r[5],
          interestSaved: r[6], lastPaymentAmount: r[7] };
      },
      savingsGoal: (x) => {
        const when = x.when ?? "end";
        const timing = when === "end" || when === 0 ? 0 : when === "begin" || when === 1 ? 1 : -1;
        if (timing < 0) throw badCall("when", "must be end, begin, 0 or 1");
        const r = callWhole("savings_goal", [x.target, x.startBalance, x.ratePercentPerYear, x.depositsPerYear, x.deposits], timing);
        return { deposit: r[0], totalDeposits: r[1], valueOfStart: r[2], interestEarned: r[3], reachedWithoutDeposits: r[4] !== 0 };
      },
      npvDated: (rate, amounts, times) => callDated("npv_dated", [rate, amounts.length, ...list(amounts), ...list(times)])[0],
      irrDated: (amounts, times) => callDated("irr_dated", [amounts.length, ...list(amounts), ...list(times)])[0],
      xnpv: (rate, amounts, days) => callDated("xnpv", [rate, amounts.length, ...list(amounts), ...dayNumbers(days)])[0],
      xnpvWith: (rate, amounts, days, yearDays) => callDated("xnpv_with", [rate, yearDays, amounts.length, ...list(amounts), ...dayNumbers(days)])[0],
      xirr: (amounts, days, guess = 0.1) => callDated("xirr", [guess, amounts.length, ...list(amounts), ...dayNumbers(days)])[0],
      xirrAll: (amounts, days, low, high, maxRoots = 64) => callDated("xirr_all", [low, high, maxRoots, amounts.length, ...list(amounts), ...dayNumbers(days)]),
      xnpvU: (rate, rateStdDev, amounts, amountStdDevs, days) => {
        const r = callDated("xnpv_u", [rate, rateStdDev, amounts.length, ...list(amounts), ...list(amountStdDevs), ...dayNumbers(days)]);
        return { value: r[0], stdDev: r[1] };
      },
      xirrU: (amounts, amountStdDevs, days, guess = 0.1) => {
        const r = callDated("xirr_u", [guess, amounts.length, ...list(amounts), ...list(amountStdDevs), ...dayNumbers(days)]);
        return { value: r[0], stdDev: r[1] };
      },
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
      bondPrice: (bond, yieldRate) => {
        const r = call("bond_price", [...bondArgs(bond), yieldRate]);
        return { dirty: r[0], accrued: r[1], clean: r[2] };
      },
      bondYield: (dirtyPrice, bond) => call("bond_yield", [dirtyPrice, ...bondArgs(bond)])[0],
      bondDuration: (bond, yieldRate) => {
        const r = call("bond_duration", [...bondArgs(bond), yieldRate]);
        return { macaulay: r[0], modified: r[1], convexity: r[2], priceChange1bp: r[3] };
      },
      zeroCouponPrice: (face, yieldRate, frequency, years) => call("zero_coupon_price", [face, yieldRate, frequency, years])[0],
      zeroCouponYield: (price, face, frequency, years) => call("zero_coupon_yield", [price, face, frequency, years])[0],
      dayCountFactor: (start, end, convention, icma) => {
        const next = icma ? icma.nextCoupon : [0, 0, 0];
        const r = call("day_count_factor", [...start, ...end, conventionCodes[convention] ?? -1, ...next, icma ? icma.frequency : 0]);
        return { factor: r[0], numerator: r[1], denominator: r[2] };
      },
      daysBetween: (start, end) => call("days_between", [...start, ...end])[0],
      isLeapYear: (year) => call("is_leap_year", [year])[0] !== 0,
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
// @generated number forms begin
  /** @param {any} value @returns {number} */
  function ratioNumber(value) {
    const pair = typeof value === "bigint" ? { num: value, den: 1n } : value;
    const minimum = -(1n << 63n), maximum = (1n << 63n) - 1n;
    if (!pair || typeof pair.num !== "bigint" || typeof pair.den !== "bigint"
        || pair.num < minimum || pair.num > maximum
        || pair.den < minimum || pair.den > maximum || pair.den === 0n) {
      throw badCall("ratio", "requires signed 64-bit bigint parts and a nonzero denominator");
    }
    // Reduce before conversion so an integral fraction cannot hide an inexact integer.
    let a = pair.num < 0n ? -pair.num : pair.num;
    let b = pair.den < 0n ? -pair.den : pair.den;
    while (b !== 0n) { const remainder = a % b; a = b; b = remainder; }
    const num = pair.num / a, den = pair.den / a;
    if ((den === 1n || den === -1n) && BigInt(Number(num)) !== num) {
      throw badCall("ratio", "integer is not exactly representable in f64");
    }
    return Number(num) / Number(den);
  }
  const f64 = functions(exports.rm_finite_wasm_call, exports.rm_finite_wasm_call_u,
    exports.rm_finite_wasm_call_dated, exports.rm_finite_wasm_call_whole);
  const f32 = functions(exports.rm_finite_wasm_call_f32, exports.rm_finite_wasm_call_f32_u,
    exports.rm_finite_wasm_call_dated_f32, exports.rm_finite_wasm_call_whole_f32);
  /** @type {[string, string, number[]][]} */
  const forms = [
  [
    "fundamentalMatrix",
    "F32",
    []
  ],
  [
    "expectedSteps",
    "F32",
    []
  ],
  [
    "absorptionProbabilities",
    "F32",
    []
  ],
  [
    "schedule",
    "F32",
    []
  ],
  [
    "balanceAfter",
    "F32",
    [
      0,
      2
    ]
  ],
  [
    "balanceAfter",
    "Ratio",
    [
      0,
      2
    ]
  ],
  [
    "balanceAfter",
    "I64",
    [
      0,
      2
    ]
  ],
  [
    "totalInterest",
    "F32",
    [
      0,
      2
    ]
  ],
  [
    "totalInterest",
    "Ratio",
    [
      0,
      2
    ]
  ],
  [
    "totalInterest",
    "I64",
    [
      0,
      2
    ]
  ],
  [
    "totalPaid",
    "F32",
    [
      0,
      2
    ]
  ],
  [
    "totalPaid",
    "Ratio",
    [
      0,
      2
    ]
  ],
  [
    "totalPaid",
    "I64",
    [
      0,
      2
    ]
  ],
  [
    "annuityPv",
    "F32",
    [
      0,
      1,
      2
    ]
  ],
  [
    "annuityPv",
    "Ratio",
    [
      0,
      1,
      2
    ]
  ],
  [
    "annuityPv",
    "I64",
    [
      0,
      1,
      2
    ]
  ],
  [
    "annuityFv",
    "F32",
    [
      0,
      1,
      2
    ]
  ],
  [
    "annuityFv",
    "Ratio",
    [
      0,
      1,
      2
    ]
  ],
  [
    "annuityFv",
    "I64",
    [
      0,
      1,
      2
    ]
  ],
  [
    "growingAnnuityPv",
    "F32",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "growingAnnuityPv",
    "Ratio",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "growingAnnuityPv",
    "I64",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "perpetuity",
    "F32",
    [
      0,
      1
    ]
  ],
  [
    "perpetuity",
    "Ratio",
    [
      0,
      1
    ]
  ],
  [
    "perpetuity",
    "I64",
    [
      0,
      1
    ]
  ],
  [
    "growingPerpetuity",
    "F32",
    [
      0,
      1,
      2
    ]
  ],
  [
    "growingPerpetuity",
    "Ratio",
    [
      0,
      1,
      2
    ]
  ],
  [
    "growingPerpetuity",
    "I64",
    [
      0,
      1,
      2
    ]
  ],
  [
    "sinkingFundPayment",
    "F32",
    [
      0,
      1,
      2
    ]
  ],
  [
    "sinkingFundPayment",
    "Ratio",
    [
      0,
      1,
      2
    ]
  ],
  [
    "sinkingFundPayment",
    "I64",
    [
      0,
      1,
      2
    ]
  ],
  [
    "bondPrice",
    "F32",
    []
  ],
  [
    "bondYield",
    "F32",
    []
  ],
  [
    "bondDuration",
    "F32",
    []
  ],
  [
    "zeroCouponPrice",
    "F32",
    [
      0,
      1,
      3
    ]
  ],
  [
    "zeroCouponPrice",
    "Ratio",
    [
      0,
      1,
      3
    ]
  ],
  [
    "zeroCouponPrice",
    "I64",
    [
      0,
      1,
      3
    ]
  ],
  [
    "zeroCouponYield",
    "F32",
    [
      0,
      1,
      3
    ]
  ],
  [
    "zeroCouponYield",
    "Ratio",
    [
      0,
      1,
      3
    ]
  ],
  [
    "zeroCouponYield",
    "I64",
    [
      0,
      1,
      3
    ]
  ],
  [
    "npv",
    "F32",
    []
  ],
  [
    "irr",
    "F32",
    []
  ],
  [
    "mirr",
    "F32",
    []
  ],
  [
    "npvDated",
    "F32",
    []
  ],
  [
    "xnpvWith",
    "F32",
    []
  ],
  [
    "xnpv",
    "F32",
    []
  ],
  [
    "irrDated",
    "F32",
    []
  ],
  [
    "xirr",
    "F32",
    []
  ],
  [
    "xirrAll",
    "F32",
    []
  ],
  [
    "dayCountFactor",
    "F32",
    []
  ],
  [
    "straightLine",
    "F32",
    [
      0,
      1
    ]
  ],
  [
    "straightLine",
    "Ratio",
    [
      0,
      1
    ]
  ],
  [
    "straightLine",
    "I64",
    [
      0,
      1
    ]
  ],
  [
    "decliningBalance",
    "F32",
    [
      0,
      1
    ]
  ],
  [
    "decliningBalance",
    "Ratio",
    [
      0,
      1
    ]
  ],
  [
    "decliningBalance",
    "I64",
    [
      0,
      1
    ]
  ],
  [
    "doubleDecliningBalance",
    "F32",
    [
      0,
      1
    ]
  ],
  [
    "doubleDecliningBalance",
    "Ratio",
    [
      0,
      1
    ]
  ],
  [
    "doubleDecliningBalance",
    "I64",
    [
      0,
      1
    ]
  ],
  [
    "sumOfYearsDigits",
    "F32",
    [
      0,
      1
    ]
  ],
  [
    "sumOfYearsDigits",
    "Ratio",
    [
      0,
      1
    ]
  ],
  [
    "sumOfYearsDigits",
    "I64",
    [
      0,
      1
    ]
  ],
  [
    "simpleInterest",
    "F32",
    [
      0,
      1,
      2
    ]
  ],
  [
    "simpleInterest",
    "Ratio",
    [
      0,
      1,
      2
    ]
  ],
  [
    "simpleInterest",
    "I64",
    [
      0,
      1,
      2
    ]
  ],
  [
    "compoundAmount",
    "F32",
    [
      0,
      1,
      3
    ]
  ],
  [
    "compoundAmount",
    "Ratio",
    [
      0,
      1,
      3
    ]
  ],
  [
    "compoundAmount",
    "I64",
    [
      0,
      1,
      3
    ]
  ],
  [
    "continuousAmount",
    "F32",
    [
      0,
      1,
      2
    ]
  ],
  [
    "continuousAmount",
    "Ratio",
    [
      0,
      1,
      2
    ]
  ],
  [
    "continuousAmount",
    "I64",
    [
      0,
      1,
      2
    ]
  ],
  [
    "effectiveRate",
    "F32",
    [
      0
    ]
  ],
  [
    "effectiveRate",
    "Ratio",
    [
      0
    ]
  ],
  [
    "effectiveRate",
    "I64",
    [
      0
    ]
  ],
  [
    "nominalRate",
    "F32",
    [
      0
    ]
  ],
  [
    "nominalRate",
    "Ratio",
    [
      0
    ]
  ],
  [
    "nominalRate",
    "I64",
    [
      0
    ]
  ],
  [
    "timeToMultiple",
    "F32",
    [
      0,
      1
    ]
  ],
  [
    "timeToMultiple",
    "Ratio",
    [
      0,
      1
    ]
  ],
  [
    "timeToMultiple",
    "I64",
    [
      0,
      1
    ]
  ],
  [
    "determinant",
    "F32",
    []
  ],
  [
    "solve",
    "F32",
    []
  ],
  [
    "inverse",
    "F32",
    []
  ],
  [
    "isRowStochastic",
    "F32",
    []
  ],
  [
    "distributionAfter",
    "F32",
    []
  ],
  [
    "stationaryDistribution",
    "F32",
    []
  ],
  [
    "add",
    "F32",
    []
  ],
  [
    "multiply",
    "F32",
    []
  ],
  [
    "power",
    "F32",
    []
  ],
  [
    "ipmt",
    "F32",
    [
      0,
      2,
      3,
      4
    ]
  ],
  [
    "ipmt",
    "Ratio",
    [
      0,
      2,
      3,
      4
    ]
  ],
  [
    "ipmt",
    "I64",
    [
      0,
      2,
      3,
      4
    ]
  ],
  [
    "ppmt",
    "F32",
    [
      0,
      2,
      3,
      4
    ]
  ],
  [
    "ppmt",
    "Ratio",
    [
      0,
      2,
      3,
      4
    ]
  ],
  [
    "ppmt",
    "I64",
    [
      0,
      2,
      3,
      4
    ]
  ],
  [
    "nper",
    "F32",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "nper",
    "Ratio",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "nper",
    "I64",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "rate",
    "F32",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "rate",
    "Ratio",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "rate",
    "I64",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "fv",
    "F32",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "fv",
    "Ratio",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "fv",
    "I64",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "pv",
    "F32",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "pv",
    "Ratio",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "pv",
    "I64",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "pmt",
    "F32",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "pmt",
    "Ratio",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "pmt",
    "I64",
    [
      0,
      1,
      2,
      3
    ]
  ],
  [
    "loanSummary",
    "F32",
    []
  ],
  [
    "loanCompare",
    "F32",
    []
  ],
  [
    "extraPaymentEffect",
    "F32",
    []
  ],
  [
    "savingsGoal",
    "F32",
    []
  ]
];
  for (const [member, suffix, positions] of forms) {
    const plain = suffix === "F32" ? f32[member] : f64[member];
    const form = (/** @type {any[]} */ ...args) => {
      const converted = args.slice();
      for (const i of positions) {
        if (suffix === "F32") {
          if (typeof args[i] !== "number") throw badCall(member, "requires number inputs");
          converted[i] = Math.fround(args[i]);
        } else {
          if (suffix === "I64" && typeof args[i] !== "bigint") {
            throw badCall(member, "requires bigint inputs");
          }
          converted[i] = ratioNumber(args[i]);
        }
      }
      return plain(...converted);
    };
    f64[member + suffix] = form;
    f32[member + suffix] = form;
  }
// @generated number forms end
  return { version, exports, functionNames,
    f64, f32 };
}
