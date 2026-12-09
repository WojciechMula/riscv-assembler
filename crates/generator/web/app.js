"use strict";
// The user interface.

const $ = (id) => document.getElementById(id);

/// Creates an element; the strings are added as text.
function el(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attributes)) {
    if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
    else if (value !== false && value !== null) node.setAttribute(key, value === true ? "" : value);
  }
  node.append(...children);
  return node;
}

const hex = (word, length) => "0x" + word.toString(16).padStart(length / 4, "0");

const state = {
  ctx: defaultContext(64),
  mnemonic: null,
  variant: 0,
  /// The syntax to show after the next change of the instruction
  wanted: 0,
  inputs: [],
};

// --- colours of the extensions -----------------------------------------------

// Only the extensions which some instruction is assigned to have a colour.
// Following hues differ by the golden angle, so neighbours are easy to tell apart.
const HUES = new Map(
  EXTENSIONS.filter((e) => MODEL.mnemonics.some((m) => m.extension === e.label)).map((e, i) => [e.label, Math.round(i * 137.508) % 360]),
);

/// Attributes of an element marked with the colour of the extension.
function coloured(label, classes = "") {
  if (label === null) return { class: classes || null };
  return { class: `${classes} extension`.trim(), style: `--hue: ${HUES.get(label)}`, title: `extension ${EXTENSION.get(label).name}` };
}

// --- searching ---------------------------------------------------------------

/// The words of a search box, separated with spaces.
const searchWords = (id) => $(id).value.toLowerCase().split(/\s+/).filter(Boolean);

/// Whether the text contains all the words, in any order.
const matches = (text, words) => words.every((word) => text.toLowerCase().includes(word));

/// The bits of a word such as `0x3x` or `0b01x`, where `x` stands for "don't
/// care" (a whole digit in hex). `_` groups the digits and is ignored. Returns
/// `null` if the word is not a number.
function bitPattern(text) {
  // only after the prefix, `_0x1` is not a number
  const word = text.slice(0, 2) + text.slice(2).replaceAll("_", "");
  if (/^0b[01x]*$/.test(word)) return word.slice(2);
  if (!/^0x[0-9a-fx]*$/.test(word)) return null;
  return [...word.slice(2)].map((digit) => (digit === "x" ? "xxxx" : parseInt(digit, 16).toString(2).padStart(4, "0"))).join("");
}

/// Whether a number matching the pattern may be the encoding. Only the fixed
/// bits of the encoding are compared. Both are aligned to bit 0, and the bits of
/// the pattern above the encoding have to be zero.
function matchesEncoding(encoding, pattern) {
  return [...pattern].reverse().every((bit, i) => {
    const fixed = i < encoding.length ? encoding[encoding.length - 1 - i] : "0";
    return bit === "x" || fixed === "x" || bit === fixed;
  });
}

// --- the list of instructions ------------------------------------------------

const MNEMONICS = new Map(MODEL.mnemonics.map((m) => [m.name, m]));

/// One row of the table per syntax; computed once.
const ROWS = MODEL.mnemonics.flatMap((mnemonic) =>
  mnemonic.variants.map((variant, index) => {
    const bits = fixedBits(variant);
    return {
      mnemonic,
      variant,
      index,
      mode: variant.modes.length === 2 ? "" : variant.modes.length ? `RV${variant.modes[0]}` : "none",
      compressed: bits.length === 16 ? "C" : "",
      extension: mnemonic.extension === null ? "" : EXTENSION.get(mnemonic.extension).name,
      operands: genericOperands(variant),
      encoding: bits,
      bits: bits.replace(/(?=(.{4})+$)(?!^)/g, " "),
    };
  }),
);

/// Whether the syntax can be assembled.
function available({ mnemonic, variant }) {
  return assembleVariant(state.ctx, mnemonic, variant, initialInputs(state.ctx, mnemonic, variant)).error === null;
}

function isCurrent(row) {
  return row.mnemonic === state.mnemonic && row.index === state.variant;
}

