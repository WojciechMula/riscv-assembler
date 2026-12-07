"use strict";
// Interprets the intermediate model of the assembler (see `ir.rs`).
//
// The functions of `sail_functions.rs`, which are written by hand in Rust, are
// repeated here.

const MODEL = JSON.parse(document.getElementById("model").textContent);

const ENCODERS = new Map(MODEL.encoders.map((e) => [e.name, e]));
const ENUM_ENCODERS = new Map(
  MODEL.enums.filter((e) => e.encoder).map((e) => [e.encoder, new Map(e.items.map(([label, bits]) => [label, bits.val]))]),
);
const CSR_NAMES = new Map(Object.entries(MODEL.csrs.names));
const EXTENSIONS = MODEL.extensions.extensions.map(([label, name], i) => ({
  label,
  name,
  enabled: MODEL.extensions.rules[i],
  supported: MODEL.extensions.support_rules[i],
}));
const EXTENSION = new Map(EXTENSIONS.map((e) => [e.label, e]));

class AsmError extends Error {}

/// Serde writes `Variant` or `{"Variant": data}`.
function variantOf(value) {
  if (typeof value === "string") return [value, null];
  const tag = Object.keys(value)[0];
  return [tag, value[tag]];
}

// --- registers ---------------------------------------------------------------

const GPR = ("zero ra sp gp tp t0 t1 t2 s0 s1 a0 a1 a2 a3 a4 a5 a6 a7 s2 s3 s4 s5 s6 s7 s8 s9 s10 s11 t3 t4 t5 t6").split(" ");
const FPR = ("ft0 ft1 ft2 ft3 ft4 ft5 ft6 ft7 fs0 fs1 fa0 fa1 fa2 fa3 fa4 fa5 fa6 fa7 fs2 fs3 fs4 fs5 fs6 fs7 fs8 fs9 fs10 fs11 ft8 ft9 ft10 ft11").split(" ");
const REGISTER_CONSTANTS = { zreg: 0, x0: 0, x1: 1, ra: 1, sp: 2, t0: 5 };

const range = (from, to) => Array.from({ length: to - from + 1 }, (_, i) => from + i);
const registers = (numbers, name, abi) =>
  numbers.map((n) => ({ value: n, text: abi ? abi[n] : name + n, label: abi ? `${abi[n]} (${name}${n})` : name + n }));

const ROUNDING_MODES = ["rne", "rtz", "rdn", "rup", "rmm", "dyn"];

/// Choices of operands read by the hand-written parsers.
const CHOICES = {
  reg_name: registers(range(0, 31), "x", GPR),
  creg_name: registers(range(8, 15), "x", GPR),
  freg_name: registers(range(0, 31), "f", FPR),
  cfreg_name: registers(range(8, 15), "f", FPR),
  freg_or_reg_name: [...registers(range(0, 31), "f", FPR), ...registers(range(0, 31), "x", GPR)],
  vreg_name: registers(range(0, 31), "v"),
  frm_mnemonic: ROUNDING_MODES.map((m) => ({ value: "RM_" + m.toUpperCase(), text: m, label: m })),
  fence_bits: range(0, 15).map((bits) => {
    const text = [..."iorw"].filter((_, i) => bits & (8 >> i)).join("") || "0";
    return { value: bits, text, label: text };
  }),
  // includes the comma
  maybe_vmask: [
    { value: 1, text: "", label: "unmasked" },
    { value: 0, text: ", v0.t", label: "masked by v0.t" },
  ],
};

const VTYPE = {
  sew: [["e8", 0], ["e16", 1], ["e32", 2], ["e64", 3]],
  lmul: [["mf8", 5], ["mf4", 6], ["mf2", 7], ["m1", 0], ["m2", 1], ["m4", 2], ["m8", 3]],
  tail: [["tu", 0], ["ta", 1]],
  mask: [["mu", 0], ["ma", 1]],
};

// --- encoding functions ------------------------------------------------------

function lookup(table, key, name) {
  if (!(key in table)) throw new AsmError(`${name}: unsupported value ${key}`);
  return table[key];
}

