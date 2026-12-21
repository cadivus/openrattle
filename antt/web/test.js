// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

// A smoke test of the module, without a browser: node web/test.js
//
// It checks each sample text and says what each pass said, and it fails (exit 1) when a sample that
// should pass is refused, or the other way round. `web/build.sh` makes the module it reads.

const fs = require("fs");
const path = require("path");

const dir = __dirname;
const wasm = fs.readFileSync(path.join(dir, "antt_web.wasm"));
const wanted = {
  "length.core.antt": 0,
  "records.core.antt": 0,
  "unbound.core.antt": 1,
};

(async () => {
  const { instance } = await WebAssembly.instantiate(wasm, {});
  const ant = instance.exports;
  let bad = 0;
  for (const [name, want] of Object.entries(wanted)) {
    const text = fs.readFileSync(path.join(dir, "samples", name), "utf8");
    const bytes = new TextEncoder().encode(text);
    const at = ant.antt_alloc(bytes.length);
    new Uint8Array(ant.memory.buffer, at, bytes.length).set(bytes);
    const began = Date.now();
    const status = ant.antt_check(at, bytes.length);
    const ms = Date.now() - began;
    ant.antt_free(at, bytes.length);
    const said = new TextDecoder().decode(
      new Uint8Array(ant.memory.buffer, ant.antt_said_at(), ant.antt_said_len()),
    );
    const ok = status === want;
    bad += ok ? 0 : 1;
    console.log(`\n== ${name}: status ${status}, ${ms} ms ${ok ? "(as expected)" : `(WANTED ${want})`}`);
    console.log(said.trim());
  }
  console.log(`\n${Object.keys(wanted).length - bad} of ${Object.keys(wanted).length} as expected`);
  process.exit(bad === 0 ? 0 : 1);
})();
