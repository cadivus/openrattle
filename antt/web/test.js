// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

// A smoke test of the module, without a browser: node web/test.js
//
// Each case is a list of inputs, in the order a page would send them, and the status the pass must end
// with. The order is the import — a text sees what the texts before it declared — so the same two texts
// pass one way round and are refused the other. `web/build.sh` makes the module this reads.

const fs = require("fs");
const path = require("path");

const dir = __dirname;
const wasm = fs.readFileSync(path.join(dir, "antt_web.wasm"));
const sample = (name) => fs.readFileSync(path.join(dir, "samples", name), "utf8");

/** What a page sends: names and texts, in order. */
const cases = [
  { inputs: ["nat.core.antt", "list.core.antt"], want: 0 },
  { inputs: ["list.core.antt", "nat.core.antt"], want: 1, why: "backwards: ℕ comes after the text that uses it" },
  { inputs: ["length.core.antt"], want: 0 },
  { inputs: ["records.core.antt"], want: 0 },
  { inputs: ["unbound.core.antt"], want: 1 },
  { inputs: ["nat.core.antt", "list.core.antt", "single.core.antt"], want: 0 },
  { inputs: ["single.core.antt", "nat.core.antt", "list.core.antt"], want: 1, why: "a text needs the ones above it, not the ones below" },
];

/** The frame `antt_check` reads: count, then each name length, text length, name, text, little-endian. */
function frame(ant, inputs) {
  const parts = inputs.map((name) => [Buffer.from(name), Buffer.from(sample(name))]);
  const bytes = 4 + parts.reduce((n, [name, text]) => n + 8 + name.length + text.length, 0);
  const at = ant.antt_alloc(bytes);
  const view = new DataView(ant.memory.buffer, at, bytes);
  view.setUint32(0, parts.length, true);
  let o = 4;
  for (const [name, text] of parts) {
    view.setUint32(o, name.length, true);
    view.setUint32(o + 4, text.length, true);
    o += 8;
    Buffer.from(ant.memory.buffer, at + o, name.length).set(name);
    o += name.length;
    Buffer.from(ant.memory.buffer, at + o, text.length).set(text);
    o += text.length;
  }
  return { at, bytes };
}

(async () => {
  const { instance } = await WebAssembly.instantiate(wasm, {});
  const ant = instance.exports;
  let bad = 0;
  for (const { inputs, want, why } of cases) {
    const { at, bytes } = frame(ant, inputs);
    const began = Date.now();
    const status = ant.antt_check(at, bytes);
    const ms = Date.now() - began;
    ant.antt_free(at, bytes);
    const said = new TextDecoder().decode(
      new Uint8Array(ant.memory.buffer, ant.antt_said_at(), ant.antt_said_len()),
    );
    const ok = status === want;
    bad += ok ? 0 : 1;
    const note = why ? ` — ${why}` : "";
    console.log(`\n== [${inputs.join(", ")}]: status ${status}, ${ms} ms${ok ? "" : ` (WANTED ${want})`}${note}`);
    console.log(said.trim());
  }
  console.log(`\n${cases.length - bad} of ${cases.length} as expected`);
  process.exit(bad === 0 ? 0 : 1);
})();
