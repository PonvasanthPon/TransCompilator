# Changelog

All notable changes to `tc_r1` are recorded here. The project follows a
human-readable version history; release tags are SemVer-compatible.

## [Unreleased]

### Added

- Pure-English `std/csv.eng` and `std/json.eng` with quoted CSV fields,
  numeric column sums, typed JSON extraction, array items, fragment
  formatting, auto-loading, and WebAssembly embedding.
- Pure-English `std/os.eng` with command-line arguments, environment
  variables, working directory changes, path/directory/executable checks,
  sorted directory listings, and process exit codes. Startup `argc`, `argv`,
  and `envp` are captured by `_start` and the reference interpreter without a
  new IR opcode; browser builds report safe empty values.
- Shell-ready terminal prose: `Write` without a newline, `Show error` and
  `Write error` on standard error, and `reached end of input` / `end of input`
  EOF checks that distinguish an empty line from real end of input.
- Natural-language gaps closed: `that` resolves as a discourse anaphor,
  `uppercase of` / `lowercase of` convert ASCII text, `round` / `rounded` /
  `floor of` / `ceiling of` convert decimals to whole numbers, and
  `raised to` / `to the power of` / `square of` / `cube of` lower to existing
  arithmetic and `std/math.eng` powers.
- `tc interp` and `tc run` forward trailing arguments after `--` to
  `argument count` and `argument <index>`, matching static ELF64 behavior.
- Pure-English process control in `std/os.eng`: PATH command resolution,
  `run command ... with ...` and custom environments, stdout capture,
  stdin/stdout redirection with replace or append, multi-stage pipelines over
  command-line stages, and `ignore interrupt signal` / `restore interrupt
  signal` through `rt_sigaction`. The interpreter uses safe `std::process`
  host execution; static ELF64 uses the real syscalls; browser builds return
  safe no-ops.
- Local sibling `.eng` module imports are resolved across `tc check`,
  `tc interp`, `tc run`, `tc build`, `tc test`, and `tc-lsp`, with structured
  `TC-E304` circular-import diagnostics.
- Natural `Ask`/`Read a line` stdin prose and zero-boilerplate
  `Write`/`Save`/`Read file` prose with `std/fs` auto-loading.
- Structured `TC-E###` `Where`/`Why`/`Fix` diagnostics, `tc check`, and
  `tc test` with natural `Expect`/`Check that` assertions.
- Tag-driven `.github/workflows/release.yml` packaging a stripped Linux
  x86_64 tarball with all eleven `std/*.eng` modules, vendor assets, license,
  and checksum.
- Independent 50-algorithm, 700-case differential oracle in
  `scripts/run_differential_oracle.py`, with a pure-Python reference and
  exact `tc interp` + static ELF64 parity (`make diff-test`).
- GitHub Actions MBT workflow: the differential oracle and a deterministic
  50/1,000 stratified sample on push/pull request, plus the complete
  1,000/1,000 suite on push, nightly, and manual dispatch.
- Rust 1.85.0 MSRV job and cross-document version/lexicon/test-count
  consistency tests.
- Pure-Rust ELF64 header verification in `tc-editor`, private `0700` per-run
  directories with RAII cleanup, bounded child stdout/stderr capture, and
  non-blocking stdin writes.
- `#![forbid(unsafe_code)]` across the seven non-FFI crates, with the Link
  Grammar and terminal-ioctl boundaries remaining explicitly documented.
- CSV/JSON playground preset and a dedicated structured `TC-E###` code badge.
- Cargo target caching and explicit `PT_INTERP`/`PT_DYNAMIC` checks in CI.
- Plural `are` agreement across writer declarations, conditions, `where`
  bindings, and paraphrase lowering.
- Clean decimal output that trims trailing fractional zeros while retaining at
  least one digit (`2.0`, `3.14`, `3.1623`, `-0.5`).
- Audited the `std/io.eng` synonym wrappers and retained the 12 typed
  `show_*`, `print_synonym_*`, and `display_*` aliases because explicit
  `Import io.` dispatch still resolves those names directly.
- Native Link Grammar vs. closed-class fallback equivalence suite covering 27
  representative programs, including all eight README samples.
- Interactive Learning & Reference Hub at `web/site/learn.html`: four parts,
  28 chapters, 59 live examples, 25 exercises, filterable phrase tables,
  `localStorage` progress, and a Playground handoff. Every example and
  exercise solution is executed on `tc_wasm.wasm` by
  `scripts/verify_learn_examples.py`.
