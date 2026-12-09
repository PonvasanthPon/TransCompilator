//! Regressions for writer-English declarations, placement verbs, text copy,
//! character literals, lexicographic ordering, and dynamic spaces.

use std::path::Path;

use tc_editor::runner::{RunResult, run_elf_with_parity};

fn stdout_lines(result: &RunResult) -> Vec<String> {
    let mut output = Vec::new();
    let mut in_stdout = false;
    for line in &result.lines {
        if line == "--- stdout ---" {
            in_stdout = true;
            continue;
        }
        if in_stdout && line.starts_with("--- ") {
            break;
        }
        if in_stdout {
            output.push(line.clone());
        }
    }
    output
}

fn assert_program(name: &str, source: &str, expected: &[&str]) {
    let result = run_elf_with_parity(source, Some(Path::new(name)), "");
    assert!(result.ok, "{name}: {}", result.lines.join("\n"));
    assert_eq!(stdout_lines(&result), expected, "{name}");
}

#[test]
fn writer_declarations_support_compound_and_subject_verb_forms() {
    assert_program(
        "writer-declarations",
        "The word holds \"babad\". The stack starts as an empty list of whole numbers.\n\
Start with the numbers 2, 7, 11, and 15 in numbers, a target of 9, and a carry of 0.\n\
Show target.\n\
Show item 2 of numbers.\n\
Show carry.\n\
Show the length of word.\n\
Show the number of items in stack.\n",
        &["9", "11", "0", "5", "0"],
    );
}

#[test]
fn placement_verbs_and_text_copy() {
    assert_program(
        "writer-placement",
        "The items start as an empty list of whole numbers.\n\
The text is empty text.\n\
Place 3 into items.\n\
Put 4 into items.\n\
Record 5 in items.\n\
Collect 6 in items.\n\
Add 7 onto items.\n\
Place \"a\" into text.\n\
The copy is a copy of text.\n\
Place \"!\" into copy.\n\
Show text.\n\
Show copy.\n\
Show item 4 of items.\n",
        &["a", "a!", "7"],
    );
}

#[test]
fn inline_shared_initializers_and_compound_globals() {
    assert_program(
        "writer-shared-initializers",
        "Keep a shared cloned holding 7, 4, 3, 6, and 19, a shared lefts holding 1, -1, 3, -1, and -1, and a shared rights holding 2, -1, 4, -1, and -1. Keep a shared target of 3 and a shared found of 0.\n\
Keep a shared words holding \"bella\", \"label\", and \"roller\".\n\
Keep a shared distances as a list of 3 zeros.\n\
Show item 1 of cloned.\n\
Show target.\n\
Show found.\n\
Show item 1 of words.\n\
Show the number of items in distances.\n\
Show item 0 of distances.\n",
        &["4", "3", "0", "label", "3", "0"],
    );
}

#[test]
fn flowing_function_and_loop_paragraphs() {
    assert_program(
        "writer-flowing-paragraphs",
        "Keep a shared cloned holding 7, 4, and 3.\n\
Keep a shared lefts holding 1, -1, and -1.\n\
Keep a shared rights holding 2, -1, and -1.\n\
Keep a shared target of 3 and a shared found of 0.\n\
\n\
To seek from node (a whole number). If node is less than 0, return. If item node of cloned is target, set found to node, then return. Seek from item node of lefts. Seek from item node of rights.\n\
\n\
Seek from 0. Show item found of cloned.\n\
\n\
The count is 0.\n\
For every number from 1 to 3. Add 1 to count.\n\
\n\
Show count.\n",
        &["3", "3"],
    );
}

#[test]
fn list_item_increase_and_decrease() {
    assert_program(
        "writer-list-item-arithmetic",
        "The numbers is a list of 1, 2, and 3.\n\
Add 5 to item 0 of numbers. Increase item 1 of numbers by 2. Subtract 1 from item 0 of numbers. Decrease item 2 of numbers by 1.\n\
Show item 0 of numbers.\n\
Show item 1 of numbers.\n\
Show item 2 of numbers.\n",
        &["5", "4", "2"],
    );
}

#[test]
fn inline_stop_breaks_loops_in_multi_action_branches() {
    assert_program(
        "writer-inline-stop",
        "The first is 0. The second is 0.\n\
For every number from 1 to 5.\n\
If number is 3, add 10 to first, stop, add 100 to first.\n\
Otherwise, add 1 to second.\n\
Add 1 to first.\n\
\n\
Set second to 0.\n\
For every number from 1 to 5.\n\
If number is 1, add 1 to second.\n\
Otherwise, add 10 to second, stop, add 100 to second.\n\
Add 1 to second.\n\
\n\
Show first.\n\
Show second.\n",
        &["12", "12"],
    );
}

#[test]
fn bitwise_assignment_and_shift_prose() {
    assert_program(
        "writer-bits",
        "The value is 5. The low is 0. The mixed is 0. The moved is 0. The raised is 0. The flipped is 0.\n\
Set low to bitwise and of value and 1.\n\
Set mixed to exclusive or of value and 3.\n\
Set moved to shift value right by 1.\n\
Set raised to shift value left by 1.\n\
Set flipped to bitwise inverse of 0.\n\
Show low.\n\
Show mixed.\n\
Show moved.\n\
Show raised.\n\
Show flipped.\n",
        &["1", "6", "2", "10", "-1"],
    );
}

#[test]
fn character_literals_ordering_and_dynamic_spaces() {
    assert_program(
        "writer-characters",
        "The word is \"a(b)\". The other is \"a(b)\".\n\
For every position from 0 to 3.\n\
If character position of word is \"(\", Show \"open\".\n\
If character position of word is between \"a\" and \"z\", Show \"letter\".\n\
\n\
If word matches other, Show \"same\".\n\
If word comes before \"b\", Show \"before\".\n\
Show 3 spaces.\n",
        &["letter", "open", "letter", "same", "before", "   "],
    );
}

fn assert_lsp_clean(name: &str, source: &str) {
    let analysis = tc_lsp::analysis::analyze(&format!("file:///{name}.eng"), source);
    assert!(
        analysis.diagnostics.is_empty(),
        "{name}: {:?}",
        analysis.diagnostics
    );
}

#[test]
fn plural_are_declarations_and_predicates_are_clean() {
    let source = concat!(
        "The rows are 3.\n",
        "The columns are 4.\n",
        "The values are a list of 1, 2, 3, 4, and 5.\n",
        "The numbers are 2, 7, 11, and 15.\n",
        "If the values are empty, show 0.\n",
        "If rows are more than 0, show 1.\n",
        "Show item 4 of values.\n",
        "Show item 2 of numbers.\n",
        "Give back 0.\n",
    );
    assert_program("plural-are-declarations", source, &["1", "5", "11"]);
    assert_lsp_clean("plural-are-declarations", source);
}

#[test]
fn plural_are_where_bindings_are_clean() {
    let source = concat!(
        "The total is the sum of rows and columns, where rows are 3 and columns are 4.\n",
        "Show total.\n",
    );
    assert_program("plural-are-where", source, &["7"]);
    assert_lsp_clean("plural-are-where", source);
}
