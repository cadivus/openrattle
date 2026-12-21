// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

// What this page does with the module: put the text in the module's memory, have it checked, and show
// what the pass said. `antt_alloc` gives room, the text is written there, `antt_check` checks it and keeps
// its answer, `antt_free` gives the room back, and the answer is read where `antt_said_at` and
// `antt_said_len` say it is (antt-web, docs/building-for-wasm.md).

/** How each status of `antt_check` reads. */
const STATUS = {
  0: ["passed", "pass"],
  1: ["refused", "no"],
  2: ["called wrongly", "no"],
  3: ["a limit was met", "limit"],
  4: ["antt itself failed", "no"],
  5: ["the text is not UTF-8", "no"],
};

const el = (id) => document.getElementById(id);
const enc = new TextEncoder();
const dec = new TextDecoder();

let ant = null;

/** The module, loaded once. */
async function checker() {
  if (ant) return ant;
  const loaded = await WebAssembly.instantiateStreaming(fetch("antt_web.wasm"), {});
  ant = loaded.instance.exports;
  return ant;
}

/**
 * Checks `text` in the module: the status, and everything the pass said.
 * The views over the module's memory are made after every call, since a call may grow the memory.
 */
function check(text) {
  const bytes = enc.encode(text);
  const at = ant.antt_alloc(bytes.length);
  new Uint8Array(ant.memory.buffer, at, bytes.length).set(bytes);
  const status = ant.antt_check(at, bytes.length);
  ant.antt_free(at, bytes.length);
  const said = dec.decode(new Uint8Array(ant.memory.buffer, ant.antt_said_at(), ant.antt_said_len()));
  return { status, said };
}

function show(status, said) {
  const [label, kind] = STATUS[status] ?? [`status ${status}`, "no"];
  const badge = el("status");
  badge.textContent = label;
  badge.className = kind;
  el("out").textContent = said || "(nothing)";
}

async function run() {
  const button = el("check");
  button.disabled = true;
  el("status").textContent = "checking…";
  el("status").className = "";
  try {
    await checker();
    // (a call takes a while, and the page must paint the state above first)
    await new Promise((done) => setTimeout(done, 0));
    const { status, said } = check(el("src").value);
    show(status, said);
  } catch (e) {
    el("status").textContent = "could not load ant-web.wasm";
    el("status").className = "no";
    el("out").textContent = `${e}\n\nBuild the module and serve this folder over HTTP:\n  web/build.sh\n  python3 -m http.server -d web 8000`;
  } finally {
    button.disabled = false;
  }
}

async function sample(name) {
  const text = await (await fetch(`samples/${name}`)).text();
  el("src").value = text;
  el("out").textContent = "";
  el("status").textContent = "not checked yet";
  el("status").className = "";
}

el("check").addEventListener("click", run);
el("sample").addEventListener("change", (e) => sample(e.target.value));
el("src").addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key === "Enter") run();
});

sample(el("sample").value).then(() => checker().then(
  () => { el("status").textContent = "ready"; },
  () => {}, // (the first Check reports what went wrong, with the remedy)
));
