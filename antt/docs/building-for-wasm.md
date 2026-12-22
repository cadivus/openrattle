# Building AnTT for the browser (wasm32)

`antt-core`, `antt-web` and the crates under them build for `wasm32-unknown-unknown`, a 32-bit target
with no process, no files, no threads and no clock. `antt-web` is the module a page loads, and
`web/` is the page: a text area, a Check button, and what the pass said.

```sh
cd antt
rustup target add wasm32-unknown-unknown   # the target this copy of AnTT pins, nightly-2026-08-15

cargo build --target wasm32-unknown-unknown -p antt-core   # the checker, as ever

web/build.sh                              # the module the page loads, and where it goes
python3 -m http.server -d web 8000        # then open http://localhost:8000/
```

What builds: `antt-core`, `antt-judge`, `antt-values`, `antt-proved` and the crates below them
(`antt-appendvec`, `antt-meter`, `antt-native`, `antt-terms`, `antt-text`, the proved kernel's store
and wide) — and `antt-web`, which is only a wasm module, over the same crates. What does not, and is
not meant to: `antt` and the elaborator, which need files and the cache, `antt-lsp`, and
`antt-process-sys`, which is six system calls of Linux, macOS and Windows.

## The page

`web/index.html`, `web/app.js` and `web/antt_web.wasm`, with sample texts in `web/samples/`. The page
holds a list of texts: they are checked top to bottom, and the arrows rearrange the list. That order is
the import — a core text has no import statement, and a name is in scope if a text above it declared it —
so the list is not sorted, and the page opens with two texts (`nat.core.antt`, then
`list.core.antt`) of which the second needs the first: swapping them is one click, and the refusal names
the input it was in.

`web/build.sh` makes the module and copies it beside the page (`--release` for an optimized one);
`node web/test.js` runs the same calls without a browser and fails when a case ends otherwise than its
order says it should. The page needs a server: a module cannot be fetched from a `file://` URL.

What a page calls — the system calls of a module, in `crates/antt-web/src/host.rs`:

| export | what it does |
|---|---|
| `antt_alloc(len)` | room for `len` bytes, for the host to write its texts into |
| `antt_check(at, len)` | checks the texts framed by those bytes, in the order of the frame, keeps what the pass said, and returns the status: 0 passed, 1 refused, 2 called wrongly, 3 a limit was met, 4 antt failed, 5 a text is not UTF-8 |
| `antt_said_at()`, `antt_said_len()` | where that answer is, and how long it is |
| `antt_free(at, len)` | gives the room back |

The frame is a little-endian `u32` count, then for each text a `u32` name length, a `u32` text length, the
name's bytes and the text's, both UTF-8 — `web/app.js` builds it in one allocation, `web/test.js` in
`node`. The names are what a refusal prints, so a page should name each text after the file it came from.

Behind `antt_check` is `antt_core::check_texts`, the checker the `antt-core` binary runs, which takes
texts instead of files, prints into a buffer instead of the standard output, and returns instead of
ending a process. It checks them in the order it is given them, as the binary checks the inputs the
command line names.

## What a module has instead of a system

- **No address space to reserve.** Linux and Windows set memory aside before it is used and commit it
  as a heap grows. A module's memory grows as the allocator asks for it, and no address can be chosen,
  so `mmap` in the kernels' `raw.rs` is an allocation of the whole, zeroed, and a `mmap` at a given
  address is granted while that range lies inside an allocation made before — which is how a heap grows
  in place. A heap therefore takes what it asked for, and a heap that outgrows that is a memory limit,
  not a mapping that failed. What is asked for is sized for a module: a proved kernel's heap asks for
  128 MiB (`kernels/proved/src/share.rs`), a session's tables are sized as if the address space were
  1 GiB (`crates/antt-appendvec/src/reserve.rs`), a quarter of which they may reserve, the judge is
  told the same 1 GiB (`kernels/judge/src/raw.rs`), and a task may take 256 MiB
  (`crates/antt-core/src/lib.rs`, `check_texts`). `--arena-nodes` asks for tables of another size.
- **Pages are 64 KiB**, the size a module's memory grows in. `madvise` zeroes the pages it is given
  back, as `MADV_DONTNEED` does on Linux, so a cell that a past task wrote reads as zero.
- **No allocator but the one in `std`.** `antt-core`'s mimalloc is for a process; on wasm32 it is not
  built, and `std`'s allocator serves.
- **No clock.** `Instant::now` panics there, since nothing in a module may ask the machine the time, so
  the spans a pass reports are measured with `antt_terms::moment::Moment`, which reads as no time having
  passed (`crates/antt-terms/src/moment.rs`). Nothing decides by them.
- **No files and no `/proc`.** `antt-meter` opens none, so `--process-memory` has nothing to measure
  there and no limit is enforced from outside the work; the work runs on the calling thread, where a
  thread would have been made, and the counting that a task does for itself is unchanged.
- **No threads.** Nothing else in these crates asks for one.
- **Its own stack.** A module's stack is a region of its memory, sized when the module is linked, not a
  thread's 1 GiB reservation. `.cargo/config.toml` links this target's modules with 16 MiB
  (`-zstack-size`), and `check_texts` measures what a pass may use against that figure. A pass that
  comes near it is refused with a message, not overflowed.

## Panic strategy: limits that end the module, or a module that catches them

A limit in the kernels is a panic that a door catches (`docs/kernel/judge.md`). `wasm32-unknown-unknown`
is built with `panic = "abort"` by default: there a limit ends the module the way an abort ends a
process, with no verdict and nothing read half-written, and the host that embedded it starts another.
The guard in `kernels/judge/src/lib.rs` and its two copies say so rather than pass quietly, and a
plain `cargo build --target wasm32-unknown-unknown` makes exactly that module.

A module that catches limits — what a page wants, since a refused or oversized text must come back as
a message — is built by building the standard library from source, which needs the `rust-src`
component (`rustup component add rust-src`) and about a minute:

```sh
cargo build --target wasm32-unknown-unknown -p antt-web \
  -Zbuild-std=std,panic_unwind \
  --config 'target.wasm32-unknown-unknown.rustflags=["-Cpanic=unwind","-Clink-arg=-zstack-size=16777216"]'
```

`web/build.sh` is that command, with the copy afterwards. It is not the default in
`.cargo/config.toml` because `[unstable] build-std` is per workspace and not per target: it would
rebuild `std` from source for every host build too.

Neither module is one whose verdicts are vouched for: `docs/overview.md` vouches for x86-64 Linux builds
with overflow checks, and a 32-bit build has run only under WebAssembly, as it says there.

## What is not there yet

- **Files.** A page can hand the checker as many core texts as it likes, in the order it likes, which is
  what a core text's imports are. The import cache, `.oantt` folders and `ar` archives are read through
  the file system (a folder walk, an archive header, a `File`), so they need one: `files::input` would
  have to learn to take bytes. Until then a page cannot be handed a library that was checked once.
- **The proved kernel.** `PROVED_KERNEL_RUNS_HERE` is false on wasm32, so the kernel a page gets is the
  main one (the judge). The proved kernel builds for the target now; whether it is what a verdict should
  rest on there is a decision about vouching, not about building.
- **Interrupting.** A pass runs on the page's thread, so the page is busy while it runs. A worker would
  fix that, and then the module's memory would need a `SharedArrayBuffer` and the module its threads.