- Learn Hub systems chapter and reference coverage for `that`, ASCII case
  conversion, rounding and powers, `Write`/standard error, EOF detection, the
  `os` module, process spawning, stdout capture, redirection, pipelines,
  signal control, and local sibling modules.
- Narrative-prose chapter and reference tables covering possessive and
  existential quantities, story-paced loops with ordinal bounds, range and
  arrival branches, and verbatim literary dialogue. `learn-data.json?v=6` accompanies
  the `tc-playground-v17` cache.
- Service Worker cache bumped to `tc-playground-v17` with the Learn Hub assets
  precached for offline reading and execution.
- Learn Hub editorial pass: calm sidebar hierarchy, versioned progress storage
  with a reset control, breadcrumb-level Prev/Next links, light table headers,
  auto-sized single-frame example/exercise cards, and softened inline code.
- Learn Hub layout hotfix: full-bleed topbar and flush-left desktop sidebar,
  a touch-friendly mobile header with a proper 36px menu button, and mobile
  table wrapping that removes right-edge clipping.
- Learn Hub curriculum rewrite: a language-only W3Schools-style tutorial and
  reference covering syntax, output, comments, variables, pronouns, types,
  operators, conditions, loops, lists, maps, grids, input, functions,
  recursion, modules, files, CSV, JSON, and testing. Compiler-architecture
  chapters and epigraphs were removed.
- Native suite expanded to **1,194 tests**.
- Natural prose ergonomics: `text` is accepted as a public function type,
  public headers can omit `named` and `Call this as`, auto-derived phrase
  patterns preserve literal articles, `is empty` / `is not empty` work on
  tracked text, and `the rest of <text> after <n>` slices to the text end.
- Live-prose shell forms: `to answer a line of text` parameters, compound
  `Start with x as value and y as value` declarations, multi-value
  `is "a", "b", or "c"` conditions, `Trim x into y` destination binding,
  one-line multi-action branches, `continue`, and multi-paragraph infinite
  loop/function bodies. Explanatory build prose is now omitted without
  hijacking words such as `die`, `leave`, `send`, or `return`.
- Learn Hub coverage for the new forms. `learn-data.json?v=8` accompanies
  the `tc-playground-v19` cache.
- Narrative-prose lowering: post-nominal `left`/`remaining` and transitive
  `break <noun>` no longer masquerade as computational keywords; possessive
  and existential quantities bind to ordinary locals; `As each`/`With every`/
  `Through every` story loops resolve ordinal bounds, `the last` resolves to
  the matching quantity, range and arrival branches lower to runtime `If`
  nodes, and speech-attributed quotations lower to verbatim `Show` output.
- Highlight spans now retain terminal sentence punctuation, so omitted prose
  comments never leave an orphaned period on caret lines.

### Changed

- Generalized the `make audit` home-path check to scan all tracked text files
  and removed personal-path witness strings.
- Clarified the evaluation-only permission clause in `LICENSE`, `README.md`,
  and `CONTRIBUTING.md`.
- Tightened `README.md` to ~500 lines while preserving the eight verified
  novel-prose samples and the unrestricted-English target.
- Documented the execution model honestly: `tc interp` uses a path-jailed
  working directory and a 50,000,000-step budget, native ELF64 runs in a
  clean-environment `0700` temp directory, browser WebAssembly uses
  2,000,000 steps, and editor parity compares exit status/stdout/stderr while
  CLI parity also compares created-file bytes.
- Clarified LGPL-2.1+ relinking: Link Grammar is a replaceable shared library
  in the host tools and is not linked into generated static zero-libc ELFs.
- Reframed `CONTRIBUTING.md` as a local development, testing, and feedback
  guide under the current All Rights Reserved evaluation license.
- Removed the generated duplicate `web/site/leetcode_problems.json` from git;
  `make web` and the Pages workflow regenerate it from `benchmarks/leetcode/`.
- Qualified the 1,000-program MBT metric as 1,000 of 1,000 eligible
  algorithmic problems in `#0001–#1379`, with 379 exclusions recorded in the
  ledger.

### Fixed

- Restored Rust 1.85 compatibility by rewriting post-1.85 let-chain
  expressions as nested conditions.
