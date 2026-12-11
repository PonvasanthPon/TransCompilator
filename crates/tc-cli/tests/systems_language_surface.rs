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

#[test]
fn find_executable_resolves_path_and_reports_missing() {
    let root = temp_root("find-exec");
    let source = write_program(
        &root,
        "Use os, string.\nShow find executable \"sh\".\nShow find executable \"nonexistent_cmd_xyz\".\n",
    );
    let interp = run_interp(&root, &source, &[], &[], None);
    let elf_path = build_elf(&root, &source);
    let elf = run_elf(&root, &elf_path, &[], &[], None);
    for (name, output) in [("interp", &interp), ("elf", &elf)] {
        assert_eq!(output.status.code(), Some(0), "{name} exit");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines = stdout.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 2, "{name} lines: {stdout:?}");
        assert!(lines[0].ends_with("/sh"), "{name} path: {}", lines[0]);
        assert!(lines[1].is_empty(), "{name} missing: {}", lines[1]);
        assert!(output.stderr.is_empty(), "{name} stderr");
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn run_command_returns_child_exit_code_on_interp_and_elf() {
    assert_parity(
        "run-command",
        concat!(
            "Use os, string, list.\n",
            "Let flag be create text from \"-c\" of length 2.\n",
            "Let body be create text from \"exit 42\" of length 7.\n",
            "Let args be List of TcString.\n",
            "push flag to address of args.\n",
            "push body to address of args.\n",
            "Let code be run command \"/bin/sh\" with args.\n",
            "Show code.\n",
        ),
        &[],
        &[],
        None,
        "42\n",
        "",
        0,
    );
}

#[test]
fn capture_output_and_custom_environment_run_on_interp_and_elf() {
    assert_parity(
        "capture-output",
        concat!(
            "Use os, string, list.\n",
            "Let word be create text from \"hello from englishell\" of length 21.\n",
            "Let args be List of TcString.\n",
            "push word to address of args.\n",
            "Let got be capture output of \"/bin/echo\" with args.\n",
            "Write got.\n",
        ),
        &[],
        &[],
        None,
        "hello from englishell\n",
        "",
        0,
    );
    assert_parity(
        "capture-environment",
        concat!(
            "Use os, string, list.\n",
            "Let flag be create text from \"-c\" of length 2.\n",
            "Let body be create text from \"echo $FOO\" of length 9.\n",
            "Let args be List of TcString.\n",
            "push flag to address of args.\n",
            "push body to address of args.\n",
            "Let setting be create text from \"FOO=bar\" of length 7.\n",
            "Let env be List of TcString.\n",
            "push setting to address of env.\n",
            "Let got be capture output of \"/bin/sh\" with args and environment env.\n",
            "Write got.\n",
        ),
        &[],
        &[],
        None,
        "bar\n",
        "",
        0,
    );
}

#[test]
fn redirection_and_append_write_real_files_on_interp_and_elf() {
    let root = temp_root("redirection");
    let input = root.join("input.txt");
    fs::write(&input, "hello redirection\n").expect("input");
    let output = root.join("output.txt");
    let source = write_program(
        &root,
        &format!(
            concat!(
                "Use os, string, list.\n",
                "Let flag be create text from \"-c\" of length 2.\n",
                "Let body be create text from \"cat\" of length 3.\n",
                "Let args be List of TcString.\n",
                "push flag to address of args.\n",
                "push body to address of args.\n",
                "Let code be run command \"/bin/sh\" with args input \"{input}\" output \"{output}\" append false.\n",
                "Show code.\n",
            ),
            input = input.display(),
            output = output.display()
        ),
    );
    for (name, runner) in [("interp", 0), ("elf", 1)] {
        let _ = fs::remove_file(&output);
        let result = if runner == 0 {
            run_interp(&root, &source, &[], &[], None)
        } else {
            let elf = build_elf(&root, &source);
            run_elf(&root, &elf, &[], &[], None)
        };
        assert_eq!(result.status.code(), Some(0), "{name} exit");
        assert_eq!(
            String::from_utf8_lossy(&result.stdout),
            "0\n",
            "{name} stdout"
        );
        assert_eq!(
            fs::read_to_string(&output).expect("redirected output"),
            "hello redirection\n",
            "{name} redirected file"
        );
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn pipeline_connects_stages_and_redirects_on_interp_and_elf() {
    assert_parity(
        "pipeline",
        concat!(
            "Use os, string, list.\n",
            "Let first be create text from \"printf banana\\napple\\ncherry\\n\" of length 27.\n",
            "Let second be create text from \"sort\" of length 4.\n",
            "Let third be create text from \"head -n 1\" of length 9.\n",
            "Let stages be List of TcString.\n",
            "push first to address of stages.\n",
            "push second to address of stages.\n",
            "push third to address of stages.\n",
            "Let code be run pipeline stages.\n",
        ),
        &[],
        &[],
        None,
        "apple\n",
        "",
        0,
    );

    let root = temp_root("pipeline-redirect");
    let input = root.join("input.txt");
    let output = root.join("output.txt");
    fs::write(&input, "zebra\napple\nmango\n").expect("pipeline input");
    let source = write_program(
        &root,
        &format!(
            concat!(
                "Use os, string, list.\n",
                "Let first be create text from \"cat\" of length 3.\n",
                "Let second be create text from \"sort\" of length 4.\n",
                "Let stages be List of TcString.\n",
                "push first to address of stages.\n",
                "push second to address of stages.\n",
                "Let code be run pipeline stages input \"{input}\" output \"{output}\" append false.\n",
            ),
            input = input.display(),
            output = output.display()
        ),
    );
    for (name, runner) in [("interp", 0), ("elf", 1)] {
        let _ = fs::remove_file(&output);
        let result = if runner == 0 {
            run_interp(&root, &source, &[], &[], None)
        } else {
            let elf = build_elf(&root, &source);
            run_elf(&root, &elf, &[], &[], None)
        };
        assert_eq!(result.status.code(), Some(0), "{name} exit");
        assert_eq!(
            fs::read_to_string(&output).expect("pipeline output"),
            "apple\nmango\nzebra\n",
            "{name} pipeline file"
        );
    }
    let append = root.join("append.txt");
    let append_source = write_program(
        &root,
        &format!(
            concat!(
                "Use os, string, list.\n",
                "Let first line be create text from \"echo first\" of length 10.\n",
                "Let first stages be List of TcString.\n",
                "push first line to address of first stages.\n",
                "Let first code be run pipeline first stages saving output to \"{append}\".\n",
                "Let second line be create text from \"echo second\" of length 11.\n",
                "Let second stages be List of TcString.\n",
                "push second line to address of second stages.\n",
                "Let second code be run pipeline second stages appending output to \"{append}\".\n",
            ),
            append = append.display()
        ),
    );
    for (name, runner) in [("interp", 0), ("elf", 1)] {
        let _ = fs::remove_file(&append);
        let result = if runner == 0 {
            run_interp(&root, &append_source, &[], &[], None)
        } else {
            let elf = build_elf(&root, &append_source);
            run_elf(&root, &elf, &[], &[], None)
        };
        assert_eq!(result.status.code(), Some(0), "{name} append exit");
        assert_eq!(
            fs::read_to_string(&append).expect("pipeline append output"),
            "first\nsecond\n",
            "{name} pipeline append"
        );
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn subfolder_modules_resolve_relative_paths_and_reject_escape() {
    let root = temp_root("subfolder-modules");
    let src = root.join("src");
    let repl = src.join("repl");
    fs::create_dir_all(&repl).expect("repl dir");
    fs::write(
        repl.join("basic.eng"),
        concat!(
            "Use core.\n\n",
            "Publicly, to get basic value, named basic_value, giving a whole number.\n",
            "Call this as \"basic value\".\n",
            "Give back 7.\n",
        ),
    )
    .expect("basic");
    fs::write(
        repl.join("loop.eng"),
        concat!(
            "Use repl/basic.\n\n",
            "Publicly, to get loop value, named loop_value, giving a whole number.\n",
            "Call this as \"loop value\".\n",
            "Give back basic value.\n",
        ),
    )
    .expect("loop");
    let main = src.join("main.eng");
    fs::write(&main, "Use repl/loop.\n\nShow loop value.\n").expect("main");
    let checked = check_program(&main);
    assert!(
        checked.status.success(),
        "subfolder check: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let interp = run_interp(&root, &main, &[], &[], None);
    assert_eq!(interp.status.code(), Some(0), "subfolder interp exit");
    assert_eq!(String::from_utf8_lossy(&interp.stdout), "7\n");
    let elf_path = build_elf(&root, &main);
    let elf = run_elf(&root, &elf_path, &[], &[], None);
    assert_eq!(elf.status.code(), Some(0), "subfolder elf exit");
    assert_eq!(String::from_utf8_lossy(&elf.stdout), "7\n");

    let quoted = src.join("quoted.eng");
    fs::write(&quoted, "Use \"repl/loop\".\n\nShow loop value.\n").expect("quoted");
    let quoted_check = check_program(&quoted);
    assert!(
        quoted_check.status.success(),
        "quoted subfolder check: {}",
        String::from_utf8_lossy(&quoted_check.stderr)
    );

    let escape = src.join("escape.eng");
    fs::write(&escape, "Use ../outside.\n\nShow outside value.\n").expect("escape");
    let escaped = check_program(&escape);
    assert!(!escaped.status.success(), "escape import passed");
    let stderr = String::from_utf8_lossy(&escaped.stderr);
    assert!(stderr.contains("TC-E304"), "{stderr}");
    assert!(stderr.contains("escapes"), "{stderr}");

    let quoted_escape = src.join("quoted_escape.eng");
    fs::write(
        &quoted_escape,
        "Use \"repl/../../outside\".\n\nShow outside value.\n",
    )
    .expect("quoted escape");
    let quoted_escaped = check_program(&quoted_escape);
    assert!(!quoted_escaped.status.success(), "quoted escape passed");
    let stderr = String::from_utf8_lossy(&quoted_escaped.stderr);
    assert!(stderr.contains("TC-E304"), "{stderr}");
    assert!(stderr.contains("escapes"), "{stderr}");

    let cycle = src.join("cycle");
    fs::create_dir_all(&cycle).expect("cycle dir");
    fs::write(cycle.join("a.eng"), "Use b.\nShow b value.\n").expect("cycle a");
    fs::write(
        cycle.join("b.eng"),
        concat!(
            "Use a.\n",
            "Publicly, to get b value, named b_value, giving a whole number.\n",
            "Call this as \"b value\".\n",
            "Give back 7.\n",
        ),
    )
    .expect("cycle b");
    let cycled = check_program(&cycle.join("a.eng"));
    assert!(!cycled.status.success(), "subfolder cycle passed");
    let stderr = String::from_utf8_lossy(&cycled.stderr);
    assert!(stderr.contains("TC-E304"), "{stderr}");
    assert!(stderr.contains("circular import"), "{stderr}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn signal_control_returns_zero_on_interp_and_elf() {
    assert_parity(
        "signals",
        "Use os.\nShow ignore interrupt signal.\nShow restore interrupt signal.\n",
        &[],
        &[],
        None,
        "0\n0\n",
        "",
        0,
    );
}

#[test]
fn local_sibling_modules_work_across_cli_commands() {
    let root = temp_root("local-modules");
    fs::write(
        root.join("helper_a.eng"),
        concat!(
            "Use core.\n\n",
            "Publicly, to get alpha, named helper_alpha, giving a whole number.\n",
            "Call this as \"alpha value\".\n",
            "Give back 20.\n",
        ),
    )
    .expect("helper a");
    fs::write(
        root.join("helper_b.eng"),
        concat!(
            "Use core.\n\n",
            "Publicly, to get beta, named helper_beta, giving a whole number.\n",
            "Call this as \"beta value\".\n",
            "Give back 22.\n",
        ),
    )
    .expect("helper b");
    let main = root.join("main.eng");
    fs::write(
        &main,
        "Use helper_a.\nUse helper_b.\n\nShow alpha value.\nShow beta value.\n",
    )
    .expect("main");
    let checked = check_program(&main);
    assert!(
        checked.status.success(),
        "tc check: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let interp = run_interp(&root, &main, &[], &[], None);
    assert_eq!(interp.status.code(), Some(0), "interp exit");
    assert_eq!(String::from_utf8_lossy(&interp.stdout), "20\n22\n");
    let elf_path = build_elf(&root, &main);
    let elf = run_elf(&root, &elf_path, &[], &[], None);
    assert_eq!(elf.status.code(), Some(0), "elf exit");
    assert_eq!(String::from_utf8_lossy(&elf.stdout), "20\n22\n");
    let ran = Command::new(tc())
        .arg("run")
        .arg(&main)
        .stdin(Stdio::null())
        .output()
        .expect("tc run");
    assert!(
        ran.status.success(),
        "tc run: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "20\n22\n");
    let tested = Command::new(tc())
        .arg("test")
        .arg(&main)
        .stdin(Stdio::null())
        .output()
        .expect("tc test");
    assert!(
        tested.status.success(),
        "tc test: {}",
        String::from_utf8_lossy(&tested.stderr)
    );
    assert!(String::from_utf8_lossy(&tested.stdout).contains("1 passed"));

    let circular = root.join("circular");
    fs::create_dir_all(&circular).expect("circular dir");
    fs::write(circular.join("a.eng"), "Use b.\nShow b value.\n").expect("a");
    fs::write(
        circular.join("b.eng"),
        concat!(
            "Use a.\n",
            "Publicly, to get b value, named b_value, giving a whole number.\n",
            "Call this as \"b value\".\n",
            "Give back 7.\n",
        ),
    )
    .expect("b");
    let failed = Command::new(tc())
        .arg("check")
        .arg(circular.join("a.eng"))
        .stdin(Stdio::null())
        .output()
        .expect("circular check");
    assert!(
        !failed.status.success(),
        "circular import unexpectedly passed"
    );
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert!(stderr.contains("circular import"), "{stderr}");
    assert!(stderr.contains("TC-E304"), "{stderr}");
    let _ = fs::remove_dir_all(root);
}