const BUILTIN_ENCODERS = {
  encdec_reg: (r) => r,
  encdec_vreg: (r) => r,
  encdec_freg: (r) => r,
  // x8..x15 and f8..f15 are encoded in 3 bits
  encdec_creg: (r) => r & 7,
  encdec_cfreg: (r) => r & 7,
  bool_bit: (flag) => (flag ? 1 : 0),
  width_enc: (w) => lookup({ 1: 0, 2: 1, 4: 2, 8: 3 }, w, "width_enc"),
  width_enc_wide: (w) => lookup({ 1: 0, 2: 1, 4: 2, 8: 3, 16: 4 }, w, "width_enc_wide"),
  encdec_nfields: (n) => n - 1,
  encdec_nfields_pow2: (n) => lookup({ 1: 0, 2: 1, 4: 3, 8: 7 }, n, "encdec_nfields_pow2"),
  encdec_nreg: (n) => lookup({ 1: 0, 2: 1, 4: 3, 8: 7 }, n, "encdec_nreg"),
  encdec_mul_op: (op) =>
    lookup(
      { "Low,Signed,Signed": 0, "High,Signed,Signed": 1, "High,Signed,Unsigned": 2, "High,Unsigned,Unsigned": 3 },
      [op.result_part, op.signed_rs1, op.signed_rs2].join(),
      "encdec_mul_op",
    ),
};

function encodingFunction(name, args) {
  const table = ENUM_ENCODERS.get(name);
  if (table) {
    if (!table.has(args[0])) throw new AsmError(`${name}: unsupported value ${args[0]}`);
    return table.get(args[0]);
  }
  if (!(name in BUILTIN_ENCODERS)) throw new AsmError(`unknown encoding function ${name}`);
  return BUILTIN_ENCODERS[name](...args);
}

// --- context -----------------------------------------------------------------

function evalRule(ctx, rule) {
  const [tag, data] = variantOf(rule);
  switch (tag) {
    case "Const": return data;
    case "Supported": return isSupported(ctx, data);
    case "Enabled": return isEnabled(ctx, data);
    case "Xlen": return ctx.xlen === data;
    case "And": return data.every((r) => evalRule(ctx, r));
    case "Or": return data.some((r) => evalRule(ctx, r));
    case "Not": return !evalRule(ctx, data);
  }
  throw new AsmError(`unknown rule ${tag}`);
}

function isSupported(ctx, label) {
  const rule = EXTENSION.get(label).supported;
  return ctx.extensions.has(label) && (rule === null || evalRule(ctx, rule));
}

function isEnabled(ctx, label) {
  const rule = EXTENSION.get(label).enabled;
  return rule === null || evalRule(ctx, rule);
}

/// All extensions which are possible in the mode.
function defaultContext(xlen) {
  const ctx = { xlen, extensions: new Set(EXTENSIONS.map((e) => e.label)) };
  const inconsistent = EXTENSIONS.filter((e) => !isSupported(ctx, e.label));
  for (const e of inconsistent) ctx.extensions.delete(e.label);
  return ctx;
}

// --- values and conditions ---------------------------------------------------

function constantValue(constant) {
  const [tag, data] = variantOf(constant);
  switch (tag) {
    case "Bits": return data.val;
    case "Bool":
    case "Int": return data;
    case "Label": return data.label;
    case "Struct": return Object.fromEntries(data.fields.map(([name, c]) => [name, constantValue(c)]));
    case "Name": return lookup(REGISTER_CONSTANTS, data, "register");
  }
  throw new AsmError(`unknown constant ${tag}`);
}

function evalExpr(ctx, env, expr) {
  const [tag, data] = variantOf(expr);
  switch (tag) {
    case "AnyEnabled": return data.some((e) => isEnabled(ctx, e));
    case "Supported": return isSupported(ctx, data);
    case "Mode": return ctx.xlen === data;
    case "Compare": {
      const lhs = read(env, data.variable);
      const [kind, value] = variantOf(data.rhs);
      const rhs = kind === "Constant" ? constantValue(value) : kind === "Int" ? value : (value * ctx.xlen) / 8;
      return { Eq: lhs === rhs, Ne: lhs !== rhs, Lt: lhs < rhs, Le: lhs <= rhs, Gt: lhs > rhs, Ge: lhs >= rhs }[data.op];
    }
    case "BitTest": return ((read(env, data.variable) >>> data.bit) & 1) === data.value;
    case "Flag": return read(env, data);
    case "Never": return false;
    case "Not": return !evalExpr(ctx, env, data);
    case "All": return data.every((e) => evalExpr(ctx, env, e));
    case "Any": return data.some((e) => evalExpr(ctx, env, e));
  }
  throw new AsmError(`unknown expression ${tag}`);
}

