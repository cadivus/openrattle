// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

// What this page does with the module: put its texts in the module's memory, in the order they are listed,
// have them checked, and show what the pass said. `antt_alloc` gives room, the texts are written there as
// the frame `antt-web`'s `host.rs` describes, `antt_check` checks them and keeps its answer, `antt_free`
// gives the room back, and the answer is read where `antt_said_at` and `antt_said_len` say it is.
//
// The order is the import: a core text sees the names that the texts above it declared, and none of those
// below, so the list is not sorted and the arrows are the only way to rearrange it.

/** How each status of `antt_check` reads. */
const STATUS = {
  0: ["passed", "pass"],
  1: ["refused", "no"],
  2: ["called wrongly", "no"],
  3: ["a limit was met", "limit"],
  4: ["antt itself failed", "no"],
  5: ["a text is not UTF-8", "no"],
};

const el = (id) => document.getElementById(id);
const enc = new TextEncoder();
const dec = new TextDecoder();

let ant = null;
/** The inputs, top to bottom: `{ name, text, el }`, each with the elements that hold it. */
const inputs = [];

/** The module, loaded once. */
async function checker() {
  if (ant) return ant;
  const loaded = await WebAssembly.instantiateStreaming(fetch("antt_web.wasm"), {});
  ant = loaded.instance.exports;
  return ant;
}

/**
 * The frame that `antt_check` reads: a `u32` count, then for each text a `u32` name length, a `u32` text
 * length, the name and the text, all little-endian, laid end to end in the module's memory.
 */
function frame() {
  const parts = inputs.map((it) => [enc.encode(it.name.value.trim() || "input.core.antt"), enc.encode(it.text.value)]);
  const bytes = 4 + parts.reduce((n, [name, text]) => n + 8 + name.length + text.length, 0);
  const at = ant.antt_alloc(bytes);
  const view = new DataView(ant.memory.buffer, at, bytes);
  let o = 0;
  view.setUint32(o, parts.length, true);
  o += 4;
  for (const [name, text] of parts) {
    view.setUint32(o, name.length, true);
    view.setUint32(o + 4, text.length, true);
    o += 8;
    // (no call into the module happens between here and the end, so the view stays the one for `at`)
    new Uint8Array(ant.memory.buffer, at + o, name.length).set(name);
    o += name.length;
    new Uint8Array(ant.memory.buffer, at + o, text.length).set(text);
    o += text.length;
  }
  return { at, bytes };
}

/** Checks every input, in order: the status, and everything the pass said. */
function check() {
  const { at, bytes } = frame();
  const status = ant.antt_check(at, bytes);
  ant.antt_free(at, bytes);
  const over = new Uint8Array(ant.memory.buffer, ant.antt_said_at(), ant.antt_said_len());
  return { status, said: dec.decode(over) };
}

function show(status, said) {
  const [label, kind] = STATUS[status] ?? [`status ${status}`, "no"];
  const badge = el("status");
  badge.textContent = label;
  badge.className = kind;
  el("out").textContent = said || "(nothing)";
}

/** Numbers the inputs and greys the arrows that would go nowhere: a text is checked at its place in the list. */
function renumber() {
  inputs.forEach((it, i) => {
    it.el.querySelector(".order").textContent = String(i + 1);
    it.el.querySelector(".up").disabled = i === 0;
    it.el.querySelector(".down").disabled = i === inputs.length - 1;
  });
}

/** One input, at the end of the list. */
function addInput(name, text) {
  const card = document.createElement("article");
  card.className = "input";
  card.innerHTML = `<header>
      <span class="order"></span>
      <input class="name" spellcheck="false" aria-label="the input's name, as a message will print it">
      <button class="up icon" type="button" title="move up" aria-label="move up">↑</button>
      <button class="down icon" type="button" title="move down" aria-label="move down">↓</button>
      <button class="remove icon" type="button" title="remove" aria-label="remove">✕</button>
    </header>
    <textarea spellcheck="false" aria-label="the input's text"></textarea>`;
  const it = { el: card, name: card.querySelector(".name"), text: card.querySelector("textarea") };
  it.name.value = name;
  it.text.value = text;
  card.querySelector(".up").addEventListener("click", () => move(it, -1));
  card.querySelector(".down").addEventListener("click", () => move(it, 1));
  card.querySelector(".remove").addEventListener("click", () => {
    inputs.splice(inputs.indexOf(it), 1);
    card.remove();
    renumber();
  });
  inputs.push(it);
  el("inputs").append(card);
  renumber();
  return it;
}

/** Swaps this input with the one above or below it. */
function move(it, by) {
  const from = inputs.indexOf(it);
  const to = from + by;
  if (to < 0 || to >= inputs.length) return;
  inputs.splice(from, 1);
  inputs.splice(to, 0, it);
  const after = inputs[to + 1]?.el ?? null;
  el("inputs").insertBefore(it.el, after);
  renumber();
}

async function run() {
  const button = el("check");
  button.disabled = true;
  el("status").textContent = "checking...";
  el("status").className = "";
  try {
    await checker();
    // (a pass takes a moment, and the page should paint the state above before it starts)
    await new Promise((done) => setTimeout(done, 0));
    show(...Object.values(check()));
  } catch (e) {
    el("status").textContent = "could not load ant-web.wasm";
    el("status").className = "no";
    el("out").textContent = `${e}\n\nBuild the module and serve this folder over HTTP:\n  web/build.sh\n  python3 -m http.server -d web 8000`;
  } finally {
    button.disabled = false;
  }
}

/** What the page opens with: two texts whose order matters. */
async function first() {
  const nat = await (await fetch("samples/nat.core.antt")).text();
  const list = await (await fetch("samples/list.core.antt")).text();
  addInput("nat.core.antt", nat);
  addInput("list.core.antt", list);
}

el("check").addEventListener("click", run);
el("add").addEventListener("click", async () => {
  const name = el("sample").value;
  if (name === "__new__") {
    addInput("new.core.antt", "");
    return;
  }
  addInput(name, await (await fetch(`samples/${name}`)).text());
});
el("clear").addEventListener("click", () => {
  inputs.forEach((it) => it.el.remove());
  inputs.length = 0;
  renumber();
});
el("inputs").addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key === "Enter") run();
});

first().then(
  () => checker().then(
    () => { el("status").textContent = "not checked yet"; },
    () => {}, // (the first Check reports what went wrong, with the remedy)
  ),
);