function openRow(row) {
  if (row.mnemonic === state.mnemonic) {
    selectVariant(row.index);
  } else {
    state.wanted = row.index;
    location.hash = row.mnemonic.name;
  }
}

/// The bits with the variable ones dimmed.
function renderBits(bits) {
  // splitting with a captured group puts the runs of "x" at odd positions
  return bits.split(/(x+)/).map((part, i) => (i % 2 ? el("span", { class: "variable" }, part) : part));
}

function renderRow(row) {
  const { mnemonic } = row;
  const link = el("a", { href: "#" + mnemonic.name }, mnemonic.name);
  const tr = el(
    "tr",
    {
      ...coloured(mnemonic.extension, isCurrent(row) ? "current" : ""),
      onclick: (e) => {
        e.preventDefault();
        openRow(row);
      },
    },
    el("td", {}, row.mode),
    el("td", {}, row.compressed),
    el("td", {}, row.extension),
    el("td", {}, link),
    el("td", {}, row.operands),
    el("td", {}, ...renderBits(row.bits)),
  );
  tr.row = row;
  return tr;
}

function renderList() {
  const words = searchWords("search");
  const patterns = words.map(bitPattern).filter((p) => p !== null);
  const names = words.filter((word) => bitPattern(word) === null);
  const onlyAvailable = $("only-available").checked;
  const found = ROWS.filter((r) => matches(r.mnemonic.name, names) && patterns.every((p) => matchesEncoding(r.encoding, p)) && (!onlyAvailable || available(r)));
  // exact matches and prefixes of the first name go first
  const [first] = names;
  const rank = ({ mnemonic: m }) => (m.name === first ? 0 : m.name.startsWith(first) ? 1 : 2);
  if (first) found.sort((a, b) => rank(a) - rank(b));

  const count = (rows) => new Set(rows.map((r) => r.mnemonic)).size;
  $("count").textContent = `${count(found)} of ${count(ROWS)} instructions`;
  $("list").replaceChildren(...found.map(renderRow));
}

function markCurrent() {
  for (const tr of $("list").children) tr.classList.toggle("current", isCurrent(tr.row));
}

// --- the selected instruction ------------------------------------------------

function select(name) {
  state.mnemonic = MNEMONICS.get(name) ?? MNEMONICS.get("addi") ?? MODEL.mnemonics[0];
  selectVariant(state.wanted < state.mnemonic.variants.length ? state.wanted : 0);
  state.wanted = 0;
}

function selectVariant(index) {
  state.variant = index;
  state.inputs = initialInputs(state.ctx, state.mnemonic, state.mnemonic.variants[index]);
  renderForm();
  renderResult();
  markCurrent();
}

/// How the operands of a variant are written, with their names.
function syntax(mnemonic, variant) {
  let index = 0;
  const list = controls(variant);
  let text = "";
  for (const step of variant.steps) {
    const [tag, data] = variantOf(step);
    if (tag === "Comma") text += ", ";
    else if (tag === "Whitespace") text += " ";
    else if (tag === "Literal") text += data;
    else if (tag === "Zero") text += "0";
    else if (tag === "StackPointer") text += "sp";
    else {
      const control = list[index++];
      text += control.choices?.[1]?.text === ", v0.t" ? "{, v0.t}" : control.name;
    }
  }
  return `${mnemonic.name} ${text.replace(/\s+/g, " ")}`.trim();
}

function option(value, label, selected) {
  return el("option", { value, selected }, label);
}