/// The value of a variable which has to be bound.
function read(env, name) {
  if (!env.has(name)) throw new Error(`unbound variable ${name}`);
  return env.get(name);
}

function check(ctx, env, guards) {
  for (const guard of guards) {
    if (!evalExpr(ctx, env, guard.expr)) throw new AsmError(guard.message);
  }
}

// --- operands ----------------------------------------------------------------

const truncate = (value, width) => ((value % 2 ** width) + 2 ** width) % 2 ** width;
const subword = (value, lo, width) => truncate(Math.floor(value / 2 ** lo), width);
const binary = (value, width) => value.toString(2).padStart(width, "0");

function split(env, value, pieces) {
  for (const piece of pieces) {
    const [tag, data] = variantOf(piece);
    if (tag === "Variable") {
      env.set(data.name, subword(value, data.lo, data.width));
      continue;
    }

    const { val, bit_width: width } = data.bits;
    const actual = subword(value, data.lo, width);
    if (actual !== val) {
      const where = width > 1 ? `bits [${data.lo + width - 1}:${data.lo}] have` : `bit #${data.lo} has`;
      const details = `${where} to be 0b${binary(val, width)}, got 0b${binary(actual, width)}`;
      throw new AsmError(data.lo === 0 && val === 0 ? `immediate must be a multiple of ${2 ** width} (${details})` : details);
    }
  }
}

/// The allowed values of a numeric operand.
function limits(kind) {
  const [tag, data] = variantOf(kind);
  const w = data?.width;
  switch (tag) {
    case "Signed":
    case "OptionalSigned":
    case "Label": return [-(2 ** (w - 1)), 2 ** (w - 1) - 1];
    case "Unsigned":
    case "OptionalUnsigned": return [0, 2 ** w - 1];
    case "SignedOrUnsigned": return [-(2 ** (w - 1)), 2 ** w - 1];
    case "Imm5Plus1": return [-15, 16];
  }
  return null;
}

/// The operands the user can change, in the order of writing. `splits` list
/// pieces the value is divided into.
function controls(variant) {
  const result = [];
  for (const step of variant.steps) {
    const [tag, operand] = variantOf(step);
    if (tag !== "Operand") continue;

    const [kind, data] = variantOf(operand.kind);
    const [splitTag, parts] = operand.split ? variantOf(operand.split) : [null, null];
    let names = [operand.binding];
    if (splitTag === "Bits") names = parts.map((p) => p.Variable?.name).filter(Boolean).reverse();
    if (splitTag === "Fields") names = parts.map(([name]) => name).reverse();
    if (operand.typ && splitTag === "Bits") names = [operand.binding, ...names];
    const name = operand.binding === "tmp" ? names.join(", ") : operand.binding;

    const base = { name, names: [...new Set([operand.binding, ...names])], operand };
    if (kind === "Named" && data.parser === "vtype_assembly") {
      result.push({ ...base, type: "vtype" });
    } else if (kind === "Named") {
      if (!(data.parser in CHOICES)) throw new AsmError(`unknown parser ${data.parser}`);
      result.push({ ...base, type: "choice", choices: CHOICES[data.parser] });
    } else if (kind === "Csr") {
      result.push({ ...base, type: "csr" });
    } else {
      const [min, max] = limits(operand.kind);
      result.push({ ...base, type: "number", min, max, kind });
    }
  }
  return result;
}

function initialValue(control) {
  switch (control.type) {
    case "vtype": return { sew: 2, lmul: 0, tail: 1, mask: 1 };
    case "csr": return "mstatus";
    case "choice": {
      // different registers are easier to tell apart in the bits
      const preferred = { rd: 10, rdc: 10, rs1: 11, rsc1: 11, rs2: 12, rsc2: 12, rs3: 13, vd: 1, vs1: 2, vs2: 3, vs3: 1, pred: 15, succ: 15 }[control.name];
      return control.choices.some((c) => c.value === preferred) ? preferred : control.choices[0].value;
    }
    case "number": return control.kind === "OptionalUnsigned" ? "0" : "1";
  }
}

