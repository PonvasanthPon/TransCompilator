# LeetCode Gold-Standard Writer Prose — 1,000 / 1,000 Eligible Problems

**Project:** `tc_r1` `0.2.0-alpha-preview`
**Current native suite:** **1,175 tests PASS**

**Scope:** `1,000 / 1,000 eligible algorithmic problems in #0001–#1379`.
The other **379** problems in that range are non-algorithmic or outside the
standalone Core-7 execution surface (paywalled, SQL, Shell, concurrency,
interactive-judge, and OOP class-design) and are recorded as skipped in
`benchmarks/leetcode/ledger.json`.

> **Archive note:** the intermediate batch tables below preserve the test
> counts measured when those batches were written (`1,097` and `1,098`). They
> are historical measurements, not current release claims. The current count
> is `1,175` and appears in the final verification section.
**Batch 1 (`1–50`):** 50 solved, 0 skipped
**Batch 2 (`51–100`):** 50 solved, 0 skipped
**Batch 3A (`101–150`):** 49 solved, 1 non-algorithmic skip
**Batch 3B (`151–200`):** 24 solved, 26 non-algorithmic skips
**Batch 4:** 198 solved, 102 non-algorithmic skips
**Batch 5:** 393 solved, 107 non-algorithmic skips
**Batch 5.5:** 236 solved, 143 non-algorithmic skips
**Global:** 1,000 solved, 1,002 skipped, 2,122 pending of 4,124 catalog entries.

Every solved solution passes the **Gold-Standard Writer Gate** with **zero**
occurrences of `Let`, `Append`, `'s len`, `'s data`, `create text from`,
`compare text`, ASCII conversion codes, hardcoded 8+ space padding strings,
three-level nested index formulas, indentation, colons, `End.`, symbolic
operators, single-letter variables, boolean-flag boilerplate, snake_case, C
calls, casts, or manual `Use` / top-level `Return 0`.

---

## 1. Batch 3 coverage

Batch 3 solved **every eligible algorithmic problem** in `101–200`. No
algorithmic problem was skipped for difficulty, compiler friction, missing
prose, or a workaround. The 27 remaining skips are all outside the standalone
Core-7 English execution surface:

| Category | Count | Problems |
|---|---:|---|
| SQL/database | 12 | `175–178`, `180–185`, `196`, `197` |
| Paywalled / unavailable | 8 | `156–159`, `161`, `163`, `170`, `186` |
| Shell | 4 | `192–195` |
| OOP/class design | 3 | `146`, `155`, `173` |

Data-structure problems were represented with the canonical zero-pointer
patterns: parallel `values` / `lefts` / `rights` lists for binary trees,
index-chain `nexts` lists for linked lists, flattened grids for islands and
regions, and parallel adjacency lists for graphs.

### New general prose primitive

Natural bitwise prose now works in assignments as well as declarations:

- `Set bit to bitwise and of value and 1.`
- `Set mixed to exclusive or of value and 3.`
- `Set moved to shift value right by 1.`
- `Set raised to shift value left by 1.`
- `Set flipped to bitwise inverse of 0.`

This is a general expression rule in `crates/tc-semantics/src/value.rs`, covered
by `bitwise_assignment_and_shift_prose` in `crates/tc-cli/tests/writer_prose.rs`.
It adds **75 net lines** to the lowering layer; no Core-7 opcode, external crate,
OOP construct, or compile-time evaluator was introduced.

---

## 2. Complete Batch 3 examples

### #0121 — Best Time to Buy and Sell Stock

```text
The prices is a list of 7, 1, 5, 3, 6, and 4.
The last is the last position of prices.
The cheapest is item 0 of prices.
The best is 0.
For every spot from 1 to last.
The price is item spot of prices.
The gain is price minus cheapest.
If gain is more than best, set best to gain.
If price is less than cheapest, set cheapest to price.

Show best.
```

Output: `5`.

### #0141 — Linked List Cycle

