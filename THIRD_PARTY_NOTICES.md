# Third-Party Notices

`tc_r1` itself is proprietary and All Rights Reserved; see `LICENSE`. The
following third-party assets are used or referenced by the repository. The
canonical license text for each asset governs its use.

## CMU Link Grammar 5.13.2

- **Location:** `vendor/link-grammar/`
- **License:** LGPL-2.1-or-later
- **License text:** `vendor/link-grammar/LICENSE`
- **Upstream:** <https://github.com/opencog/link-grammar>
- **Use:** unmodified vendored parser library dynamically linked as the shared
  library `liblink-grammar.so.5` by the Rust compiler front end (`tc`,
  `tc-lsp`, `r1-editor`, and the test binaries). It is **not** statically
  linked into those proprietary binaries, and it is **not** linked into the
  generated static zero-libc ELF64 programs.
- **Relinking:** the shared library is
  `vendor/link-grammar/lib/liblink-grammar.so.5.13.2`. End users may replace
  or relink it with any compatible LGPL-2.1-or-later build that exposes the
  same `liblink-grammar.so.5` soname and ABI; no rebuild of the proprietary
  compiler binaries is required.
- **Build wiring:** `crates/tc-syntax/build.rs` resolves the library from
  `CARGO_MANIFEST_DIR`, emits `-L native=vendor/link-grammar/lib` and
  `-l dylib=link-grammar`, and embeds `$ORIGIN`-relative run paths for the
  Cargo target layouts and for the packaged `bin/<tool>` layout. The release
  workflow copies the complete `vendor/link-grammar/` tree next to `bin/` in
  the tarball, so `bin/tc` resolves `../vendor/link-grammar/lib` at runtime
  without `LD_LIBRARY_PATH`.

## Open English WordNet (OEWN) 2025

- **Location:** raw data is read read-only from the goldmines sandbox; generated
  tables live in `crates/tc-lexicon/src/generated/`.
- **License:** CC-BY-4.0
- **License text:** <https://creativecommons.org/licenses/by/4.0/legalcode>
- **Provenance:** `goldmines/PROVENANCE.md`
- **Use:** provenance-backed WordNet lemmas, synsets, and semantic concepts.

## VerbNet 3.4

- **Location:** raw data is read read-only from the goldmines sandbox; generated
  tables live in `crates/tc-lexicon/src/generated/`.
- **License:** CC-BY-4.0
- **License text:** <https://creativecommons.org/licenses/by/4.0/legalcode>
- **Provenance:** `goldmines/PROVENANCE.md`
- **Use:** provenance-backed VerbNet classes, frames, and predicates.

## Zed Extension API (`zed_extension_api`)

- **Location:** `editors/zed/tc-eng-extension/` (standalone; not a `tc_r1`
  workspace member).
- **License:** Apache-2.0
- **License text:** <https://www.apache.org/licenses/LICENSE-2.0>
- **Upstream:** <https://github.com/zed-industries/zed>
- **Use:** Zed development-extension scaffold that launches `tc-lsp`.