/// Operands which can be assembled, if some are found quickly. The numbers have
/// to be aligned and some registers have restrictions.
function initialInputs(ctx, mnemonic, variant) {
  const list = controls(variant);
  const defaults = list.map(initialValue);
  const works = (inputs) => assembleVariant(ctx, mnemonic, variant, inputs).error === null;
  const numbers = [null, 2, 4, 8, 16, 64, 0, 4096];
  // these registers satisfy most of the restrictions
  const choices = [null, 8, 2, 1, 0];
  // if nothing can be assembled, then at least the operands should be valid
  let fallback = null;

  for (const choice of choices) {
    for (const number of numbers) {
      const inputs = list.map((control, i) => {
        if (control.type === "number" && number !== null) return String(number);
        if (control.type === "choice" && choice !== null && control.choices.some((c) => c.value === choice)) {
          // only the vector registers need all to be changed
          if (choice !== 8 || control.name.startsWith("v")) return choice;
        }
        return defaults[i];
      });
      if (works(inputs)) return inputs;
      if (fallback === null && parseOperands(mnemonic.name, variant, inputs, new Map()).error === null) fallback = inputs;
    }
  }
  return fallback ?? defaults;
}

/// The step of an immediate whose low bits are fixed, e.g. 4.
function stride(variant, control) {
  const encoder = ENCODERS.get(variant.encoder);
  const fixed = [control.operand.split?.Bits];
  variant.args.forEach((arg, i) => {
    if (control.names.includes(arg.Var)) {
      fixed.push(encoder.splits.find(([param]) => param === encoder.params[i][0])?.[1]);
    }
  });
  const low = fixed.map((pieces) => pieces?.[0]?.Constant).find((c) => c && c.lo === 0 && c.bits.val === 0);
  return low ? 2 ** low.bits.bit_width : 1;
}

function parseNumber(text) {
  // as in `parse_u64`, a leading zero means an octal number
  const match = /^([+-]?)(0[xX][0-9a-fA-F]+|0[bB][01]+|0[0-7]*|[1-9][0-9]*)$/.exec(text.trim());
  if (!match) throw new AsmError(`'${text}': expected a number`);
  const digits = match[2];
  const magnitude = /^0[0-7]+$/.test(digits) ? parseInt(digits, 8) : Number(digits);
  return match[1] === "-" ? -magnitude : magnitude;
}

/// Returns the written form of an operand and the value which is parsed from it.
function operandValue(control, input) {
  switch (control.type) {
    case "choice": {
      const choice = control.choices.find((c) => c.value === input) ?? control.choices[0];
      return [choice.text, choice.value];
    }
    case "vtype": {
      const text = Object.keys(VTYPE).map((field) => VTYPE[field].find(([, v]) => v === input[field])[0]).join(", ");
      return [text, (input.mask << 7) | (input.tail << 6) | (input.sew << 3) | input.lmul];
    }
    case "csr": {
      const text = input.trim();
      if (CSR_NAMES.has(text)) return [text, CSR_NAMES.get(text)];
      const number = parseNumber(text);
      if (number < 0 || number > 4095) throw new AsmError(`${control.name}: ${number} is outside the range 0..4095`);
      return [text, number];
    }
    case "number": {
      const number = parseNumber(input);
      if (number < control.min || number > control.max) {
        throw new AsmError(`${control.name}: ${number} is outside the range ${control.min}..${control.max}`);
      }
      const text = control.kind === "OptionalUnsigned" && number === 0 ? "" : input.trim();
      if (control.kind === "Imm5Plus1") return [text, truncate(number - 1, 5)];
      return [text, truncate(number, control.operand.kind[control.kind].width)];
    }
  }
}