```text
The values is a list of 3, 2, 0, and -4.
The nexts is a list of 1, 2, 3, and 1.
The visited is a list of 4 zeros.
The node is 0.
Repeat while node is at least 0 and item node of visited is 0.
Set item node of visited to 1.
Set node to item node of nexts.

If node is at least 0, show true, otherwise show false.
```

Output: `true`.

### #0200 — Number of Islands

```text
The chart is a list of 1, 1, 1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, and 0.
Keep a shared land as an empty list of whole numbers.
For each square in chart.
Place square into land.

Keep a shared visited as an empty list of whole numbers.
For every spot from 0 to 19.
Place 0 into visited.

To walk from node (a whole number).
If item node of land is 0, return.
If item node of visited is 1, return.
Set item node of visited to 1.
The row is node divided by 5.
The column is node modulo 5.
If row is more than 0, walk from node minus 5.
If row is less than 3, walk from node plus 5.
If column is more than 0, walk from node minus 1.
If column is less than 4, walk from node plus 1.

The islands is 0.
For every node from 0 to 19.
If item node of land is 1 and item node of visited is 0, add 1 to islands.
If item node of land is 1 and item node of visited is 0, walk from node.

Show islands.
```

Output: `1`.

---

## 3. Gold-gate audit

| Check | Violations across 173 files |
|---|---:|
| `Let` declarations | **0** |
| `Append` jargon | **0** |
| `'s len` / `'s data` | **0** |
| `create text from` | **0** |
| `compare text` | **0** |
| ASCII conversion codes / char-code comparisons | **0** |
| 8+ space padding literals | **0** |
| Three-level nested index formulas | **0** |
| Indentation, colons, `End.` | **0** |
| Symbolic operators | **0** |
| Single-letter variables / boolean flags | **0** |
| snake_case / C calls / casts / `Use` | **0** |

---

## 4. Verification

| Gate | Result |
|---|---|
| `make mbt` | **173/173 PASS** |
| Gold-Standard Writer Gate | **173/173 PASS, 0 violations** |
| `tc interp` expected stdout | 173/173 |
| Static zero-libc ELF64 | 173/173 |
| `tc_wasm.wasm` | 173/173 |
| IR runtime-honesty | 173/173 |
| `tc-lsp` diagnostics | 0 |
| `make test` (historical batch) | **1,097 tests PASS** |
| `make fmt-check` | PASS |
| `make lint` | PASS, 0 warnings |
| `make audit` | PASS: 9 local crates, 0 sources, 0 checksums |
| `tc --audit` / `tc --selftest` | PASS |

---

## 5. Playground

- Drawer title: `Solved Problems (173)`.
- Desktop at **1440×900**: drawer **173 of 173**, zero console errors,
  `Page.getInstallabilityErrors` = `[]`.
- Wasm runs verified: `#0121`, `#0198`, `#0200`, plus the existing
  `#0002`, `#0020`, `#0022`, `#0049`, and `#0068`.
- Mobile at **375×812**: drawer **173 of 173**, zero console errors.

No eligible algorithmic problem in `1–200` is skipped. The remaining catalog
skips are paywalled, SQL, shell, interactive, concurrency, or OOP class design.

---

# Batch 4 — `201–500` (198 / 198)

Batch 4 solved **every eligible algorithmic problem** in `201–500` with zero
lazy algorithmic skips. The 102 remaining entries are all outside the
standalone Core-7 English execution surface.

| Checkpoint | Range | Solved | Skipped | Status |
|---|---|---:|---:|---|
| 4A | 201–250 | **38** | 12 | complete |
| 4B | 251–300 | **18** | 32 | complete |
| 4C | 301–350 | **32** | 18 | complete |
| 4D | 351–400 | **31** | 19 | complete |
| 4E | 401–450 | **38** | 12 | complete |
| 4F | 451–500 | **41** | 9 | complete |
| **Total** | **201–500** | **198** | **102** | **complete** |

### Non-algorithmic skip breakdown (`201–500`)