function renderControl(control, index) {
  const update = (value) => {
    state.inputs[index] = value;
    renderResult();
  };
  const input = state.inputs[index];
  const id = `operand-${index}`;
  const row = (field, hint) =>
    el("div", { class: "operand" }, el("label", { for: id, "data-operand": control.names.join(" ") }, control.name), field, el("span", { class: "hint" }, hint));

  switch (control.type) {
    case "choice": {
      const field = el(
        "select",
        { id, onchange: (e) => update(control.choices[e.target.selectedIndex].value) },
        ...control.choices.map((c) => option(c.value, c.label, c.value === input)),
      );
      return row(field, "");
    }
    case "vtype": {
      const fields = Object.keys(VTYPE).map((key, i) =>
        el(
          "select",
          { id: i === 0 ? id : `${id}-${key}`, "aria-label": key, onchange: (e) => update({ ...state.inputs[index], [key]: Number(e.target.value) }) },
          ...VTYPE[key].map(([text, value]) => option(value, text, value === input[key])),
        ),
      );
      return row(el("span", { class: "group" }, ...fields), "SEW, LMUL, tail, mask");
    }
    case "csr": {
      const field = el("input", { id, list: "csr-names", value: input, spellcheck: "false", oninput: (e) => update(e.target.value) });
      return row(field, "name or number");
    }
    case "number": {
      const step = stride(state.mnemonic.variants[state.variant], control);
      const field = el("input", { id, value: input, spellcheck: "false", inputmode: "text", oninput: (e) => update(e.target.value) });
      const nudge = (delta) => () => {
        let value;
        try {
          value = parseNumber(state.inputs[index]);
        } catch {
          value = 0;
        }
        value = Math.min(control.max, Math.max(control.min, value + delta));
        field.value = String(value);
        update(field.value);
      };
      field.addEventListener("keydown", (e) => {
        if (e.key === "ArrowUp" || e.key === "ArrowDown") {
          e.preventDefault();
          nudge(e.key === "ArrowUp" ? step : -step)();
        }
      });
      const hint = `${control.min} … ${control.max}` + (step > 1 ? `, multiple of ${step}` : "");
      const buttons = el(
        "span",
        { class: "group" },
        el("button", { type: "button", onclick: nudge(-step), "aria-label": `decrease ${control.name}` }, "−"),
        field,
        el("button", { type: "button", onclick: nudge(step), "aria-label": `increase ${control.name}` }, "+"),
      );
      return row(buttons, hint);
    }
  }
}

function renderInline(inline) {
  const [kind, text] = variantOf(inline);
  switch (kind) {
    case "Text":
      return text;
    case "Code":
      return el("code", {}, text);
    case "Italic":
      return el("em", {}, text);
    case "Bold":
      return el("strong", {}, text);
  }
}

function renderBlock(block) {
  const [kind, value] = variantOf(block);
  switch (kind) {
    case "Paragraph":
      return el("p", {}, ...value.map(renderInline));
    case "List":
      return el("ul", {}, ...value.map((item) => el("li", {}, ...item.map(renderInline))));
    case "Note":
      return el("div", { class: "note" }, el("strong", {}, value.label), ...value.body.map(renderBlock));
    case "Preformatted":
      return el("pre", {}, value);
  }
}

function renderForm() {
  const { mnemonic } = state;
  const variant = mnemonic.variants[state.variant];

  $("name").textContent = mnemonic.name;
  const { extension } = mnemonic;
  // the requirement of the only extension has its colour
  const isExtension = (text) => extension !== null && text.toLowerCase() === EXTENSION.get(extension).name;
  $("requirements").replaceChildren(
    ...(variant.requirements.length ? [el("span", { class: "hint" }, "requires")] : []),
    ...variant.requirements.map((text) => el("span", isExtension(text) ? coloured(extension, "requirement") : { class: "requirement" }, text)),
  );

  const doc = INSTRUCTION_DOCS.get(mnemonic.name);
  $("description").hidden = !doc;
  if (doc) {
    $("long-name").textContent = doc.long_name;
    $("long-name").hidden = !doc.long_name;
    $("description-text").replaceChildren(...doc.description.map(renderBlock));
  }

  $("variants").replaceChildren(
    ...(mnemonic.variants.length > 1
      ? mnemonic.variants.map((v, i) =>
          el("button", { type: "button", class: i === state.variant ? "asm current" : "asm", onclick: () => selectVariant(i) }, syntax(mnemonic, v)),
        )
      : [el("span", { class: "asm" }, syntax(mnemonic, variant))]),
  );

  const list = controls(variant);
  $("operands").replaceChildren(...(list.length ? list.map(renderControl) : [el("p", { class: "hint" }, "No operands.")]));
}