- The editor runner no longer blocks before its timeout when a child ignores
  large stdin, and infinite output is capped at 1 MiB per stream with a clear
  truncation marker.
- Build, timeout, execution, and panic paths now remove private per-run temp
  directories through RAII instead of leaking predictable `/tmp` files.
- ELF64 static checks no longer depend on locale-sensitive `readelf` text.
- `the absolute value of <expression>` now binds the full additive expression,
  so `the absolute value of column minus other` is `abs(column - other)`.
- `where <name> are <expression>` bindings now lower exactly like `is`.

## [0.2.0-alpha-preview] — 2026-11-30

Second preview: a browser playground, a fully crawlable 1,000-program corpus,
and a substantially broader writer-prose grammar.

### Added

- **WebAssembly Playground PWA** in `web/tc-wasm`: zero external crates,
  `tc_eval` + `tc_highlight`, live novel-page typography, offline Service
  Worker cache, installable manifest, and static zero-libc wasm execution.
- **Crawlable public corpus**: `llms.txt`, `robots.txt`, `sitemap.xml`, a
  JavaScript-free `/problems/` catalog, 1,000 standalone problem pages, and
  HTML/Markdown chunk bundles.
- **SEO/AEO surface**: canonical URLs, Open Graph/Twitter cards, a 1200×630
  social card, and validated JSON-LD graphs for the homepage, About essay,
  catalog, and every problem page.
- **User-authored About essay** with book-serif editorial typography and a
  strict seven-color visual system.
- **Native 2D grid prose**: `The <name> is a <rows> by <cols> grid of zeros.`,
  `Start with ... called <name>.`, `Keep a shared <name> as ...`,
  `cell <row>, <col> of <grid>`, long-form `the cell at row ..., column ...`,
  and `Set`/`Increase`/`Decrease` cell mutation. Grids lower to a flat
  `List<whole number>` plus a hidden stride binding in `tc-semantics` — no new
  Core-7 opcode.
- **Writer-prose upgrades**: unindented prose loops, multi-action
  `Otherwise, if` branches, natural list/string/map/bitwise prose, unindented
  recursive functions with shared state, inline shared initializers, flowing
  multi-sentence paragraph blocks, list-item `Increase`/`Decrease`, and inline
  `stop` loop-break handling.
- **Hardening regressions** for empty lists/text, negative loop bounds,
  out-of-range list and character access, division by zero, map growth beyond
  initial capacity, and adversarial parser/tokenizer fuzzing.

### Changed

- Set the release version to `0.2.0-alpha-preview` across Cargo, CLI, LSP,
  editor, Zed manifests, WebAssembly bridge, playground, and documentation.
- Replaced the About page's blank canvas with Ponvasanth's origin essay and
  added a full-bleed editorial reading layout.
- Added CSS cache-busting (`style.css?v=7`) and Service Worker cache
  `tc-playground-v9`.
- Expanded the LeetCode MBT corpus to **1,000 solved programs** (`#0001–#1379`)
  in novel-page prose with the Novel-Page Silhouette Gate at zero violations.
- Preserved deterministic three-way parity (`tc interp` == static ELF64 ==
  WebAssembly) and IR runtime honesty across the corpus.

### Fixed

- `character <pos> of <text>` now performs a checked text access instead of
  reading past a string buffer; the final NUL exactly at length remains a
  valid, deterministic sentinel read.
- Tokenization no longer splits a two-byte operator pair across a multi-byte
  UTF-8 character boundary.
- Empty text/list behavior, negative range loops, missing map keys, and
  out-of-range list access now resolve deterministically without crashes.
- About-page metadata, sitemap/llms indexing, and Google Search Console
  verification remain intact.

### Security

- Root `Cargo.lock` remains exactly nine local `tc-*` packages with zero
  sources and zero checksums; `web/tc-wasm` uses local path crates only.
- FFI remains isolated to Link Grammar and terminal ioctl boundaries with
  `// SAFETY:` documentation.
- No external crates, models, network runtime, or whole-program evaluators.

---

## [0.1.0-alpha-preview] — 2026-11-24

First public preview of the `tc_r1` compiler and toolchain.

### Added

- **Nine-crate `std`-only Rust workspace** with zero external crates in the
  root `Cargo.lock`.
- **Core-7 IR** with typed values, memory, control flow, functions, aggregates,
  raw syscalls, traps, a verifier, formatter, and byte-accurate reference
  interpreter.