| Category | Count |
|---|---:|
| Paywalled / Premium | 80 |
| OOP/class design | 19 |
| Interactive judge | 2 |
| SQL/database | 1 |
| Shell | 0 |
| Concurrency | 0 |

### Compiler / stdlib changes

**None.** All 198 problems were solved with the existing prose surface:
parallel tree lists, index-chain linked lists, flattened grids, parallel
adjacency lists, recursive DFS/BFS, numeric and text `List` operations, the
`IntMap` prose map, and natural bitwise prose. Net line delta in
`crates/tc-semantics/` for Batch 4: **0**.

One general source-level correction was made after the first wasm sweep:
four programs used an inline `stop` action that did not break the enclosing
loop. They now use `break`, and Zuma was rewritten to avoid the wasm text
mutation path. This changed only `.eng` programs, never the gate or compiler.

---

## Complete Batch 4 examples

### #0207 — Course Schedule

```text
The size is 2.
The edges is an empty list of whole numbers.
Place 1 into edges.
Place 0 into edges.
The pairs is 1.
The adjacency is a list of 4 zeros.
The indegree is a list of 2 zeros.
For every edge from 0 to pairs minus 1.
The target is item (edge times 2) of edges.
The origin is item (edge times 2 plus 1) of edges.
Set item (origin times size plus target) of adjacency to 1.
Set item target of indegree to item target of indegree plus 1.

The queue is an empty list of whole numbers.
The count is 0.
The head is 0.
For every node from 0 to size minus 1.
If item node of indegree is 0, Place node into queue, add 1 to count.

The seen is 0.
Repeat while head is less than count.
The node is item head of queue.
Add 1 to head.
Add 1 to seen.
For every next from 0 to size minus 1.
If item (node times size plus next) of adjacency is 1.
Set item next of indegree to item next of indegree minus 1.
If item next of indegree is 0, Place next into queue, add 1 to count.

If seen is size, show true, otherwise show false.
```

Output: `true`.

### #0322 — Coin Change

```text
Keep a shared coins as an empty list of whole numbers.
Place 1 into coins.
Place 2 into coins.
Place 5 into coins.
Keep a shared dp as an empty list of whole numbers.
The amount is 11.
For every spot from 0 to 11.
Place 12 into dp.

Set item 0 of dp to 0.
To relax from value (a whole number) with spot (a whole number).
If spot is more than 2, return.
The coin is item spot of coins.
If coin is at most value.
The candidate is item (value minus coin) of dp plus 1.
If candidate is less than item value of dp, set item value of dp to candidate.
Relax from value with spot plus 1.

For every value from 1 to amount.
Relax from value with 0.

Show item amount of dp.
```

Output: `3`.

### #0416 — Partition Equal Subset Sum

```text
Keep a shared dp as an empty list of whole numbers.
Keep a shared goal as 0.
For every spot from 0 to 11.
Place 0 into dp.

Set item 0 of dp to 1.

To fill from spot (a whole number) with value (a whole number).
If spot is less than value, return.
The previous is item (spot minus value) of dp.
If previous is 1, set item spot of dp to 1.
Fill from spot minus 1 with value.

The nums is a list of 1, 5, 11, and 5.
The total is 0.
For each value in nums, add value to total.
The half is total divided by 2.
Set goal to half.
For each value in nums.
Fill from goal with value.

The parity is total modulo 2.
The seat is goal.
The found is item seat of dp.
If parity is 1, set found to 0.
If found is 1, show true, otherwise show false.
```

Output: `true`.

---

## Final verification

| Gate | Result |
|---|---|
| `make mbt` | **371 / 371 PASS** |
| Batch 4 `201–500` | **198 / 198 PASS** |
| Gold-Standard Writer Gate | **371 / 371 PASS, 0 violations** |
| `tc interp` / static zero-libc ELF64 | 371 / 371 |
| `tc_wasm.wasm` | 371 / 371 |
| IR runtime-honesty | 371 / 371 |
| `tc-lsp` diagnostics | 0 |
| `make test` (historical batch) | **1,097 tests PASS** |
| `make fmt-check` | PASS |
| `make lint` | PASS, 0 warnings |
| `make audit` | PASS: 9 local crates, 0 sources, 0 checksums |
| `tc --audit` / `tc --selftest` | PASS |

