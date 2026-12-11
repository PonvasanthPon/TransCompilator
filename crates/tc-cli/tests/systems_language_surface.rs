//! End-to-end coverage for the systems-language surface added for Englishell:
//! demonstrative anaphora, case conversion, rounding, power phrases, terminal
//! I/O, EOF tracking, and the native `std/os` module.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn tc() -> &'static str {
    env!("CARGO_BIN_EXE_tc")
}

fn temp_root(tag: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_nanos());
    let root =
        std::env::temp_dir().join(format!("tc_systems_{tag}_{}_{stamp}", std::process::id()));
    fs::create_dir_all(&root).expect("temp root");
    root
}

fn write_program(root: &Path, source: &str) -> PathBuf {
    let path = root.join("program.eng");
    fs::write(&path, source).expect("write program");
    path
}

fn run_command(
    mut command: Command,
    args: &[&str],
    env: &[(&str, &str)],
    stdin: Option<&[u8]>,
) -> Output {
    command.args(args);
    for (key, value) in env {
        command.env(key, value);
    }
    command.stdin(Stdio::piped());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child = command.spawn().expect("spawn tc program");
    if let Some(input) = stdin {
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(input)
            .expect("write stdin");
    } else {
        drop(child.stdin.take());
    }
    child.wait_with_output().expect("wait for tc program")
}

fn check_program(source: &Path) -> Output {
    Command::new(tc())
        .arg("check")
        .arg(source)
        .stdin(Stdio::null())
        .output()
        .expect("tc check")
}

fn run_interp(
    root: &Path,
    source: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    stdin: Option<&[u8]>,
) -> Output {
    let mut command = Command::new(tc());
    command.arg("interp").arg(source).current_dir(root);
    let mut full_args = Vec::new();
    if !args.is_empty() {
        full_args.push("--");
        full_args.extend_from_slice(args);
    }
    run_command(command, &full_args, env, stdin)
}

