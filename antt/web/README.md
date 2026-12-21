# The checker in a browser

A page with a text area: write a core text (`.core.antt`), press Check, read what a pass said. It is a
prototype of the wasm build — the same checker the `antt-core` binary runs, in a module the page calls.

```sh
web/build.sh                  # builds crates/antt-web for wasm32 and copies it here
python3 -m http.server -d web 8000
# then open http://localhost:8000/
```

`web/test.js` runs the module without a browser (`node web/test.js`), over the texts in `samples/`, and
fails when one that should pass is refused. The page needs a server because a module cannot be fetched
from a `file://` URL.

What is not there yet: a text can only be a core text, since the checker is given no files (no import
cache, no `.oantt` folders, no archives); the kernel is the one the target takes by default (the main
one, not the proved one); the page cannot interrupt a pass, which runs on the page's own thread. The
build, the sizes and why the module catches limits at all: `../docs/building-for-wasm.md`.