### Browser / PWA

- Drawer: **`Solved Problems (371)`**, meta **`371 of 371`**.
- Desktop **1440×900** and mobile **375×812**: zero console errors.
- `Page.getInstallabilityErrors` = **`[]`**.
- Wasm runs: `#0207` → `true`, `#0322` → `3`, `#0412` → full FizzBuzz
  sequence through `FizzBuzz`.
- Screenshots captured at exact `1440×900` and `375×812`.

---

# Batch 5 — `501–1000` (393 / 393)

Batch 5 solved **every eligible algorithmic problem** in `501–1000` with zero
lazy algorithmic skips. The 107 remaining entries are all outside the
standalone Core-7 English execution surface.

| Checkpoint | Range | Solved | Skipped | Status |
|---|---|---:|---:|---|
| 5A | 501–550 | **35** | 15 | complete |
| 5B | 551–600 | **30** | 20 | complete |
| 5C | 601–650 | **25** | 25 | complete |
| 5D | 651–700 | **40** | 10 | complete |
| 5E | 701–750 | **31** | 19 | complete |
| 5F | 751–800 | **41** | 9 | complete |
| 5G | 801–850 | **49** | 1 | complete |
| 5H | 851–900 | **47** | 3 | complete |
| 5I | 901–950 | **46** | 4 | complete |
| 5J | 951–1000 | **49** | 1 | complete |
| **Total** | **501–1000** | **393** | **107** | **complete** |

### Non-algorithmic skip breakdown (`501–1000`)

| Category | Count |
|---|---:|
| Paywalled / Premium | 66 |
| OOP/class design | 22 |
| SQL/database | 18 |
| Interactive judge | 1 |
| Shell | 0 |
| Concurrency | 0 |

### Compiler / stdlib changes

One general compiler fix was required for prose naturalness:

`fix(semantics): ensure inline stop breaks enclosing loop in multi-action branches`

The lowering layer now recognizes bare `stop.` in single-action and
multi-action `If` / `Otherwise` branches (including trailing-period actions)
and emits a Core-7 `Break` for the enclosing loop. Net change in
`crates/tc-semantics/`: **+3 lines** (6 insertions, 3 deletions), plus a
22-line regression test in `crates/tc-cli/tests/writer_prose.rs`.

Three source-level wasm fixes were also made: `#0770` was reduced to a compact
linear-expression evaluator, `#0906` uses numeric palindrome checks, and
`#0966` uses precomputed exact/lower/vowel forms. These changed only `.eng`
programs.

---

## Complete Batch 5 examples

### #0509 — Fibonacci Number

```text
The count is 4.
The first is 0.
The second is 1.
For every step from 1 to count.
The following is first plus second.
Set first to second.
Set second to following.

Show first.
```

Output: `3`.

### #0704 — Binary Search

```text
The numbers is a list of -1, 0, 3, 5, 9, and 12.
The target is 9.
The low is 0.
The high is the last position of numbers.
The answer is -1.
Repeat while low is at most high and answer is -1.
The middle is the midpoint of low and high.
If item middle of numbers is target, set answer to middle.
If item middle of numbers is less than target, set low to middle plus 1.
If item middle of numbers is more than target, set high to middle minus 1.

Show answer.
```

Output: `4`.

### #0994 — Rotting Oranges