function renderResult() {
  const { mnemonic, ctx } = state;
  const result = assembleVariant(ctx, mnemonic, mnemonic.variants[state.variant], state.inputs);

  $("assembly").textContent = result.text;
  $("error").textContent = result.error ?? "";
  $("error").hidden = result.error === null;
  $("encoding").hidden = result.error !== null;
  if (result.error !== null) return;

  const { word, fields, length } = result;
  $("hex").textContent = hex(word, length);
  // the buttons copy the numbers in the form accepted by the search box
  $("copy-bin").dataset.text = "0b" + binary(word, length);

  // the same colour for all fields of an operand
  const operands = [...new Set(controls(mnemonic.variants[state.variant]).flatMap((c) => c.names))];
  const used = [...new Set([...fields].reverse().map((f) => f.operand).filter(Boolean))];
  used.sort((a, b) => operands.indexOf(a) - operands.indexOf(b));
  const colour = (field) => (field.operand ? `c${used.indexOf(field.operand) % 8}` : "fixed");

  const highToLow = [...fields].reverse();
  $("bits").style.gridTemplateColumns = `repeat(${length}, minmax(1.1rem, 1fr))`;
  $("bits").replaceChildren(
    ...highToLow.flatMap((f) =>
      [...binary(f.value, f.width)].map((bit, i) =>
        el("span", { class: `bit ${colour(f)}${i === 0 ? " first" : ""}`, title: `bit ${f.lo + f.width - 1 - i}` }, bit),
      ),
    ),
  );
  // nothing to explain if all bits are fixed
  $("fields").parentElement.hidden = !fixedBits(mnemonic.variants[state.variant]).includes("x");
  $("fields").replaceChildren(
    ...highToLow.map((f) =>
      el(
        "tr",
        {},
        el("td", {}, f.width > 1 ? `${f.lo + f.width - 1}:${f.lo}` : String(f.lo)),
        el("td", {}, el("span", { class: `swatch ${colour(f)}` }), f.label || "fixed"),
        el("td", {}, el("code", {}, binary(f.value, f.width))),
      ),
    ),
  );

  for (const label of $("operands").querySelectorAll("label")) {
    const index = used.findIndex((name) => label.dataset.operand.split(" ").includes(name));
    label.className = index < 0 ? "" : `mark c${index % 8}`;
  }
}

// --- context -----------------------------------------------------------------

function renderExtensions() {
  const words = searchWords("extension-search");
  $("extensions").replaceChildren(
    ...EXTENSIONS.filter((e) => matches(e.name, words)).map((e) => {
      const box = el("input", {
        type: "checkbox",
        checked: state.ctx.extensions.has(e.label),
        onchange: (event) => {
          // it's not the profile any more
          $("profile").value = "";
          if (event.target.checked) state.ctx.extensions.add(e.label);
          else state.ctx.extensions.delete(e.label);
          contextChanged();
        },
      });
      // set, but its requirements are not met
      const unmet = state.ctx.extensions.has(e.label) && !isSupported(state.ctx, e.label);
      // the legend of the colours; its title would hide the one of the label
      const name = el("span", HUES.has(e.label) ? { ...coloured(e.label), title: null } : {}, e.name);
      const title = [DOCS.get(e.label)?.long_name, unmet && "requirements are not met"].filter(Boolean).join("\n");
      return el("label", { class: unmet ? "unmet" : null, title: title || null }, box, " ", name);
    }),
  );
}

function contextChanged() {
  const profile = $("profile").value;
  $("selected-profile").textContent = profile && ` (profile ${profile})`;
  renderExtensions();
  renderList();
  renderResult();
}

function setExtensions(extensions) {
  $("profile").value = "";
  state.ctx.extensions = extensions;
  contextChanged();
}

/// Sets the mode and exactly the extensions guaranteed by the profile.
/// Without a profile all extensions are back.
function selectProfile(name) {
  const profile = MODEL.profiles.find((p) => p.name === name);
  if (profile) {
    state.ctx = { xlen: profile.xlen, extensions: new Set(profile.extensions) };
    document.querySelector(`input[name=xlen][value="${profile.xlen}"]`).checked = true;
  } else {
    state.ctx = defaultContext(state.ctx.xlen);
  }
  contextChanged();
}

