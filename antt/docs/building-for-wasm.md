# Building AnTT for the browser (wasm32)

`antt-core` and the crates under it build for `wasm32-unknown-unknown`, a 32-bit target with no
process, no files and no threads. A module built here is where an AnTT in a browser starts: it
checks, and it has no way yet to be given a text by a host, or to be given the files that text uses.

```sh
cd antt
rustup target add wasm32-unknown-unknown   # the target this copy of AnTT pins, nightly-2026-08-15
cargo build --target wasm32-unknown-unknown -p antt-core
```

What builds: `antt-core`, `antt-judge`, `antt-values`, `antt-proved` and the crates below them
(`antt-appendvec`, `antt-meter`, `antt-native`, `antt-terms`, `antt-text`, the proved kernel's
store and wide). What does not, and is not meant to: `antt` and the elaborator, which need files and
the cache, `antt-lsp`, and `antt-process-sys`, which is six system calls of Linux, macOS and Windows.

## What a module has instead of a system

- **No address space to reserve.** Linux and Windows set memory aside before it is used and commit it
  as a heap grows. A module's memory grows as the allocator asks for it, and no address can be chosen,
  so `mmap` in the kernels' `raw.rs` is an allocation of the whole, zeroed, and a `mmap` at a given
  address is granted while that range lies inside an allocation made before — which is how a heap grows
  in place. A heap therefore takes what it asked for, and a heap that outgrows that is a memory limit,
  not a mapping that failed. What is asked for is sized for a module: a proved kernel's heap asks for
  128 MiB (`kernels/proved/src/share.rs`), and a session's tables are sized as if the address space
  were 1 GiB (`crates/antt-appendvec/src/reserve.rs`), a quarter of which they may reserve. Both are
  figures for a browser tab, not the tens of GiB a Linux process sets aside, and `--arena-nodes` asks
  for tables of another size.
- **Pages are 64 KiB**, the size a module's memory grows in. `madvise` zeroes the pages it is given
  back, as `MADV_DONTNEED` does on Linux, so a cell that a past task wrote reads as zero.
- **No allocator but the one in `std`.** `antt-core`'s mimalloc is for a process; on wasm32 it is not
  built, and `std`'s allocator serves.
- **No files and no `/proc`.** `antt-meter` opens none, so `--process-memory` has nothing to measure
  there and no limit is enforced from outside the work; the work runs on the calling thread, where a
  thread would have been made, and the counting that a task does for itself is unchanged.
- **No threads.** Nothing else in these crates asks for one.

## Panic strategy: limits that end the module, or a module that catches them

A limit in the kernels is a panic that a door catches (`docs/kernel/judge.md`). `wasm32-unknown-unknown`
is built with `panic = "abort"` by default: there a limit ends the module the way an abort ends a
process, with no verdict and nothing read half-written, and the host that embedded it starts another.
The guard in `kernels/judge/src/lib.rs` and its two copies say so rather than pass quietly.

A module that catches limits is built by building the standard library from source, which needs the
`rust-src` component (`rustup component add rust-src`) and about a minute:

```sh
cargo build --target wasm32-unknown-unknown -p antt-core \
  -Zbuild-std=std,panic_unwind \
  --config 'target.wasm32-unknown-unknown.rustflags=["-Cpanic=unwind"]'
```

Both builds write `target/wasm32-unknown-unknown/debug/antt-core.wasm`, and the second replaces the
first. Neither is a build whose verdicts are vouched for: `docs/overview.md` vouches for x86-64 Linux
builds with overflow checks, and a 32-bit build has run only under WebAssembly, as it says there.

## What a host has to do next

The module exports `main`, which is a process's entry: it reads the arguments the module was given,
which are none, and ends through an exit that a module has no way to take. Reaching AnTT from a page
means an entry point that takes a text and a folder of files from the host and returns what was
printed — and, before that, a virtual file system where the import cache and the inputs are.