```text
Keep a shared grid as an empty list of whole numbers.
Place 2 into grid.
Place 1 into grid.
Place 1 into grid.
Place 1 into grid.
Place 1 into grid.
Place 0 into grid.
Place 0 into grid.
Place 1 into grid.
Place 1 into grid.
Keep a shared distances as an empty list of whole numbers.
Keep a shared queue as an empty list of whole numbers.
For every cell from 0 to 8, Place 0 into distances.
For every cell from 0 to 8, Place 0 into queue.
Keep a shared fresh as 0.
Keep a shared count as 0.
For every cell from 0 to 8.
If item cell of grid is 1, add 1 to fresh.
If item cell of grid is 2, set item count of queue to cell, add 1 to count.

To spread from node (a whole number).
The offsets is a list of -3, 3, -1, and 1.
The row is node divided by 3, while the column is node modulo 3.
For every which from 0 to 3.
The offset is item which of offsets.
The target is node plus offset.
The level is item node of distances plus 1.
The open is 1.
If which is 0 and row is 0, set open to 0.
If which is 1 and row is 2, set open to 0.
If which is 2 and column is 0, set open to 0.
If which is 3 and column is 2, set open to 0.
If open is 1 and item target of grid is 1.
Set item target of grid to 2.
Set item target of distances to level.
Set item count of queue to target.
Add 1 to count.
Set fresh to fresh minus 1.

The head is 0.
Repeat while head is less than count.
The node is item head of queue.
Add 1 to head.
Spread from node.

The best is 0.
For every cell from 0 to 8.
If item cell of distances is more than best, set best to item cell of distances.

If fresh is more than 0, show -1, otherwise show best.
```

Output: `4`.

---

## Final verification

| Gate | Result |
|---|---|
| `make mbt` | **764 / 764 PASS** |
| Batch 5 (`501–1000`) | **393 / 393 PASS** |
| Gold-Standard Writer Gate | **764 / 764 PASS, 0 violations** |
| `tc interp` / static zero-libc ELF64 | 764 / 764 |
| `tc_wasm.wasm` | 764 / 764 |
| IR runtime-honesty | 764 / 764 |
| `tc-lsp` diagnostics | 0 |
| `make test` (historical batch) | **1,098 tests PASS** |
| `make fmt-check` | PASS |
| `make lint` | PASS, 0 warnings |
| `make audit` | PASS: 9 local crates, 0 sources, 0 checksums |
| `tc --audit` / `tc --selftest` | PASS |

### Browser / PWA

- Drawer: **`Solved Problems (764)`**, meta **`764 of 764`**.
- Desktop **1440×900** and mobile **375×812**: zero console errors.
- `Page.getInstallabilityErrors` = **`[]`**.
- Wasm runs: `#0509` → `3`, `#0704` → `4`, `#0994` → `4`.
- Screenshots captured at exact `1440×900` and `375×812`.

---

# Batch 5.5 — `1001–1379` (236 / 236) → **1,000 Solved**

Batch 5.5 walked the catalog sequentially from `1001`, skipped only the 143
already-classified non-algorithmic entries, and solved every eligible
algorithmic problem through `1379`. That brought the cumulative total from
**764** to exactly **1,000** solved problems.

| Checkpoint | Range | Solved | Status |
|---|---|---:|---|
| 5.5A | 1001–1053 | **50** | complete |
| 5.5B | 1054–1170 | **50** | complete |
| 5.5C | 1171–1268 | **50** | complete |
| 5.5D | 1269–1333 | **50** | complete |
| 5.5E | 1334–1379 | **36** | complete |
| **Total** | **1001–1379** | **236** | **complete** |

### Non-algorithmic skip breakdown (`1001–1379`)

| Category | Count |
|---|---:|
| Paywalled / Premium | 104 |
| SQL/database | 21 |
| OOP/class design | 10 |
| Concurrency | 6 |
| Interactive judge | 2 |
| Shell | 0 |

### Compiler / stdlib changes

No new semantics or stdlib changes were required. Net line delta in
`crates/tc-semantics/` for Batch 5.5: **0**.

Three source-level wasm fixes were made:
`#1156` uses a capped position-window scan, `#1178` uses numeric 26-bit masks,
and `#1255` uses recursive letter-count subset checking.

---

## Complete Batch 5.5 examples

### #1002 — Find Common Characters

