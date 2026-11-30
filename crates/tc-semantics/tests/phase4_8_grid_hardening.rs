//! 2D-grid prose and runtime-safety regressions for `0.2.0-alpha-preview`.

use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use tc_codegen_x86::compile_to_elf;
use tc_ir::{interpret, verify_module};
use tc_semantics::{SourceFile, compile_english_to_ir, lower_project_with_parser_bare};
use tc_syntax::LinkGrammarParser;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_path(tag: &str) -> PathBuf {
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "tc_r1_grid_{}_{}_{tag}.elf",
        std::process::id(),
        counter
    ))
}

fn compile(name: &str, source: &str) -> tc_semantics::CompiledProject {
    let sources = [SourceFile::new("main.tc", source)];
    let compiled = compile_english_to_ir(&sources, "main")
        .unwrap_or_else(|errors| panic!("{name}: compilation failed: {errors:#?}"));
    verify_module(&compiled.module).unwrap_or_else(|errors| panic!("{name}: IR: {errors:#?}"));
    compiled
}

fn assert_english(name: &str, source: &str, expected_exit: i32, expected_stdout: &[u8]) {
    let compiled = compile(name, source);
    let args = vec!["prog".to_string()];
    let interp = interpret(&compiled.module, &args, &[], 50_000_000).expect("interpreter");
    assert_eq!(interp.exit_code, expected_exit, "{name}: interpreter exit");
    assert_eq!(interp.stdout, expected_stdout, "{name}: interpreter stdout");
    let path = unique_path(name);
    compile_to_elf(&compiled.module, &path).expect("ELF");
    let output = Command::new(&path)
        .arg0("prog")
        .env_clear()
        .stdin(Stdio::null())
        .output()
        .expect("run ELF");
    let _ = std::fs::remove_file(&path);
    assert_eq!(
        output.status.code().unwrap_or(-1),
        interp.exit_code,
        "{name}: ELF/interpreter exit"
    );
    assert_eq!(output.stdout, interp.stdout, "{name}: stdout");
    assert_eq!(output.stderr, interp.stderr, "{name}: stderr");
}

#[test]
fn grid_declaration_forms_and_cell_mutations() {
    assert_english(
        "grid forms",
        "The grid is a 2 by 3 grid of zeros.\n\
         Start with a 2 by 2 grid of zeros called memo.\n\
         Keep a shared board as a 2 by 2 grid of zeros.\n\
         Set cell 0, 0 of grid to 5.\n\
         Set the cell at row 1, column 2 of grid to 7.\n\
         Increase cell 0, 0 of grid by 2.\n\
         Decrease cell 1, 2 of grid by 1.\n\
         Set cell 0, 1 of memo to 4.\n\
         Set cell 1, 1 of board to 9.\n\
         Show cell 0, 0 of grid.\n\
         Show the cell at row 1, column 2 of grid.\n\
         Show cell 0, 1 of memo.\n\
         Show cell 1, 1 of board.\n",
        0,
        b"7\n6\n4\n9\n",
    );
}

#[test]
fn grid_dynamic_dimensions_and_2d_path_count() {
    assert_english(
        "grid dp",
        "The rows is 3.\n\
         The cols is 3.\n\
         The grid is a rows by cols grid of zeros.\n\
         Set cell 0, 0 of grid to 1.\n\
         For every row from 0 to rows minus 1.\n\
         For every col from 0 to cols minus 1.\n\
         If row is more than 0, increase cell row, col of grid by cell (row minus 1), col of grid.\n\
         If col is more than 0, increase cell row, col of grid by cell row, (col minus 1) of grid.\n\
         \n\
         Show cell 2, 2 of grid.\n",
        0,
        b"6\n",
    );
}

#[test]
fn grid_shared_state_inside_function() {
    assert_english(
        "grid shared function",
        "Keep a shared memo as a 2 by 2 grid of zeros.\n\
         To prepare.\n\
         Set cell 0, 0 of memo to 11.\n\
         Set cell 1, 1 of memo to 22.\n\
         \n\
         Prepare.\n\
         \n\
         Show cell 0, 0 of memo.\n\
         Show cell 1, 1 of memo.\n",
        0,
        b"11\n22\n",
    );
}

#[test]
fn empty_list_and_negative_loop_bounds_are_safe() {
    assert_english(
        "empty list",
        "The values is an empty list of whole numbers.\n\
         Show the number of items in values.\n\
         Show the last position of values.\n\
         Sort values.\n\
         For each value in values, show value.\n\
         Show the number of items in values.\n\
         Show \"before\".\n\
         For every n from 5 to 1.\n\
         Show n.\n\
         \n\
         Show \"after\".\n",
        0,
        b"0\n-1\n0\nbefore\nafter\n",
    );
}

#[test]
fn empty_text_operations_are_safe() {
    assert_english(
        "empty text",
        "The empty is empty text.\n\
         The sorted is sort characters of empty.\n\
         The split is split empty by \",\".\n\
         The copied is a copy of empty.\n\
         The spaces is 0 spaces.\n\
         Show the length of empty.\n\
         Show the length of sorted.\n\
         Show the number of items in split.\n\
         Show the length of copied.\n\
         Show the length of spaces.\n\
         Show character 1 of \"hi\".\n\
         Show the slice of \"abc\" from 1 to 9.\n\
         Show the slice of \"abc\" from -2 to 2.\n\
         Show the slice of \"abc\" from 2 to 1.\n\
         Keep a shared finished as empty text.\n\
         Place \"hi\" into finished.\n\
         Show character 2 of finished.\n",
        0,
        b"0\n0\n1\n0\n0\n105\nbc\nab\n\n0\n",
    );
}

