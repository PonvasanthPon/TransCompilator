//! Native Link Grammar vs. deterministic closed-class fallback equivalence.
//!
//! The browser bridge always uses the closed-class fallback because the native
//! Link Grammar C library is unavailable on `wasm32`. This suite compiles a
//! diverse corpus through both parser paths, compares the verified Core-7 IR,
//! and executes both modules to compare runtime stdout.

use std::fs;
use std::path::PathBuf;

use tc_ir::{format_module, interpret};
use tc_semantics::{
    CompiledProject, SourceFile, compile_english_to_ir, compile_english_to_ir_with_parser,
};
use tc_syntax::LinkGrammarParser;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sources(source: &str) -> Vec<SourceFile> {
    vec![SourceFile::new("main.tc", source.to_string())]
}

fn native(source: &str) -> CompiledProject {
    compile_english_to_ir(&sources(source), "main").expect("native Link Grammar compile")
}

fn fallback(source: &str) -> CompiledProject {
    let parser = LinkGrammarParser::fallback().expect("closed-class fallback parser");
    compile_english_to_ir_with_parser(&sources(source), "main", &parser)
        .expect("closed-class fallback compile")
}

fn stdout_and_exit(project: &CompiledProject) -> (Vec<u8>, i32) {
    let args = vec!["program".to_string()];
    let output = interpret(&project.module, &args, b"", 50_000_000).expect("interpret");
    (output.stdout, output.exit_code)
}

fn assert_equivalent(name: &str, source: &str, expected_stdout: &str) {
    let expected_stdout = if expected_stdout.ends_with('\n') {
        expected_stdout.to_string()
    } else {
        format!("{expected_stdout}\n")
    };
    let native = native(source);
    let fallback = fallback(source);
    assert_eq!(
        format_module(&native.module),
        format_module(&fallback.module),
        "{name}: native and fallback Core-7 IR differ"
    );
    let (native_stdout, native_exit) = stdout_and_exit(&native);
    let (fallback_stdout, fallback_exit) = stdout_and_exit(&fallback);
    assert_eq!(
        native_stdout, fallback_stdout,
        "{name}: native and fallback stdout differ"
    );
    assert_eq!(
        native_exit, fallback_exit,
        "{name}: native and fallback exit codes differ"
    );
    assert_eq!(
        String::from_utf8_lossy(&native_stdout),
        expected_stdout,
        "{name}: runtime stdout mismatch"
    );
}

fn readme_programs() -> Vec<(String, String, String)> {
    let text = fs::read_to_string(repo_root().join("README.md")).expect("README.md");
    let mut programs = Vec::new();
    for number in 1..=8 {
        let marker = format!("### {number}. ");
        let section = text.find(&marker).expect("README sample heading");
        let code_start = text[section..]
            .find("```text\n")
            .map(|offset| section + offset + "```text\n".len())
            .expect("README sample source fence");
        let code_end = text[code_start..]
            .find("\n```")
            .map(|offset| code_start + offset)
            .expect("README sample source close fence");
        let output_marker = "Output:\n\n```text\n";
        let output_start = text[code_end..]
            .find(output_marker)
            .map(|offset| code_end + offset + output_marker.len())
            .expect("README sample output fence");
        let output_end = text[output_start..]
            .find("\n```")
            .map(|offset| output_start + offset)
            .expect("README sample output close fence");
        programs.push((
            format!("readme-{number}"),
            text[code_start..code_end].to_string(),
            text[output_start..output_end].to_string(),
        ));
    }
    programs
}

#[test]
fn native_and_closed_class_fallback_lower_and_run_identically() {
    for (name, source, expected) in readme_programs() {
        assert_equivalent(&name, &source, &expected);
    }

    let corpus = [
        (
            "anaphora",
            "Put 500 in cash.\nAdd 100 to it.\nShow cash.\n",
            "600\n",
        ),
        (
            "passive",
            "Put 10 in wallet.\n5 is removed from wallet.\nShow wallet.\n",
            "5\n",
        ),
        (
            "where",
            "Show the sum of a and b, where a is 12 and b is 23.\n",
            "35\n",
        ),
        (
            "given",
            "Given a is 4 and b is 5, show a times b.\n",
            "20\n",
        ),
        (
            "otherwise-if",
            "If 1 is more than 2, show 1. Otherwise, if 2 is more than 1, show 2.\n",
            "2\n",
        ),
        (
            "grid-are",
            "The rows are 3.\nThe columns are 3.\nThe grid is a rows by columns grid of zeros.\nSet cell 0, 0 of grid to 1.\nFor every row from 0 to rows minus 1.\nFor every col from 0 to columns minus 1.\nIf row is more than 0, increase cell row, col of grid by cell (row minus 1), col of grid.\nIf col is more than 0, increase cell row, col of grid by cell row, (col minus 1) of grid.\n\nShow cell 2, 2 of grid.\n",
            "6\n",
        ),
        (
            "csv",
            "Say csv row count of \"name,score\\nAda,10\\n\".\n",
            "2\n",
        ),
        (
            "json",
            "Say json text \"name\" of \"{\\\"name\\\": \\\"Ada\\\"}\".\n",
            "Ada\n",
        ),
        ("narrative", "It was raining outside.\nShow 7.\n", "7\n"),
        (
            "contractions",
            "Let n be 14.\nIf n isn't zero and n is even, show \"even\".\n",
            "even\n",
        ),
        (
            "list-sum",
            "Let prices be a list of 10, 20, and 30.\nShow the sum of prices.\n",
            "60\n",
        ),
        ("trim", "Let s be \"  hi  \".\nShow trim s.\n", "hi\n"),
        (
            "loop",
            "Put 0 in total.\nFor every i from 1 to 5, add i to total.\nShow total.\n",
            "15\n",
        ),
        (
            "function",
            "To double given x as a whole number, named double_it, returning a whole number.\nGive back x times 2.\n\nShow double_it(21).\n",
            "42\n",
        ),
        (
            "where-are",
            "Show the sum of a and b, where rows are 3 and columns are 4, a is rows, and b is columns.\n",
            "7\n",
        ),
        ("float", "Say 3.14.\n", "3.14\n"),
        (
            "for-each-list",
            "Let prices be a list of 10, 20, and 30.\nFor each price in prices, show price.\n",
            "10\n20\n30\n",
        ),
        (
            "string-match",
            "If \"abc\" matches \"abc\", show \"same\".\n",
            "same\n",
        ),
        ("boolean", "If true, show \"yes\".\n", "yes\n"),
    ];
    assert!(readme_programs().len() + corpus.len() >= 25);
    for (name, source, expected) in corpus {
        assert_equivalent(name, source, expected);
    }
}