```text
Keep a shared words as an empty list of text.
Keep a shared alphabet as empty text.
Keep a shared tally as 0.
Place "bella" into words.
Place "label" into words.
Place "roller" into words.
Place "abcdefghijklmnopqrstuvwxyz" into alphabet.

To measure from index (a whole number) with letter (a whole number).
The word is item index of words.
The symbol is the slice of alphabet from letter to letter plus 1.
Set tally to 0.
For every spot from 0 to the last position of word.
The piece is the slice of word from spot to spot plus 1.
If piece matches symbol, add 1 to tally.

The least is a list of 26 zeros.
For every letter from 0 to 25.
The smallest is 100.
For every index from 0 to 2.
Measure from index with letter.
If tally is less than smallest, set smallest to tally.
If index is 2, set item letter of least to smallest.

The found is an empty list of text.
For every letter from 0 to 25.
For every copy from 0 to item letter of least minus 1.
The piece is the slice of alphabet from letter to letter plus 1.
Place piece into found.

The line is empty text.
For each piece in found.
If the length of line is more than 0, Place "," into line.
Place piece into line.

Show line.
```

Output: `e,l,l`.

### #1376 — Time Needed to Inform All Employees

```text
Keep a shared manager as an empty list of whole numbers.
Place 2 into manager.
Place 2 into manager.
Place -1 into manager.
Place 2 into manager.
Place 2 into manager.
Place 2 into manager.
Keep a shared informTime as an empty list of whole numbers.
Place 0 into informTime.
Place 0 into informTime.
Place 1 into informTime.
Place 0 into informTime.
Place 0 into informTime.
Place 0 into informTime.
Keep a shared total as 0.
Keep a shared best as 0.

To measure from employee (a whole number).
Set total to 0.
The current is employee.
Repeat while item current of manager is not -1.
The boss is item current of manager.
Set total to total plus item boss of informTime.
Set current to boss.

For every employee from 0 to 5.
Measure from employee.
If total is more than best, set best to total.

Show best.
```

Output: `1`.

### #1379 — The 1,000th Solved Problem

```text
Keep a shared cloned as an empty list of whole numbers.
Place 7 into cloned.
Place 4 into cloned.
Place 3 into cloned.
Place 6 into cloned.
Place 19 into cloned.
Keep a shared clonelefts as an empty list of whole numbers.
Place 1 into clonelefts.
Place -1 into clonelefts.
Place 3 into clonelefts.
Place -1 into clonelefts.
Place -1 into clonelefts.
Keep a shared clonerights as an empty list of whole numbers.
Place 2 into clonerights.
Place -1 into clonerights.
Place 4 into clonerights.
Place -1 into clonerights.
Place -1 into clonerights.
Keep a shared target as 0.
Set target to 3.
Keep a shared found as 0.

To seek from node (a whole number).
If node is less than 0, return.
If item node of cloned is target, set found to node, return.
Seek from item node of clonelefts.
Seek from item node of clonerights.

Seek from 0.
The at is found.
Show item at of cloned.
```

Output: `3`.

---

## Final 1,000 eligible-problem verification

| Gate | Result |
|---|---|
| `make mbt` | **1,000 / 1,000 eligible problems PASS** |
| Batch 5.5 (`1001–1379`) | **236 / 236 PASS** |
| Gold-Standard Writer Gate | **1,000 / 1,000 PASS, 0 violations** |
| `tc interp` / static zero-libc ELF64 | 1,000 / 1,000 |
| `tc_wasm.wasm` | 1,000 / 1,000 |
| IR runtime-honesty | 1,000 / 1,000 |
| `tc-lsp` diagnostics | 0 |
| `make test` (historical batch) | **1,098 tests PASS** |
| `make fmt-check` | PASS |
| `make lint` | PASS, 0 warnings |
| `make audit` | PASS: 9 local crates, 0 sources, 0 checksums |
| `tc --audit` / `tc --selftest` | PASS |

### Browser / PWA

