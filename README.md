# The TransCompilator Project

![The TransCompilator Project](https://raw.githubusercontent.com/PonvasanthPon/TransCompilator/refs/heads/main/web/site/og-card.png)

**English in. Core-7 IR. Native ELF64 out.** TransCompilator is a compiler
family whose source language is structured human language rather than a
conventional programming language. It recovers computational intent through
deterministic grammar and lexical analysis, lowers that intent into a typed
intermediate representation, and emits executable code.

It is not an AI code generator. There are no models, embeddings, or
probabilistic guesses in the compilation path. A TransCompilator program should
be readable by a person and reproducible by a machine.

The current implementation uses English as its source language, Core-7 as its
shared middle-end, and static x86_64 ELF64 as its first target. The long-term
architecture is many natural languages in, one Core-7 IR, and many native or
portable targets out; see [MANIFEST.md](MANIFEST.md).

**Read and run it in your browser:** [Interactive Learning & Reference Hub](https://ponvasanthpon.github.io/TransCompilator/learn.html) · [Online Playground (WebAssembly)](https://ponvasanthpon.github.io/TransCompilator/)

## What is tc_r1?

`tc_r1` is the clean-slate Rust implementation of TransCompilator, currently
**`tc_r1` 0.2.0-alpha-preview**. It is a nine-crate `std`-only workspace with
zero external crates, zero ML, and zero network access.

English source flows through vendored CMU Link Grammar 5.13.2, paragraph and
block segmentation, a normalized clause tree, a three-way intent gate,
discourse and anaphora resolution, compositional `where`/`Given`/`then`
analysis, and deterministic quantifier lowering. The typed front end resolves
modules, checks types and generics, and lowers verified Core-7 IR.
`tc-codegen-x86` emits Intel-syntax assembly and links a static zero-libc
ELF64 binary. The reference interpreter executes the same verified IR, and
parity tests require identical exit status, stdout, stderr, and file effects
between both paths.

The eleven `std/*.eng` modules are written in readable English and provide
`Option`/`Result`, a reusable-block allocator, console formatting and input,
growable text, generic lists, file I/O, integer/text maps, and math helpers.
They compile to the same static zero-libc target. Two-dimensional tables use
ordinary prose -- `The dp is a rows by cols grid of zeros.` and
`cell row, col of dp` -- and lower to a flat whole-number list plus stride
metadata, with no new Core-7 opcode.

The same compiler crates power `tc`, `tc-lsp`, and `r1-editor`; neither the LSP
nor the editor shells out to the compiler.

The generated lexicon layer contains **777** WordNet rows from 43 exact
OEWN-2025 anchor synsets, **10,845** VerbNet 3.4 frames,
**103** irregular morphology rows, and
**279** audited closed-class function words.

**Target:** unrestricted natural English. The alpha-preview engineering
coverage and verified boundaries are documented in
[TC_ENGLISH_SPEC.md](docs/TC_ENGLISH_SPEC.md) and
[CORE_LIMITS.md](docs/CORE_LIMITS.md). Unsupported meaning produces a
structured diagnostic or a deliberate prose classification; it is never
silently guessed.

## 30-second quickstart

```bash
CARGO_NET_OFFLINE=true make build
./target/debug/tc --selftest
```

Create `hello.eng`:

```text
Say "Hello, world!".
```

Run it through the native backend or the reference interpreter:

```bash
./target/debug/tc run hello.eng       # compile to static ELF64 and execute
./target/debug/tc interp hello.eng    # execute the same verified Core-7 IR
```

For a release build and the offline Zed setup, see
[Build Requirements](#build-requirements) and
[Tooling](#tooling).

## What's New in 0.2.0-alpha-preview

`0.2.0-alpha-preview` is the release where the compiler becomes a usable
writer's language and the project becomes a complete public artifact.

- **WebAssembly PWA playground:** [ponvasanthpon.github.io/TransCompilator](https://ponvasanthpon.github.io/TransCompilator/).
  It runs the verified Core-7 interpreter in `tc_wasm.wasm`, renders
  novel-style semantic typography with `tc_highlight`, remains offline-capable
  through a Service Worker, and uses the strict seven-color editorial palette.
- **Interactive Learning & Reference Hub:** [learn.html](https://ponvasanthpon.github.io/TransCompilator/learn.html).
  Twenty-eight chapters, 61 live examples, 25 exercises, and a filterable phrase
  sheet, all executed on the same `tc_wasm.wasm` engine.
- **Public writing and discovery:** an About essay, `llms.txt`, 20 HTML/Markdown
  chunk bundles, a JavaScript-free catalog, 1,000 problem pages, and JSON-LD.
- **Broader writer prose:** unindented prose loops, `Otherwise, if`
  multi-action branches, inline `stop` and `skip`, unindented recursion with
  shared state, natural `List`/`String`/`Map`/`Bitwise` prose, inline shared
  initializers, flowing multi-sentence paragraph blocks, list-item
  `Increase`/`Decrease`, and native 2D grids.
- **Natural functions and text:** clean public headers without `named` or
  `Call this as` boilerplate, a `text` type alias, `is empty` / `is not empty`
  checks, and `the rest of <text> after <n>` slicing.
- **Narrative prose:** possessive and existential quantities such as
  `They had five minutes left.` and `There were four lanterns.`, story-paced
  ordinal loops, `For the first` / `For the remaining` / `When the fifth
  arrived` branches, and verbatim literary dialogue all lower to the same
  verified Core-7 runtime.
- **Native 2D grids:** declarations such as
  `The grid is a rows by cols grid of zeros.` and reads/writes such as
  `cell row, col of grid` lower to a flat `List<whole number>` plus stride
  metadata in `tc-semantics` -- no new Core-7 opcode.
- **Scale proof:** **1,000 / 1,000 eligible algorithmic problems in
  `#0001–#1379`** in novel-page prose, zero silhouette violations, and
  three-way `tc interp` == static zero-libc ELF64 == `tc_wasm.wasm` parity.
  The 379 excluded problems in that range (paywalled, SQL, Shell,
  concurrency, interactive-judge, and OOP class-design) are recorded in
  `benchmarks/leetcode/ledger.json`.
- **Readable decimals:** shared `std/io.eng` formatting trims trailing
  fractional zeros while keeping at least one digit (`2.0`, `3.14`, `3.1623`,
  `-0.5`) across `tc interp`, static ELF64, and `tc_wasm.wasm`.
- **Shell-ready terminal prose:** `Write` without a newline, `Show error` and
  `Write error` on standard error, and `reached end of input` / `end of input`
  checks that distinguish an empty line from real EOF across `tc interp`,
  static ELF64, and the browser playground.
- **Native operating system module:** pure-English `std/os.eng` exposes
  `argument count`, `argument <index>`, `environment variable`, `current
  directory`, `change directory to`, `path exists`, `is directory`,
  `is executable`, `list directory`, and `exit with code`. Startup `argc`,
  `argv`, and `envp` are captured without a new Core-7 opcode; browser builds
  report safe empty values.
- **Processes, pipelines, and signals:** `find executable` / `resolve command`,
  `run command ... with ...` and custom environments, `capture output of ...`,
  stdin/stdout redirection with replace or append, multi-stage `run pipeline`
  over command-line stages, and `ignore interrupt signal` /
  `restore interrupt signal` through `rt_sigaction`. The interpreter uses safe
  `std::process` host execution; static ELF64 uses `fork`, `execve`, `wait4`,
  `pipe`, `dup2`, `openat`, and `rt_sigaction`; browser builds return safe
  no-ops.
- **Local sibling modules:** `Use helpers.` and `Import helpers.` resolve
  `helpers.eng` next to the importing file across `tc check`, `tc interp`,
  `tc run`, `tc build`, `tc test`, and `tc-lsp`. Circular local imports produce
  a structured `TC-E304` diagnostic instead of recursing.
- **Natural-language gaps closed:** `that` resolves as a discourse anaphor,
  `uppercase of` / `lowercase of` convert ASCII text, `round` / `floor of` /
  `ceiling of` convert decimals to whole numbers, and `raised to` / `to the
  power of` / `square of` / `cube of` lower to existing arithmetic and
  `std/math.eng` powers.
- **Real-world data formats:** pure-English `std/csv.eng` and `std/json.eng`
  with quoted CSV fields, numeric column sums, typed JSON text/number/bool
  extraction, array items, and fragment formatting. Both auto-load and are
  embedded in the WebAssembly playground.
- **Interactive and file prose:** `Ask "..." and store in <var>`,
  `Read a line into <var>`, `Write ... to file ...`, `Read file ... into ...`,
  and zero-boilerplate `std/fs` auto-loading.
- **Usability:** structured `TC-E###` `Where` / `Why` / `Fix` diagnostics,
  `tc check`, `tc test` with natural `Expect`/`Check that` assertions, and a
  tag-driven prebuilt Linux x86_64 release tarball workflow.
- **Hardening:** 10,000-input adversarial fuzz sweeps across native, LSP, and
  WASM; checked text/list bounds; UTF-8-safe tokenization and LSP positions;
  Link Grammar crash guards; **1,200** native tests; zero external crates.

## Eight Novel-Prose Programs

These are complete programs, not pseudo-code. Each sample below was run through
`tc interp`, a static zero-libc ELF64 binary, and `tc_wasm.wasm`; all three
print the exact output shown. The Novel-Page Silhouette Gate reports zero
violations for every sample.

### 1. Fibonacci Sequence with Bounded Overflow

A flowing multi-sentence program that grows a bounded sequence, accumulates a running total, and reports overflow counts.

```text
Start with 1 and 2. Keep generating the next number by adding the previous two numbers together, as long as the new number doesn't exceed 200. For each number in this entire sequence, including the starting two, add it to a running total. Whenever that total goes over 100, subtract 100 from it and count an overflow. At the end, print the final running total and how many overflows happened.
```

Output:

```text
75
3
```

### 2. Two Boxes with Guarded Transfers & Early Stop

A state simulation with guarded moves, an early stop condition, and final balances.

```text
Imagine a red box starting with 5 and a blue box starting with 16. Walk through every number from 1 up to 40. If the number is a multiple of 3, move 4 from the blue box into the red box; otherwise, move 1 from the red box into the blue box. However, if a move would ever cause either box to drop below 5, skip it. Stop immediately as soon as the red box holds more than twice as much as the blue box. Finally, print the number where you stopped, followed by the amounts in the red box and the blue box.
```

Output:

```text
12
15
6
```

### 3. Single Pass Over a List with Swaps & Compaction

One left-to-right pass with adjacent swaps, a swap counter, and in-place removal of divisible values.

```text
Start with the list of numbers 14, 7, 22, 9, 15, 4, and 18. Go through the list from left to right, comparing each number with the one immediately after it. Whenever the left number is larger than the right one, swap their positions and count a swap. After finishing that pass, remove any number from the list that is divisible by 3. Finally, print the remaining numbers in order, followed by the total number of swaps made.
```

Output:

```text
7
14
4
22
5
```

### 4. Prime Finder 2..50 with Implicit Counting

Nested prose loops with a per-candidate flag and a running count; prints each prime and the final total.

```text
Start with a count of 0.
For every candidate from 2 to 50.
The prime is 1.
For every divisor from 2 to candidate minus 1, if candidate modulo divisor is 0, set prime to 0.
If prime is 1, add 1 to count, display candidate.

Show count.
```

Output:

```text
2
3
5
7
11
13
17
19
23
29
31
37
41
43
47
15
```

### 5. Natural 2D Grid Dynamic Programming

Native grid declarations, `cell row, col` access, and `Increase cell` mutation compute the number of monotone paths.

```text
The rows are 3.
The columns are 3.
The grid is a rows by columns grid of zeros.
Set cell 0, 0 of grid to 1.
For every row from 0 to rows minus 1.
For every col from 0 to columns minus 1.
If row is more than 0, increase cell row, col of grid by cell (row minus 1), col of grid.
If col is more than 0, increase cell row, col of grid by cell row, (col minus 1) of grid.

Show cell 2, 2 of grid.
```

Output:

```text
6
```

### 6. N-Queens II (4×4) via Prose Recursion & Backtracking

Unindented recursive search with shared state; counts every safe four-queen placement.

```text
Keep a shared queens as an empty list of whole numbers. Keep a shared safe of 0. Keep a shared total of 0.
To check square at column (a whole number) for row (a whole number). Set safe to 1.
For every prior from 0 to row minus 1.
The other is item prior of queens. If other is column, set safe to 0. The difference is the absolute value of column minus other. The distance is row minus prior. If difference is distance, set safe to 0.

To place from level (a whole number). If level is 4, add 1 to total, then return.
For every candidate from 0 to 3.
Check square at candidate for level. If safe is 1, Place candidate into queens, place from level plus 1, remove the last item from queens.

Place from 0. Display total.
```

Output:

```text
2
```

### 7. Group Anagrams via String Sorting & Signature Matching

Sorts character signatures with pure-English string operations, then groups equal signatures in sorted order.

```text
The text is "eat,tea,tan,ate,nat,bat". The wordslist is split text by ",". The last is the last position of wordslist. The signatures is an empty list of text.
For each word in wordslist.
The signature is sort characters of word. Place signature into signatures.

For every left from 0 to last.
For every right from left to last.
If item right of signatures comes before item left of signatures, swap item left of signatures and item right of signatures, swap item left of wordslist and item right of wordslist.

The group is empty text. The groupcount is 0. The current is empty text. The answers is an empty list of text.
For every position from 0 to last.
The signature is item position of signatures. The word is item position of wordslist. If position is 0, set current to signature, Place word into group, add 1 to groupcount. The same is 1. If signature does not match current, set same to 0. If position is more than 0 and same is 1 and groupcount is more than 0, Place "," into group, Place word into group, add 1 to groupcount. If position is more than 0 and same is 0, Place group into answers, set group to empty text, set groupcount to 0, set current to signature, Place word into group, add 1 to groupcount.

Place group into answers. For each answer in answers, display answer.
```

Output:

```text
bat
tea,ate,eat
nat,tan
```

### 8. Rotting Oranges BFS on a Flattened Grid

A multi-paragraph breadth-first traversal over a flattened grid with queue, distance, and freshness state.

```text
Keep a shared grid holding 2, 1, 1, 1, 1, 0, 0, 1, and 1. Keep a shared distances as a list of 9 zeros. Keep a shared queue as a list of 9 zeros. Keep a shared fresh of 0. Keep a shared count of 0.
For every cell from 0 to 8.
If item cell of grid is 1, add 1 to fresh. If item cell of grid is 2, set item count of queue to cell, add 1 to count.

To spread from node (a whole number). The offsets is a list of -3, 3, -1, and 1. The row is node divided by 3, while the column is node modulo 3.
For every which from 0 to 3.
The offset is item which of offsets. The target is node plus offset. The level is item node of distances plus 1. The open is 1. If which is 0 and row is 0, set open to 0. If which is 1 and row is 2, set open to 0. If which is 2 and column is 0, set open to 0. If which is 3 and column is 2, set open to 0.
If open is 1 and item target of grid is 1.
Set item target of grid to 2. Set item target of distances to level. Set item count of queue to target. Add 1 to count. Decrease fresh by 1.

The head is 0.
Repeat while head is less than count.
The node is item head of queue. Add 1 to head. Spread from node.

The best is 0.
For every cell from 0 to 8.
If item cell of distances is more than best, set best to item cell of distances.

If fresh is more than 0, show -1, otherwise show best.
```

Output:

```text
4
```

Save any example as `program.eng`, then run it directly or compile it to a
standalone binary:

```bash
./target/release/tc interp program.eng
./target/release/tc run program.eng
./target/release/tc build program.eng -o program.elf
./program.elf
```

## Architecture

```text
English text
  -> tc-syntax      segmentation, Link Grammar, clause normalization
  -> tc-semantics   intent gate, discourse, anaphora, English -> typed AST
  -> tc-typeck      modules, generics, monomorphization, Core-7 lowering
  -> tc-ir          Core-7 IR, verifier, formatter, reference interpreter
  -> tc-codegen-x86 Intel syntax, GNU as/ld, static zero-libc ELF64
```

| Crate | Role |
|---|---|
| `tc-lexicon` | Zero-ML OEWN-2025/VerbNet-3.4 evidence, morphology, closed-class words |
| `tc-syntax` | Link Grammar FFI, paragraph/block segmentation, clause normalization |
| `tc-semantics` | Intent gate, discourse/anaphora, clause graph, English-to-AST lowering |
| `tc-typeck` | Module resolution, type checking, generics, Core-7 lowering |
| `tc-ir` | Core-7 IR, verifier, formatter, reference interpreter |
| `tc-codegen-x86` | Intel-syntax assembly, GNU `as`/`ld`, static zero-libc ELF64 |
| `tc-cli` | `tc` command-line driver |
| `tc-lsp` | `std`-only JSON-RPC language server |
| `tc-editor` | `r1-editor` terminal editor and in-process parity runner |

The pipeline is intentionally acyclic. Front ends call the compiler
in-process; they never shell out to `tc`.

## Verification: what is proven

The project separates three different claims instead of conflating them:

| Gate | Scope |
|---|---|
| **1,000 eligible algorithmic MBT programs** | Every eligible algorithmic problem in `#0001-#1379` passes `tc interp`, static zero-libc ELF64, and `tc_wasm.wasm` with identical stdout, zero silhouette violations, and real Core-7 runtime control flow. The 379 non-algorithmic or excluded problems in that range are listed in `benchmarks/leetcode/ledger.json`. |
| **700 differential-oracle cases** | 50 core algorithms, each with 7 deterministic edge cases and 7 seeded-random cases, checked against an independent pure-Python reference on both `tc interp` and native static ELF64. |
| **1,200 native tests** | Workspace tests, std purity gates, interpreter/ELF64 parity, LSP/editor suites, orthogonality matrix, and documentation consistency. |

The first row proves three-way parity on recorded fixtures. It is not, by
itself, evidence of correctness on arbitrary inputs. The second row supplies
that missing evidence: input literals are substituted into genuine writer-prose
programs, the expected output is computed by a reference implementation that
never calls `tc`, and all 700 rendered programs pass the same pure-English and
novel-page silhouette gate used by the MBT corpus. Run it with `make diff-test`.

The release also includes the fixed point of a five-round convergence
campaign: **640 fresh `.eng` programs**, **15,000 disjoint
differential/paraphrase/prose/crash seeds**, and **7 root-cause bugs fixed**
with permanent regressions. Hardening includes 10,000-input adversarial fuzz
sweeps across native, LSP, and WASM, checked text/list bounds, UTF-8-safe
tokenization and LSP positions, and Link Grammar crash guards.

## Execution model and parity

`tc interp` executes verified Core-7 in-process. File effects are confined to
a path-jailed working directory (relative paths only, with `..` traversal
clamped at the root) and execution stops at the default **50,000,000-step**
interpreter budget. The WebAssembly bridge uses a **2,000,000-step** budget.

Native ELF64 output is a real Linux x86_64 process executing machine code. The
editor launches it with a cleared environment inside a freshly created `0700`
private temporary directory and enforces a 5-second wall-clock timeout. This
is process hygiene and clean-environment isolation, not a kernel sandbox or a
seccomp container; a compiled program may issue any raw syscall present in its
Core-7 source.

`tc-editor` parity compares exit code, stdout, and stderr. The `tc-cli` parity
and differential suites additionally compare created-file bytes. Both compare
the same verified Core-7 IR, so they verify backend equivalence rather than
supply an OS security boundary.

Editor presets (`F2`) use the strict Core/Type-level English dialect: typed
declarations, explicit `Put`/`Let`/`Set`/`Transfer`, indented function bodies,
and direct `Return`. The WebAssembly examples and the 1,000 eligible
algorithmic LeetCode MBT programs instead use unindented writer prose
(`Start with ...`, `Print ...`, `For each ...`). Both styles lower through the
same Core-7 pipeline and pass exact interpreter/ELF64 parity; they differ in
surface syntax, not backend semantics.

Native builds parse with the vendored Link Grammar 5.13.2 dictionary. The
`wasm32` playground uses the deterministic closed-class fallback because the
native C library is unavailable in the browser. The automated
`native_and_closed_class_fallback_lower_and_run_identically` suite compiles 27
representative programs -- including all eight README samples -- through both
paths and asserts identical Core-7 IR and runtime stdout.

## Hard properties

- **100% Rust `std`-only workspace** -- all nine local `tc-*` crates have zero
  crates.io dependencies and zero checksums in `Cargo.lock`.
- **Zero ML** -- no models, embeddings, neural runtimes, or statistical weight
  files.
- **Zero network** -- builds and tests run fully offline.
- **Static zero-libc generated target** -- every compiled `.eng` program is an
  ELF64 x86_64 executable with raw Linux syscalls, no `libc`, no `PT_INTERP`,
  and no `PT_DYNAMIC`. The host tools `tc`, `tc-lsp`, and `r1-editor` are
  ordinary dynamic Linux executables because they load the LGPL Link Grammar
  shared library; see `THIRD_PARTY_NOTICES.md`.
- **No new Core-7 opcodes for convenience features** -- grids, strings, lists,
  maps, and I/O live in typed lowering or `std/*.eng`, not in the IR.

## Build Requirements

- Linux x86_64
- Rust 1.85+ with edition 2024 support
- GNU `make`, `as`, and `ld` from binutils
- optional, for the browser playground: the `wasm32-unknown-unknown` target
- vendored CMU Link Grammar 5.13.2 under `vendor/link-grammar/`
- Python 3 for the optional Zed helper, MBT harness, and differential oracle
- no network access is required; all builds and tests run with
  `CARGO_NET_OFFLINE=true`

## Scope & Verification Note

`tc_r1` is classified as a **general-purpose English compiler with general NL
understanding**. English source is interpreted as English: discourse
structure, narrative context, intent, anaphora, quantification, and
computational directives are analyzed by the frontend, while executable
meaning is lowered to deterministic Core-7 IR. Interpreter/ELF64 parity
verifies backend equivalence: the same lowered Core-7 IR must produce
identical exit status, stdout, stderr, and file effects in the reference
interpreter and static x86_64 binary. Backend parity is a verification
guarantee, not a replacement for English-language understanding. The
alpha-preview coverage boundary is explicit in
[TC_ENGLISH_SPEC.md](docs/TC_ENGLISH_SPEC.md) and
[CORE_LIMITS.md](docs/CORE_LIMITS.md).

## English standard library

`Use io.`, `Use list.`, `Use alloc, core, and string.`, and the other `std/`
imports are resolved automatically after the importing file's directory and
any `-I` directories. Classic `Import io.` remains valid. The resolver checks
`TC_STD_DIR`, walks up from `/proc/self/exe`, and falls back to the repository
`std/` directory for `cargo test`. Transitive imports are loaded with cycle
detection.

```text
std/core.eng     Option, Result, panic, assert_true, mem_zero, mem_eq
std/alloc.eng    reusable-block free-list heap over Linux pages
std/io.eng       Say/Show/Print/Display/Write formatting, stderr, and byte-safe stdin
std/string.eng   growable TcString with a final zero byte
std/list.eng     generic List of T: push, pop, get, set, sort, free
std/fs.eng       File handles plus save/display/delete/exists helpers
std/math.eng     sqrt, abs, min, max, pow, round/floor/ceiling, clamp
std/map.eng      IntMap of V and StrMap of V with linear probing
std/csv.eng      quoted CSV rows, cells, numbers, and column sums
std/json.eng     JSON text/number/bool/key/array extraction and formatting
std/os.eng       arguments, environment, paths, processes, pipelines, signals, and exit codes
```

All eleven modules pass the Version 2 pure-English readability gate. The
frontend auto-loads `std/io` as a prelude plus `std/list`, `std/string`,
`std/math`, `std/fs`, `std/csv`, `std/json`, and `std/os` when their everyday
forms are used, and lowers every
WordNet/VerbNet `Emit` concept (`Print`, `Show`, `Display`, `Output`, `Say`,
`Report`) without requiring `Use io.`.

## Tooling

- **`tc`** -- builds, runs, interprets, checks (`tc check`), tests
  (`tc test`), traces, and paraphrases English programs. Errors use stable
  `TC-E###` `Where`/`Why`/`Fix` blocks. `tc --version` prints
  `tc_r1 0.2.0-alpha-preview`; `tc --audit` reports exact lexicon counts;
  `tc --selftest` runs the full verify/interpret/compile/execute self-check.
- **`r1-editor`** -- native `std`-only terminal editor with in-process
  diagnostics, Core-7 trace, paraphrase echo, eight strict-dialect presets
  (`F2`), and native-ELF parity runs in a private `0700` temporary directory.
  Parity compares exit code, stdout, and stderr. It uses raw `termios` and
  restores the terminal through RAII and a panic hook.
- **`tc-lsp`** -- `std`-only JSON-RPC language server with live diagnostics,
  hover provenance, completion, go-to-definition, document symbols, and
  compiler-emitted semantic tokens for novel-style typography.
- **Zed integration** -- fully offline, zero-AI settings and a
  `tc-eng-extension` with semantic-token rules. Install with
  `./editors/zed/install_zed_config.sh`.

## Commands

```bash
make build       # cargo build --workspace
make release     # cargo build --workspace --release
make test        # build + cargo test --workspace
make lint        # cargo clippy --workspace --all-targets -- -D warnings
make fmt-check   # cargo fmt --all -- --check
make audit       # zero-ML, 9 local tc-* crates only, generic home-path scan
make selftest    # verify + interpret + compile + execute + differential check
make diff-test   # 50-algorithm, 700-case oracle (after make release)
make mbt         # full 1,000/1,000 eligible-program LeetCode MBT suite
make web         # build wasm32 playground and stage web/site/tc_wasm.wasm
make wasm-test   # smoke-test CSV, JSON, clean floats, and TC-E codes in tc_wasm.wasm
make clean       # cargo clean (native and wasm workspaces)
```

The GitHub Actions CI runs formatting, clippy with warnings denied, an offline
workspace build, the full native suite, the zero-dependency audit, compiler
audit/selftest, a reproducible static ELF64 check with **0 `PT_INTERP`** and
**0 `PT_DYNAMIC`**, and a Rust 1.85 MSRV job. Cargo and target caches are
restored per job. A separate MBT workflow runs the differential oracle plus a
stratified 50/1,000 sample on every push and pull request, and the complete
1,000/1,000 eligible-program suite on push to `main`, nightly, and on demand.
The pages workflow builds the wasm32 playground and deploys `web/site` to
GitHub Pages.

## Documentation

Project and agent documents:

- [Engineering contract for coding agents](AGENTS.md)
- [English authoring skill guide](SKILL.md)
- [Architecture manifest and roadmap](MANIFEST.md)
- [Local development, testing & feedback guide](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

Language and verification references:

- [English language specification](docs/TC_ENGLISH_SPEC.md)
- [Core limits catalog](docs/CORE_LIMITS.md)
- [Convergence limits catalog](docs/CONVERGENCE_LIMITS.md)
- [Vocabulary and grammar coverage audit](docs/COVERAGE_AUDIT.md)
- [LeetCode MBT report](docs/LEETCODE_MBT_REPORT.md)
- [Convergence final report](docs/CONVERGENCE_FINAL_REPORT.md)

## License

Copyright (c) 2026 Ponvasanth. All Rights Reserved.

Permission is granted to view this repository, clone it, build it locally,
and run its test suites strictly for personal, non-commercial evaluation and
educational inspection. No permission is granted to copy, modify, merge,
publish, distribute, fork for redistribution, sublicense, or use this software
or its documentation commercially, in whole or in part, without prior written
permission from the copyright holder.

Third-party components are listed in `THIRD_PARTY_NOTICES.md`; the vendored
Link Grammar license text is in `vendor/link-grammar/LICENSE`.
