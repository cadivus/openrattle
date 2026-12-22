# The checker in a browser

A page with a list of core texts (`.core.antt`): Check all, and read what a pass said. It is a prototype
of the wasm build — the same checker the `antt-core` binary runs, in a module the page calls.

```sh
web/build.sh                  # builds crates/antt-web for wasm32 and copies it here
python3 -m http.server -d web 8000
# then open http://localhost:8000/
```

The texts are checked **top to bottom**, and that order is the import: a core text has no import
statement, and a name is in scope if a text above it declared it. So `+ add` puts a sample at the end,
the arrows move a text up or down, and the page opens with two texts of which the second needs the
first — move `nat.core.antt` down and `list.core.antt` is refused with `ℕ` unbound, named after the
input it was in.

`web/test.js` runs the module without a browser (`node web/test.js`), over the same samples in the same
orders, and fails when a case ends otherwise than its order says. The page needs a server because a
module cannot be fetched from a `file://` URL.

What is not there yet: a page hands the checker texts, so a library that was checked once (`.oantt`
files, `.a` archives, the import cache) cannot be handed over — those are read through a file system; the
kernel is the one the target takes by default (the main one, not the proved one); a pass runs on the
page's own thread, so the page cannot be interrupted. The build, the sizes and why the module catches
limits at all: `../docs/building-for-wasm.md`.