/// Writes the instruction and binds the operands. `inputs` has one entry per
/// control.
function parseOperands(mnemonic, variant, inputs, env) {
  const list = controls(variant);
  let text = "";
  let index = 0;
  let error = null;

  for (const step of variant.steps) {
    const [tag, data] = variantOf(step);
    if (tag === "Comma") text += ", ";
    else if (tag === "Whitespace") text += " ";
    else if (tag === "Literal") text += data;
    else if (tag === "Zero") text += "0";
    else if (tag === "StackPointer") text += "sp";
    else {
      const control = list[index];
      const input = inputs[index];
      index++;
      try {
        const [written, value] = operandValue(control, input);
        text += written;
        if (data.typ) env.set(data.binding, value);
        if (data.split?.Bits) split(env, value, data.split.Bits);
        if (data.split?.Fields) {
          let shift = 0;
          for (const [name, width] of data.split.Fields) {
            env.set(name, subword(value, shift, width));
            shift += width;
          }
        }
      } catch (e) {
        if (!(e instanceof AsmError)) throw e;
        text += typeof input === "string" ? input : "?";
        error ??= e.message;
      }
    }
  }

  const operands = text.replace(/\s+/g, " ").trim();
  return { text: operands ? `${mnemonic} ${operands}` : mnemonic, error };
}

// --- encoding ----------------------------------------------------------------

function selectWord(ctx, env, body) {
  const [tag, data] = variantOf(body);
  switch (tag) {
    case "Single":
      check(ctx, env, data.guards);
      return data.word;
    case "Verbatim":
      check(ctx, env, data.guards);
      return [{ lo: 0, width: data.width, source: { Variable: data.variable } }];
    case "Switch": {
      for (const c of data.cases) {
        const matches = c.patterns.every((p, i) => p === null || sameValue(read(env, data.selectors[i].param), constantValue(p)));
        if (!matches) continue;
        check(ctx, env, c.guards);
        return c.word;
      }
      throw new AsmError("invalid encoding");
    }
    case "FirstMet": {
      const found = data.cases.find((c) => evalExpr(ctx, env, c.when.expr));
      if (!found) throw new AsmError(data.message);
      check(ctx, env, found.guards);
      return found.word;
    }
  }
  throw new AsmError(`unknown body ${tag}`);
}

const sameValue = (a, b) => (typeof a === "object" ? JSON.stringify(a) === JSON.stringify(b) : a === b);

/// The word and its fields. Each field names the operand it comes from.
function encode(ctx, variant, env) {
  check(ctx, env, variant.guards);

  const encoder = ENCODERS.get(variant.encoder);
  const local = new Map();
  const origin = new Map();
  variant.args.forEach((arg, i) => {
    const [name] = encoder.params[i];
    const [tag, data] = variantOf(arg);
    if (tag === "Var") {
      const constant = variant.constants.find(([n]) => n === data);
      local.set(name, constant ? constantValue(constant[1]) : read(env, data));
      origin.set(name, { name: data, fixed: Boolean(constant) });
    } else {
      local.set(name, tag === "Constant" ? constantValue(data) : tag === "Truncated" ? data.val : data.code);
      origin.set(name, { name, fixed: true });
    }
  });

  for (const [param, pieces] of encoder.splits) {
    split(local, read(local, param), pieces);
    for (const piece of pieces) {
      if (piece.Variable) origin.set(piece.Variable.name, origin.get(param));
    }
  }

  let word = 0;
  const fields = selectWord(ctx, local, encoder.body).map(({ lo, width, source }) => {
    const [tag, data] = variantOf(source);
    let value;
    let variable = null;
    let bits = "";
    switch (tag) {
      case "Constant":
        value = data.val;
        break;
      case "Function":
        variable = data.args[0];
        value = encodingFunction(data.function, data.args.map((a) => read(local, a)));
        break;
      case "Slice":
        variable = data.variable;
        value = subword(read(local, variable), data.from, width);
        bits = width > 1 ? `[${data.from + width - 1}:${data.from}]` : `[${data.from}]`;
        break;
      default:
        variable = data;
        value = read(local, variable);
    }
    word = (word | (value << lo)) >>> 0;
    const from = variable === null ? null : (origin.get(variable) ?? { name: variable, fixed: false });
    return { lo, width, value, operand: from && !from.fixed ? from.name : null, label: from ? from.name + bits : "" };
  });

  const length = fields.reduce((sum, f) => sum + f.width, 0);
  return { word, fields, length };
}

// --- summary of a variant ----------------------------------------------------