// --- the table of extensions -------------------------------------------------

const DOCS = new Map(MODEL.extension_docs.map((d) => [d.label, d]));
const INSTRUCTION_DOCS = new Map(MODEL.instruction_docs.map((d) => [d.name, d]));

const repository = ({ url }) => url.replace(/\/$/, "");

/// The extensions mentioned by a rule.
function mentioned(rule) {
  if (rule === null) return [];
  const [tag, data] = variantOf(rule);
  if (tag === "Supported" || tag === "Enabled") return [data];
  if (tag === "And" || tag === "Or") return data.flatMap(mentioned);
  return tag === "Not" ? mentioned(data) : [];
}

/// For each extension the other ones whose rules mention it.
const REFERRED = new Map(EXTENSIONS.map((e) => [e.label, []]));
for (const e of EXTENSIONS) {
  for (const label of new Set([...mentioned(e.supported), ...mentioned(e.enabled)])) {
    if (label !== e.label) REFERRED.get(label).push(e.label);
  }
}

const extensionHash = (label) => "ext:" + EXTENSION.get(label).name;
const extensionLink = (label) => el("a", { href: "#" + extensionHash(label) }, EXTENSION.get(label).name);

/// Puts the separator between the lists of nodes.
const joined = (lists, separator) => lists.flatMap((list, i) => (i ? [separator, ...list] : list));

/// A rule as text with links. `hartSupports` and `currentlyEnabled` are told
/// apart only when `mark` is set.
function describeRule(rule, mark) {
  const [tag, data] = variantOf(rule);
  const operand = (part) => {
    const [inner] = variantOf(part);
    const nodes = describeRule(part, mark);
    // a chain of the same operator needs no parentheses
    return (inner === "And" || inner === "Or") && inner !== tag ? ["(", ...nodes, ")"] : nodes;
  };
  switch (tag) {
    case "Const": return [data ? "always" : "never"];
    case "Supported": return mark ? [extensionLink(data), " supported"] : [extensionLink(data)];
    case "Enabled": return [extensionLink(data)];
    case "Xlen": return [`RV${data}`];
    case "And": return joined(data.map(operand), " and ");
    case "Or": return joined(data.map(operand), " or ");
    case "Not": return ["not ", ...operand(data)];
  }
  throw new Error(`unknown rule ${tag}`);
}

/// A PDF, the name of a GitHub repository (and what is in it), or the host.
function linkText(url) {
  const { hostname, pathname } = new URL(url);
  if (pathname.endsWith(".pdf")) return "PDF";
  const [, repo, kind] = pathname.split("/").filter(Boolean);
  if (hostname !== "github.com" || !repo) return hostname;
  const name = repo.replace(/\.git$/, "");
  return { releases: `${name} release`, pull: `${name} PR` }[kind] ?? name;
}

function specification(label) {
  const doc = DOCS.get(label);
  if (!doc) return [];
  const definition = `${repository(MODEL.udb)}/blob/${MODEL.udb.hash}/spec/std/isa/${doc.file}`;
  const links = [el("a", { href: definition }, "unified-db")];
  for (const url of doc.links) {
    links.push(el("a", { href: url, title: url }, linkText(url)));
  }
  return joined(links.map((link) => [link]), ", ");
}

function renderExtensionRow(e) {
  const name = el("span", HUES.has(e.label) ? coloured(e.label) : {}, extensionLink(e.label));
  return el(
    "tr",
    // not the hash itself, the browser would scroll the row under the header
    { id: "row-" + extensionHash(e.label) },
    el("td", {}, name),
    el("td", {}, DOCS.get(e.label)?.long_name ?? ""),
    el("td", {}, ...specification(e.label)),
    el("td", {}, ...(e.supported === null ? [] : describeRule(e.supported, false))),
    el("td", {}, ...(e.enabled === null ? ["always"] : describeRule(e.enabled, true))),
    el("td", {}, ...joined(REFERRED.get(e.label).map((label) => [extensionLink(label)]), ", ")),
  );
}