- **Static zero-libc x86_64 ELF64 backend** using Intel-syntax emission, GNU
  `as`, and static `ld`.
- **English frontend** built on vendored CMU Link Grammar 5.13.2:
  segmentation, clause normalization, three-way intent classification,
  discourse/anaphora tracking, compositional `where`/`Given`/`then` graphs,
  quantifiers, and natural expression parsing.
- **Provenance-backed lexicon**: OEWN-2025 WordNet rows, VerbNet 3.4 frames,
  irregular morphology, and closed-class words.
- **Eight pure Version 2 English `std/*.eng` modules**: `core`, `alloc`, `io`,
  `string`, `list`, `fs`, `map`, and `math`.
- **`r1-editor`** native `std`-only terminal editor with in-process compiler
  bridge, presets, trace/paraphrase/IR panes, and interpreter/ELF64 parity.
- **`tc-lsp`** native `std`-only JSON-RPC language server with diagnostics,
  hover, completion, definition, document symbols, and semantic tokens.
- **Zed integration** with an offline zero-AI dev extension, `Liberation Serif`
  novel typography, semantic-token highlighting, and five `tc:` tasks.
- **Verification suite**: 1,054 tests at that release, covering CLI, semantics,
  stdlib, LSP, editor, orthogonality, human-English battle tests,
  interpreter/ELF64 parity, and pure-English gates.
- **Project documents**: `AGENTS.md`, `SKILL.md`, `MANIFEST.md`,
  `CONTRIBUTING.md`, and this changelog.

### Changed

- Rewrote all eight `std/*.eng` modules in natural, casual human English while
  preserving every public function name, `Phrase:` signature, `Call this as`
  alias, record field, parameter type, and return type.
- Replaced the default MIT license with **All Rights Reserved**:
  `Copyright (c) 2026 Ponvasanth. All Rights Reserved.`
- Set the release version to `0.1.0-alpha-preview` across Cargo, CLI, LSP,
  editor, Zed manifests, and documentation.
- Consolidated duplicated top-level parsing helpers into `textutil`, removed
  the duplicated std-directory locators, and deleted unused frame variants.
- Replaced reachable production `unwrap`/`expect` calls with explicit error
  paths in the type checker, semantics frame lowering, CLI, editor runner, and
  syntax segmenter.
- Documented all FFI boundaries with `// SAFETY:` comments.
- Finalized portable paths, `.gitignore`, third-party notices, and lean
  release/relink tooling.

### Fixed

- Runtime-first semantic fixes for contractions, casual openers, comparison
  synonyms, ranges, fractions, list paraphrases, string output, state names,
  narrative omission, and transfer direction.
- Parser and lowering edge cases around empty loop bodies, unresolved anaphora,
  trailing prose, block segmentation, and exact source spans.
- Stdlib formatting, parsing, allocator alignment/coalescing, generic list
  sorting, maps, and file descriptor lifecycles.
- LSP diagnostics and Zed semantic-token behavior for `.eng` prose.

### Security

- Offline build and test policy enforced with `CARGO_NET_OFFLINE=true`.
- No network, browser, HTML, ML, or model runtime in workspace crates.
- Static output binaries use raw Linux syscalls and require no libc or dynamic
  loader.
- Vendored Link Grammar and generated linguistic tables retain their original
  licenses and provenance.

### Known limitations

- English frontend only; multilingual packs are planned in `MANIFEST.md`.
- x86_64 Linux only; ARM64, C17, Python, and assembly/object targets are
  planned.
- `0.1.0-alpha-preview` is an evolving grammar surface, not a stable language
  specification.
- The standard library is intentionally small; runtime `Set`, `Stack`, `Queue`,
  word splitting, and indexed removal are planned for `0.2.0-alpha`.
- Some prose constructs are intentionally rejected with structured diagnostics
  rather than guessed; see `docs/CONVERGENCE_LIMITS.md`.
- The repository is All Rights Reserved, not open source.

---

## Versioning policy

- `0.1.x-alpha-preview` — preview fixes and documentation.
- `0.2.0-alpha` — runtime collections and broader std algorithms.
- `0.3.0-beta` — multi-target backends and the first non-English frontend.
- `1.0.0` — stabilized multilingual Core-7 contract and module ecosystem.

See `MANIFEST.md` for the architectural roadmap.