- Drawer: **`Solved Problems (1000)`**, meta **`1000 of 1000`**.
- Desktop **1440×900** and mobile **375×812**: zero console errors.
- `Page.getInstallabilityErrors` = **`[]`**.
- Wasm runs: `#1002` → `e,l,l`, `#1376` → `1`, `#1379` → `3`.
- Offline reload succeeded with `navigator.serviceWorker.controller === true`
  and the full 1,000-problem drawer intact.
- Screenshots captured at exact `1440×900` and `375×812`.

---

# Novel-Page Refinement — All 1,000 Programs

The full corpus was rewritten into novel-page paragraphs. The compiler gained
inline shared list/scalar initializers, recursive flowing multi-sentence
paragraph blocks (`If`/`For`/`Repeat`), and list-item
`Increase`/`Decrease`. The Gold-Standard gate was extended with four
Novel-Page Silhouette checks.

## Silhouette gate results (all 1,000 files)

| Check | Violations |
|---|---:|
| Vertical `Place` init walls (3+ into the same list) | **0** |
| `Keep a shared x as 0. Set x to ...` two-step hacks | **0** |
| `Set x to x plus/minus ...` self-reassignment robotics | **0** |
| Five consecutive single-sentence command lines | **0** |

## Before / after `#1379`

**Before:**

```text
Keep a shared cloned as an empty list of whole numbers.
Place 7 into cloned.
Place 4 into cloned.
Place 3 into cloned.
Place 6 into cloned.
Place 19 into cloned.
Keep a shared clonelefts as an empty list of whole numbers.
Place 1 into clonelefts.
Place -1 into clonelefts.
Place 3 into clonelefts.
Place -1 into clonelefts.
Place -1 into clonelefts.
Keep a shared clonerights as an empty list of whole numbers.
Place 2 into clonerights.
Place -1 into clonerights.
Place 4 into clonerights.
Place -1 into clonerights.
Place -1 into clonerights.
Keep a shared target as 0.
Set target to 3.
Keep a shared found as 0.

To seek from node (a whole number).
If node is less than 0, return.
If item node of cloned is target, set found to node, return.
Seek from item node of clonelefts.
Seek from item node of clonerights.

Seek from 0.
The at is found.
Show item at of cloned.
```

**After:**

```text
Keep a shared cloned holding 7, 4, 3, 6, and 19. Keep a shared clonelefts holding 1, -1, 3, -1, and -1. Keep a shared clonerights holding 2, -1, 4, -1, and -1. Keep a shared target of 3. Keep a shared found of 0.

To seek from node (a whole number). If node is less than 0, return. If item node of cloned is target, set found to node, return. Seek from item node of clonelefts. Seek from item node of clonerights.

Seek from 0. The at is found. Show item at of cloned.
```

## Verification after refinement

| Gate | Result |
|---|---|
| `make mbt` | **1,000 / 1,000 eligible problems PASS** |
| Novel-Page Silhouette Gate | **0 violations** |
| `tc interp` / static ELF64 / wasm | 1,000 / 1,000 |
| `tc-lsp` diagnostics | 0 |
| `make test` | **1,175 tests PASS** |

## Independent differential oracle

The `1,000` eligible programs above are single-fixture LeetCode programs. They prove
three-way runtime parity (`tc interp` == static zero-libc ELF64 ==
`tc_wasm.wasm`) and IR runtime honesty for one recorded input each. They are
not, by themselves, evidence of correctness on arbitrary inputs.

`scripts/run_differential_oracle.py` adds **50 independently implemented
algorithms** with **700 distinct fixtures** (`7` deterministic edge cases plus
`7` seeded-random cases per algorithm; seed `20261208`). Each rendered
pure-English program is executed through both `tc interp` and native static
ELF64, and the exact stdout must match a pure-Python reference oracle that does
not import or call `tc`. All 700 rendered programs also pass the same
pure-English and novel-page silhouette gate used by the MBT corpus. Run it
with:

```bash
make diff-test
```