const GENERIC_NAMES = {
  reg_name: "gpr",
  creg_name: "gpr",
  freg_name: "fpr",
  cfreg_name: "fpr",
  freg_or_reg_name: "fpr|gpr",
  vreg_name: "vpr",
  frm_mnemonic: "rm",
  fence_bits: "iorw",
  vtype_assembly: "vtype",
};

/// The operands with their kinds instead of names, e.g. `gpr, gpr, imm`.
function genericOperands(variant) {
  let text = "";
  for (const step of variant.steps) {
    const [tag, data] = variantOf(step);
    if (tag === "Comma") text += ", ";
    else if (tag === "Whitespace") text += " ";
    else if (tag === "Literal") text += data;
    else if (tag === "Zero") text += "0";
    else if (tag === "StackPointer") text += "sp";
    else {
      const [kind, details] = variantOf(data.kind);
      if (details?.parser === "maybe_vmask") text += "{, v0.t}";
      else if (kind === "Named") text += GENERIC_NAMES[details.parser] ?? details.parser;
      else text += kind === "Csr" ? "csr" : kind === "Label" ? "label" : "imm";
    }
  }
  return text.replace(/\s+/g, " ").trim();
}

/// The bits of one encoding case: "0" or "1" if they don't depend on the
/// operands, otherwise "x".
function caseBits(local, word) {
  const length = word.reduce((sum, f) => sum + f.width, 0);
  const bits = Array(length).fill("x");
  for (const { lo, width, source } of word) {
    const [tag, data] = variantOf(source);
    let value = null;
    if (tag === "Constant") value = data.val;
    else if (tag === "Function" && data.args.every((a) => local.has(a))) {
      value = encodingFunction(data.function, data.args.map((a) => local.get(a)));
    } else if (tag === "Slice" && local.has(data.variable)) value = subword(local.get(data.variable), data.from, width);
    else if ((tag === "Variable" || tag === "Raw") && local.has(data)) value = local.get(data);
    if (value === null) continue;
    [...binary(value, width)].forEach((bit, i) => (bits[length - lo - width + i] = bit));
  }
  return bits;
}

/// The fixed bits of a variant. A bit which differs between the cases it can
/// use, e.g. the ones of RV32 and RV64, is not fixed.
function fixedBits(variant) {
  const encoder = ENCODERS.get(variant.encoder);

  // the parameters which don't depend on the operands
  const local = new Map();
  variant.args.forEach((arg, i) => {
    const [name] = encoder.params[i];
    const [tag, data] = variantOf(arg);
    if (tag === "Var") {
      const constant = variant.constants.find(([n]) => n === data);
      if (constant) local.set(name, constantValue(constant[1]));
    } else {
      local.set(name, tag === "Constant" ? constantValue(data) : tag === "Truncated" ? data.val : data.code);
    }
  });
  for (const [param, pieces] of encoder.splits) {
    if (!local.has(param)) continue;
    for (const piece of pieces) {
      if (piece.Variable) local.set(piece.Variable.name, subword(local.get(param), piece.Variable.lo, piece.Variable.width));
    }
  }

  const [tag, data] = variantOf(encoder.body);
  let words;
  if (tag === "Single") words = [data.word];
  else if (tag === "Verbatim") words = [[{ lo: 0, width: data.width, source: { Variable: data.variable } }]];
  else if (tag === "FirstMet") words = data.cases.map((c) => c.word);
  else {
    const possible = (p, i) => p === null || !local.has(data.selectors[i].param) || sameValue(local.get(data.selectors[i].param), constantValue(p));
    const reachable = data.cases.filter((c) => c.patterns.every(possible));
    // some instructions, which are never available, match no case
    words = (reachable.length ? reachable : data.cases).map((c) => c.word);
  }

  const [first, ...others] = words.map((word) => caseBits(local, word));
  return first.map((bit, i) => (others.every((other) => other[i] === bit) ? bit : "x")).join("");
}

function assembleVariant(ctx, mnemonic, variant, inputs) {
  const env = new Map(variant.constants.map(([name, c]) => [name, constantValue(c)]));
  const { text, error } = parseOperands(mnemonic.name, variant, inputs, env);
  if (error !== null) return { text, error };

  try {
    return { text, error: null, ...encode(ctx, variant, env) };
  } catch (e) {
    if (!(e instanceof AsmError)) throw e;
    return { text, error: e.message };
  }
}