#[test]
fn map_growth_and_missing_keys_are_safe() {
    assert_english(
        "map growth",
        "The values is an empty number map.\n\
         For every n from 0 to 299.\n\
         Set entry n of values to n times 2.\n\
         \n\
         Show entry 0 of values.\n\
         Show entry 299 of values.\n\
         Show entry 999 of values.\n\
         Show the number of entries in values.\n",
        0,
        b"0\n598\n0\n300\n",
    );
}

#[test]
fn character_out_of_bounds_is_a_clean_runtime_error() {
    let compiled = compile(
        "character oob",
        "The text is \"hi\".\nShow character 5 of text.\n",
    );
    let args = ["prog".to_string()];
    let interp = interpret(&compiled.module, &args, &[], 50_000_000).expect("interpreter");
    assert_ne!(
        interp.exit_code, 0,
        "character OOB must not read raw memory"
    );
    assert!(
        String::from_utf8_lossy(&interp.stderr).contains("text index out of bounds"),
        "interpreter stderr: {}",
        String::from_utf8_lossy(&interp.stderr)
    );

    let path = unique_path("character-oob");
    compile_to_elf(&compiled.module, &path).expect("ELF");
    let output = Command::new(&path)
        .arg0("prog")
        .env_clear()
        .stdin(Stdio::null())
        .output()
        .expect("run ELF");
    let _ = std::fs::remove_file(&path);
    assert_ne!(
        output.status.code().unwrap_or(0),
        0,
        "ELF must exit non-zero"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("text index out of bounds"),
        "ELF stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn list_bounds_and_division_by_zero_are_clean_errors() {
    let compiled = compile(
        "list oob",
        "The values is a list of 1, 2, and 3.\nShow item 5 of values.\n",
    );
    let interp =
        interpret(&compiled.module, &["prog".to_string()], &[], 50_000_000).expect("interpreter");
    assert_ne!(interp.exit_code, 0, "list OOB must be checked");
    assert!(
        String::from_utf8_lossy(&interp.stderr).contains("list index out of bounds"),
        "interpreter stderr: {}",
        String::from_utf8_lossy(&interp.stderr)
    );

    let compiled = compile("div zero", "Show 5 divided by 0.\n");
    let result = interpret(&compiled.module, &["prog".to_string()], &[], 50_000_000);
    assert!(
        result.is_err() || result.is_ok_and(|output| output.exit_code != 0),
        "division by zero must be an error"
    );
}

#[test]
fn natural_sort_phrase_uses_the_list_pointer() {
    assert_english(
        "sort phrase",
        "The values is a list of 3, 1, and 2.\n\
         Sort the numbers in values.\n\
         Show item 0 of values.\n\
         Show item 1 of values.\n\
         Show item 2 of values.\n",
        0,
        b"1\n2\n3\n",
    );
}

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn adversarial_source(seed: u64) -> String {
    match seed {
        0 => String::new(),
        1 => "(".repeat(200) + &")".repeat(200),
        2 => "\"unterminated\n'also unterminated".to_string(),
        3 => format!(
            "Keep a shared {} as a list of {} zeros.\n",
            "x".repeat(4000),
            u32::MAX
        ),
        4 => "To recurse.\nRecurse from 1.\n\nRecurse.\n".to_string(),
        5 => "For every n from 9 to 0.\nShow n.\n".to_string(),
        6 => "Repeat while true.\nSet x to 1.\n".to_string(),
        7 => "The value is {missing} times {other}.\n".to_string(),
        8 => "Show item 999 of nothing.\n".to_string(),
        9 => {
            let mut out = String::new();
            for index in 0..500 {
                let _ = writeln!(out, "Show {index}.");
            }
            out
        }
        10 => {
            let mut out = String::new();
            while out.len() < 20_000 {
                out.push('x');
            }
            out.push('\n');
            out
        }
        11 => {
            let mut rng = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let charset = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ()[]{}<>,;:.\"'\n\t-_/#$%&|!?=+*éΩ中🙂"
                .chars()
                .collect::<Vec<_>>();
            let len = usize::try_from(next(&mut rng) % 512).unwrap_or(0);
            let mut out = String::with_capacity(len);
            for _ in 0..len {
                let index = usize::try_from(next(&mut rng) % charset.len() as u64).unwrap_or(0);
                out.push(charset[index]);
            }
            out
        }
        12 => "Use main.\n".to_string(),
        _ => {
            let mut rng = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let charset = "abcdefghijklmnopqrstuvwxyz0123456789 ()[]{}<>,;:.\"'\n\t-_/#$%&|!?=+*"
                .chars()
                .collect::<Vec<_>>();
            let len = usize::try_from(next(&mut rng) % 96).unwrap_or(0);
            let mut out = String::with_capacity(len);
            for _ in 0..len {
                let index = usize::try_from(next(&mut rng) % charset.len() as u64).unwrap_or(0);
                out.push(charset[index]);
            }
            out
        }
    }
}

#[test]
fn fuzz_10000_adversarial_inputs_do_not_panic() {
    let start = std::env::var("TC_FUZZ_START")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let end = std::env::var("TC_FUZZ_END")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(10_000);
    let parser = LinkGrammarParser::new().expect("Link Grammar parser");
    for seed in start..end {
        let source = adversarial_source(seed);
        let sources = [SourceFile::new("main.tc", source)];
        if let Ok(lowered) = lower_project_with_parser_bare(&sources, "main", &parser) {
            if let Ok(module) = tc_typeck::check_and_lower(&lowered.program) {
                verify_module(&module).unwrap_or_else(|errors| {
                    panic!("seed {seed}: IR verification failed: {errors:#?}")
                });
            }
        }
    }
}