function renderTable() {
  const words = searchWords("table-search");
  const found = EXTENSIONS.filter((e) => matches(`${e.name} ${DOCS.get(e.label)?.long_name ?? ""}`, words));
  $("table-count").textContent = `${found.length} of ${EXTENSIONS.length} extensions`;
  $("table").replaceChildren(...found.map(renderExtensionRow));
}

// --- views -------------------------------------------------------------------

/// `#extensions` and `#ext:name` show the table, other hashes an instruction.
function route() {
  const hash = decodeURIComponent(location.hash.slice(1));
  const table = hash === "extensions" || hash.startsWith("ext:");
  $("extension-view").hidden = !table;
  for (const id of ["instruction-list", "instruction", "context"]) $(id).hidden = table;
  $("tab-extensions").classList.toggle("current", table);
  $("tab-instructions").classList.toggle("current", !table);

  if (!table) {
    // coming back from the table keeps the instruction
    if (hash || state.mnemonic === null) select(hash);
    return;
  }

  if (hash.startsWith("ext:")) {
    // the filter must not hide the wanted row
    const id = "row-" + hash;
    if (!$(id)) {
      $("table-search").value = "";
      renderTable();
    }
    for (const tr of $("table").children) tr.classList.toggle("current", tr.id === id);
    $(id)?.scrollIntoView({ block: "center" });
  }
}

/// A link to the commit of a repository the page is generated from.
function version(name, { url, hash, date }) {
  const link = el("a", { href: `${repository({ url })}/tree/${hash}`, title: hash }, hash.slice(0, 8));
  return el("span", {}, `${name} `, link, ` (${date})`);
}

// --- start -------------------------------------------------------------------

$("versions").replaceChildren(version("sail-riscv", MODEL.sail), version("riscv-unified-db", MODEL.udb));

$("csr-names").replaceChildren(...[...CSR_NAMES.keys()].map((name) => el("option", { value: name })));
$("search").addEventListener("input", renderList);
$("search").addEventListener("keydown", (e) => {
  const first = $("list").querySelector("a");
  if (e.key === "Enter" && first) location.hash = first.textContent;
});
$("only-available").addEventListener("change", renderList);
for (const radio of document.querySelectorAll("input[name=columns]")) {
  const apply = () => radio.checked && $("instructions").classList.toggle("short", radio.value === "short");
  radio.addEventListener("change", apply);
  // the browser may restore the choice when the page is reloaded
  apply();
}
// `s` moves to the search box of the view, unless it is meant to be typed
document.addEventListener("keydown", (e) => {
  if (e.key !== "s" || e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.target.matches("input:not([type=checkbox], [type=radio]), select, textarea")) return;
  e.preventDefault();
  const search = $($("extension-view").hidden ? "search" : "table-search");
  search.focus();
  search.select();
});
$("extension-search").addEventListener("input", renderExtensions);
$("profile").append(...MODEL.profiles.map((p) => el("option", { value: p.name }, p.name)));
$("profile").addEventListener("change", () => selectProfile($("profile").value));
for (const radio of document.querySelectorAll("input[name=xlen]")) {
  radio.addEventListener("change", () => {
    $("profile").value = "";
    state.ctx = defaultContext(Number(radio.value));
    contextChanged();
  });
}
$("all").addEventListener("click", () => setExtensions(defaultContext(state.ctx.xlen).extensions));
$("none").addEventListener("click", () => setExtensions(new Set()));
const copy = (text) => navigator.clipboard?.writeText(text);
$("copy").addEventListener("click", () => copy($("assembly").textContent));
$("copy-hex").addEventListener("click", () => copy($("hex").textContent));
$("copy-bin").addEventListener("click", () => copy($("copy-bin").dataset.text));
$("table-search").addEventListener("input", renderTable);
window.addEventListener("hashchange", route);

renderTable();
route();
// the table was shown first, an instruction has to be ready behind it
if (state.mnemonic === null) select("");
renderExtensions();
renderList();