fn build_elf(root: &Path, source: &Path) -> PathBuf {
    let elf = root.join("program.elf");
    let output = Command::new(tc())
        .arg("build")
        .arg(source)
        .arg("-o")
        .arg(&elf)
        .stdin(Stdio::null())
        .output()
        .expect("tc build");
    assert!(
        output.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    elf
}

fn run_elf(
    root: &Path,
    elf: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    stdin: Option<&[u8]>,
) -> Output {
    let mut command = Command::new(elf);
    command.current_dir(root);
    run_command(command, args, env, stdin)
}

// The parity helper keeps every expected stream visible at each call site.
#[allow(clippy::too_many_arguments)]
fn assert_parity(
    tag: &str,
    source_text: &str,
    args: &[&str],
    env: &[(&str, &str)],
    stdin: Option<&[u8]>,
    expected_stdout: &str,
    expected_stderr: &str,
    expected_code: i32,
) {
    let root = temp_root(tag);
    let source = write_program(&root, source_text);
    let checked = check_program(&source);
    assert!(
        checked.status.success(),
        "{tag}: tc check failed: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let interp = run_interp(&root, &source, args, env, stdin);
    let elf_path = build_elf(&root, &source);
    let elf = run_elf(&root, &elf_path, args, env, stdin);
    for (name, output) in [("interp", &interp), ("elf", &elf)] {
        assert_eq!(
            output.status.code(),
            Some(expected_code),
            "{tag}: {name} exit code; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "{tag}: {name} stdout"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            expected_stderr,
            "{tag}: {name} stderr"
        );
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn that_anaphora_runs_on_interp_and_elf() {
    assert_parity(
        "that",
        "The total is 10.\nAdd 5 to that.\nShow that.\nIf that is more than 10, show \"large\".\nCheck that 15 is more than 10.\n",
        &[],
        &[],
        None,
        "15\nlarge\n",
        "",
        0,
    );
}

#[test]
fn case_and_math_phrases_run_on_interp_and_elf() {
    assert_parity(
        "case-math",
        concat!(
            "Show uppercase of \"hello, world\".\n",
            "Show lowercase of \"Hello, World\".\n",
            "The word is \"mixed Case\".\n",
            "Show uppercase of word.\n",
            "Show lowercase of word.\n",
            "Show round 3.6.\n",
            "Show round -2.6.\n",
            "Show round 2.4.\n",
            "Show rounded 3.4.\n",
            "Show round 2.5.\n",
            "Show round -2.5.\n",
            "Show floor of 3.9.\n",
            "Show floor of -2.1.\n",
            "Show ceiling of 3.1.\n",
            "Show ceiling of -2.9.\n",
            "Show 2 raised to 8.\n",
            "Show 3 to the power of 4.\n",
            "Show square of 7.\n",
            "Show cube of 3.\n",
            "Show 2 raised to 3 plus 1.\n",
            "Show 2 plus 3 raised to 2.\n",
            "Show (2 plus 3) raised to 2.\n",
        ),
        &[],
        &[],
        None,
        "HELLO, WORLD\nhello, world\nMIXED CASE\nmixed case\n4\n-3\n2\n3\n3\n-3\n3\n-3\n4\n-2\n256\n81\n49\n27\n9\n11\n25\n",
        "",
        0,
    );
}

#[test]
fn write_without_newline_and_stderr_run_on_interp_and_elf() {
    assert_parity(
        "terminal-io",
        concat!(
            "Write \"englishell> \".\n",
            "Show \"ready\".\n",
            "Write error \"warn\".\n",
            "Show error \"bad\".\n",
            "Print \"no newline \" without a newline.\n",
            "Show \"done\".\n",
            "Write 42.\n",
            "Write \" \".\n",
            "Show 3.5.\n",
        ),
        &[],
        &[],
        None,
        "englishell> ready\nno newline done\n42 3.5\n",
        "warnbad\n",
        0,
    );
}

#[test]
fn empty_line_is_not_eof_but_the_next_read_is() {
    assert_parity(
        "eof",
        concat!(
            "Let line be empty text.\n",
            "Let count be read a line into line.\n",
            "Show line.\n",
            "If reached end of input, show \"eof\".\n",
            "Let count be read a line into line.\n",
            "Show line.\n",
            "If reached end of input, show \"eof\".\n",
            "Let count be read a line into line.\n",
            "Show line.\n",
            "If reached end of input, show \"eof\".\n",
            "Let count be read a line into line.\n",
            "Show line.\n",
            "If reached end of input, show \"eof\".\n",
        ),
        &[],
        &[],
        Some(b"hello\n\nworld\n"),
        "hello\n\nworld\n\neof\n",
        "",
        0,
    );
}

#[test]
fn os_arguments_environment_and_paths_run_on_interp_and_elf() {
    let root = temp_root("os-args");
    let source = write_program(
        &root,
        concat!(
            "Show argument count.\n",
            "Show argument 1.\n",
            "Show environment variable \"TC_TEST_ENV\".\n",
            "Show current directory.\n",
            "Show path exists \"/tmp\".\n",
            "Show is directory \"/tmp\".\n",
            "Show is executable \"/bin/sh\".\n",
            "Show is executable \"/tmp\".\n",
        ),
    );
    let expected = format!(
        "3\nalpha\nvalue\n{}\ntrue\ntrue\ntrue\nfalse\n",
        root.display()
    );
    let interp = run_interp(
        &root,
        &source,
        &["alpha", "beta"],
        &[("TC_TEST_ENV", "value")],
        None,
    );
    let elf_path = build_elf(&root, &source);
    let elf = run_elf(
        &root,
        &elf_path,
        &["alpha", "beta"],
        &[("TC_TEST_ENV", "value")],
        None,
    );
    for (name, output) in [("interp", &interp), ("elf", &elf)] {
        assert_eq!(output.status.code(), Some(0), "{name} exit");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{name} stdout"
        );
        assert!(output.stderr.is_empty(), "{name} stderr");
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn run_forwards_program_arguments() {
    let root = temp_root("run-args");
    let source = write_program(&root, "Show argument count.\nShow argument 1.\n");
    let mut command = Command::new(tc());
    command.arg("run").arg(&source).current_dir(&root);
    let output = run_command(command, &["--", "alpha"], &[], None);
    assert_eq!(output.status.code(), Some(0), "run exit");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2\nalpha\n",
        "run stdout"
    );
    assert!(output.stderr.is_empty(), "run stderr");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn os_change_directory_and_list_directory_run_on_interp_and_elf() {
    let root = temp_root("os-list");
    let listing = root.join("listing");
    fs::create_dir_all(&listing).expect("listing dir");
    for name in ["b.txt", "a.txt", "c.txt"] {
        fs::write(listing.join(name), name).expect("entry");
    }
    let listing_text = listing.display().to_string();
    let source = write_program(
        &root,
        &format!(
            concat!(
                "Show change directory to \"{path}\".\n",
                "Show current directory.\n",
                "The entries are list directory \"{path}\".\n",
                "Show the number of items in entries.\n",
                "For each entry in entries, show entry.\n",
            ),
            path = listing_text
        ),
    );
    let expected = format!("0\n{listing_text}\n3\na.txt\nb.txt\nc.txt\n");
    let interp = run_interp(&root, &source, &[], &[], None);
    let elf_path = build_elf(&root, &source);
    let elf = run_elf(&root, &elf_path, &[], &[], None);
    for (name, output) in [("interp", &interp), ("elf", &elf)] {
        assert_eq!(output.status.code(), Some(0), "{name} exit");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{name} stdout"
        );
        assert!(output.stderr.is_empty(), "{name} stderr");
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn os_exit_code_runs_on_interp_and_elf() {
    assert_parity(
        "os-exit",
        "Show \"before\".\nExit with code 7.\nShow \"after\".\n",
        &[],
        &[],
        None,
        "before\n",
        "",
        7,
    );
}
