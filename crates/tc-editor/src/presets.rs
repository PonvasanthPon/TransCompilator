//! Built-in `.eng` starter programs for the R1 Editor.
//!
//! Presets 01–08 use the strict Core/Type-level English dialect shown in the
//! editor: explicit `Put`/`Let`/`Set`, typed declarations, indented function
//! bodies, and direct `Return`. The WebAssembly playground examples and the
//! LeetCode MBT corpus instead use unindented writer prose (`Start with ...`,
//! `Print ...`, `For each ...`). Both styles lower through the same Core-7
//! pipeline and must pass interpreter/ELF64 parity.

/// One built-in `.eng` starter program.
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    /// File-style preset name.
    pub name: &'static str,
    /// Human description.
    pub description: &'static str,
    /// English source.
    pub source: &'static str,
}

/// Eight starter programs that all pass exact ELF64/interpreter parity.
///
/// Presets 01–05 exercise the strict editor dialect: typed declarations,
/// explicit `Put`/`Set`/`Transfer` actions, indented function bodies, and
/// direct `Return`. Presets 06–08 add `std/` calls but keep the same strict
/// style. This is intentionally different from the unindented writer prose in
/// `web/site/examples.js` and the LeetCode MBT corpus; both dialects lower to
/// the same verified Core-7 IR.
pub const PRESETS: [Preset; 8] = [
    Preset {
        name: "01_discourse_cash.eng",
        description: "ACE discourse, expletive prose, comma precedence, For every",
        source: concat!(
            "Yesterday Ravi called me twice.\n",
            "It was raining outside.\n\n",
            "Put 500 in cash.\n",
            "Add 100 to it.\n",
            "If it is more than 400 or cash == 0, and cash is less than 1000, remove 50 from it.\n\n",
            "Put 0 in sum.\n",
            "For every i from 1 to 5, add it to sum.\n",
            "Return (cash + sum) % 256.\n",
        ),
    },
    Preset {
        name: "02_struct_anaphora.eng",
        description: "Struct fields with its, the point's y, and appositive names",
        source: concat!(
            "Define struct Point with x as i64 and y as i64.\n",
            "Create a Point called origin.\n",
            "Set its x to 15.\n",
            "Set the point's y to 27.\n",
            "Return origin.x + origin.y.\n",
        ),
    },
    Preset {
        name: "03_quantifiers_prime.eng",
        description: "Pure-English primality with a local range quantifier",
        source: concat!(
            "Define function is_prime taking n as i64 returning i64:\n",
            "    If n is less than 2, return 0.\n",
            "    If no d from 2 to n - 1 satisfies n % d == 0, return 1.\n",
            "    Return 0.\n\n",
            "Put 0 in count.\n",
            "For every k from 2 to 30:\n",
            "    If is_prime(k) == 1, add 1 to count.\n",
            "Return count.\n",
        ),
    },
    Preset {
        name: "04_phrase_syscall_hello.eng",
        description: "Declarative Phrase wrapping a raw Linux write syscall",
        source: concat!(
            "To emit_text given buf as a pointer to byte, len as an unsigned number, named write_stdout, returning a whole number.\n",
            "Call this as \"emit <buf> with length <len>\".\n",
            "Give back ask Linux kernel 1 with 1, buf, and len.\n\n",
            "Emit bytes_ptr(\"Hello from R1 Editor (.eng -> zero-libc ELF64)!\\n\") with length bytes_len(\"Hello from R1 Editor (.eng -> zero-libc ELF64)!\\n\").\n",
            "Give back 0.\n",
        ),
    },
    Preset {
        name: "05_passive_and_transfers.eng",
        description: "Narrative omission, Transfer, passive voice, Unless",
        source: concat!(
            "Today shop was very busy because of rain.\n",
            "Put 1000 in bank.\n",
            "Put 200 in wallet.\n",
            "Transfer 300 from bank to wallet.\n",
            "50 is removed from wallet.\n",
            "Unless wallet is less than 400, add 10 to wallet.\n",
            "Return wallet % 256.\n",
        ),
    },
    Preset {
        name: "06_std_io_and_math.eng",
        description: "Natural-English std/io formatting and std/math roots",
        source: concat!(
            "Use io and math.\n\n",
            "Say 42.\n",
            "Say 3.5.\n",
            "Say true.\n",
            "Let root two be square root of 2.0.\n",
            "Say root two.\n",
            "Let root nine be square root of 9.0.\n",
            "Say root nine.\n",
            "Give back 0.\n",
        ),
    },
    Preset {
        name: "07_std_generic_list.eng",
        description: "A generic list of whole numbers, sorted naturally",
        source: concat!(
            "A list of whole numbers, sorted with a plain English comparator.\n\n",
            "Use io and list.\n\n",
            "To compare left (a pointer to whole number) with right (a pointer to whole number), named compare, giving a whole number.\n",
            "Let left value be value at left.\n",
            "Let right value be value at right.\n",
            "Give back -1 if left value is less than right value.\n",
            "Give back 1 if left value is more than right value.\n",
            "Give back 0.\n\n",
            "Let nums be List of whole number.\n",
            "Push 9 to address of nums.\n",
            "Push 1 to address of nums.\n",
            "Push 5 to address of nums.\n",
            "Sort address of nums using function compare.\n",
            "Let i be 0 as an unsigned number.\n",
            "While i is less than 3.\n",
            "Say item i of nums's data.\n",
            "Add 1 to i.\n",
            "End the loop.\n",
            "Free list address of nums.\n",
            "Give back 0.\n",
        ),
    },
    Preset {
        name: "08_std_file_and_map.eng",
        description: "Natural-English file round-trip and integer map",
        source: concat!(
            "A file round-trip and a small integer map.\n\n",
            "Use alloc, core, fs, io, map, and string.\n\n",
            "Let name be create text from \"preset.txt\" of length 10.\n",
            "Save 321 to file address of name.\n",
            "Display file address of name.\n",
            "Delete file address of name.\n",
            "Let table be IntMap of whole number.\n",
            "Let k be 0 as a whole number.\n",
            "While k is less than 20.\n",
            "Put k times 2 into int map address of table for key k.\n",
            "Add 1 to k.\n",
            "End the loop.\n",
            "Let found be look up 7 in int map address of table.\n",
            "Say found.value.\n",
            "Let map size be count of int map address of table.\n",
            "Say map size.\n",
            "Free int map address of table.\n",
            "Release text address of name.\n",
            "Let used be bytes in use.\n",
            "Say used.\n",
            "Give back 0.\n",
        ),
    },
];

/// Returns the built-in presets.
#[must_use]
pub fn presets() -> &'static [Preset] {
    &PRESETS
}

/// Returns one preset by zero-based index.
#[must_use]
pub fn preset(index: usize) -> Option<&'static Preset> {
    PRESETS.get(index)
}
