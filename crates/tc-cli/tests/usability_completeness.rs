//! CSV/JSON, stdin/file prose, structured diagnostics, and `tc check`/`tc test`.

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_root(tag: &str) -> PathBuf {
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "tc_r1_usability_{}_{}_{tag}",
        std::process::id(),
        counter
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("temp root");
    path
}

fn tc() -> &'static str {
    env!("CARGO_BIN_EXE_tc")
}

fn write_program(root: &Path, source: &str) -> PathBuf {
    let path = root.join("program.eng");
    fs::write(&path, source).expect("program");
    path
}

fn run_with_stdin(mut command: Command, stdin: &[u8]) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tc");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stdin)
        .expect("write stdin");
    child.wait_with_output().expect("wait tc")
}

fn run_interp(source: &Path, cwd: &Path, stdin: &[u8]) -> Output {
    let mut command = Command::new(tc());
    command.arg("interp").arg("--cwd").arg(cwd).arg(source);
    run_with_stdin(command, stdin)
}

fn run_elf(source: &Path, cwd: &Path, stdin: &[u8]) -> Output {
    let mut command = Command::new(tc());
    command.arg("run").arg(source).current_dir(cwd);
    run_with_stdin(command, stdin)
}

fn assert_parity(tag: &str, source: &str, stdin: &[u8], expected_stdout: &str) {
    let root = temp_root(tag);
    let program = write_program(&root, source);
    let interp_dir = root.join("interp");
    let elf_dir = root.join("elf");
    fs::create_dir_all(&interp_dir).expect("interp dir");
    fs::create_dir_all(&elf_dir).expect("elf dir");

    let interpreted = run_interp(&program, &interp_dir, stdin);
    let native = run_elf(&program, &elf_dir, stdin);

    assert_eq!(
        interpreted.status.code(),
        native.status.code(),
        "{tag}: exit parity"
    );
    assert_eq!(
        interpreted.stdout,
        native.stdout,
        "{tag}: stdout parity\ninterp stderr: {}\nelf stderr: {}",
        String::from_utf8_lossy(&interpreted.stderr),
        String::from_utf8_lossy(&native.stderr)
    );
    assert_eq!(interpreted.stderr, native.stderr, "{tag}: stderr parity");
    assert_eq!(
        String::from_utf8_lossy(&interpreted.stdout),
        expected_stdout,
        "{tag}: stdout"
    );
    assert!(interpreted.status.success(), "{tag}: interp exit");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn csv_row_count_and_cells() {
    assert_parity(
        "csv-count",
        concat!(
            "Show csv row count of \"name,score\\nAda,10\\nBob,20\\n\".\n",
            "Show csv cell 1, 0 of \"name,score\\nAda,10\\nBob,20\\n\".\n",
            "Show csv cell 2, 1 of \"name,score\\nAda,10\\nBob,20\\n\".\n",
        ),
        b"",
        "3\nAda\n20\n",
    );
}

#[test]
fn csv_quoted_comma_field() {
    assert_parity(
        "csv-quoted",
        "Show csv cell 1, 1 of \"name,city\\nAda,\\\"Chennai, IN\\\"\\n\".\n",
        b"",
        "Chennai, IN\n",
    );
}

#[test]
fn csv_numeric_column_sum_skips_header() {
    assert_parity(
        "csv-sum",
        "Show csv column 1 sum of \"name,score\\nAda,10\\nBob,20\\n\".\n",
        b"",
        "30\n",
    );
}

#[test]
fn csv_numeric_column_sum_from_row() {
    assert_parity(
        "csv-sum-row",
        "Show csv column 1 sum from row 2 of \"name,score\\nAda,10\\nBob,20\\n\".\n",
        b"",
        "20\n",
    );
}

#[test]
fn csv_number_cell() {
    assert_parity(
        "csv-number",
        "Show csv number 2, 1 of \"name,score\\nAda,10\\nBob,20\\n\".\n",
        b"",
        "20\n",
    );
}

#[test]
fn csv_empty_rows_are_ignored() {
    assert_parity(
        "csv-empty-row",
        "Show csv row count of \"a,b\\n\\n1,2\\n\".\n",
        b"",
        "2\n",
    );
}

#[test]
fn csv_cell_trims_spaces() {
    assert_parity(
        "csv-trim",
        "Show csv cell 1, 0 of \"a,b\\n  Ada  , 10\\n\".\n",
        b"",
        "Ada\n",
    );
}

#[test]
fn csv_auto_loads_without_use() {
    assert_parity(
        "csv-auto",
        "Show csv row count of \"x\\ny\\n\".\n",
        b"",
        "2\n",
    );
}

#[test]
fn json_text_value() {
    assert_parity(
        "json-text",
        "Show json text \"name\" of \"{\\\"name\\\": \\\"Ada\\\"}\".\n",
        b"",
        "Ada\n",
    );
}

#[test]
fn json_number_value() {
    assert_parity(
        "json-number",
        "Show json number \"age\" of \"{\\\"age\\\": -42}\".\n",
        b"",
        "-42\n",
    );
}

#[test]
fn json_bool_value() {
    assert_parity(
        "json-bool",
        "If json flag \"active\" of \"{\\\"active\\\": true}\", show \"yes\".\n",
        b"",
        "yes\n",
    );
}

#[test]
fn json_has_key_condition() {
    assert_parity(
        "json-has",
        concat!(
            "Check that json has \"city\" in \"{\\\"city\\\": \\\"Madurai\\\"}\".\n",
            "Show \"found\".\n",
        ),
        b"",
        "found\n",
    );
}

#[test]
fn json_array_items() {
    assert_parity(
        "json-array",
        concat!(
            "Show json item 0 of \"[10, 20, 30]\".\n",
            "Show json item 2 of \"[10, 20, 30]\".\n",
            "Show json item 1 of \"[\\\"a\\\", \\\"b\\\"]\".\n",
        ),
        b"",
        "10\n30\nb\n",
    );
}

#[test]
fn json_format_text_fragment() {
    assert_parity(
        "json-format-text",
        "Show format json text \"city\" as \"Madurai\".\n",
        b"",
        "\"city\": \"Madurai\"\n",
    );
}

#[test]
fn json_format_number_fragment() {
    assert_parity(
        "json-format-number",
        "Show format json number \"age\" as 42.\n",
        b"",
        "\"age\": 42\n",
    );
}

#[test]
fn json_auto_loads_without_use() {
    assert_parity(
        "json-auto",
        "Show json text \"name\" of \"{\\\"name\\\": \\\"Ada\\\"}\".\n",
        b"",
        "Ada\n",
    );
}

#[test]
fn stdin_ask_and_read_line() {
    assert_parity(
        "stdin-ask",
        concat!(
            "Let name be create an empty text.\n",
            "Ask \"Name: \" and store in name.\n",
            "Show name.\n",
            "Let city be create an empty text.\n",
            "Read a line into city.\n",
            "Show city.\n",
            "Release text address of name.\n",
            "Release text address of city.\n",
        ),
        b"Ada\nMadurai\n",
        "Name: Ada\nMadurai\n",
    );
}

#[test]
fn stdin_read_line_without_prompt() {
    assert_parity(
        "stdin-line",
        concat!(
            "Let line be create an empty text.\n",
            "Read a line into line.\n",
            "Show line.\n",
            "Release text address of line.\n",
        ),
        b"hello world\n",
        "hello world\n",
    );
}

#[test]
fn stdin_crlf_is_stripped() {
    assert_parity(
        "stdin-crlf",
        concat!(
            "Let line be create an empty text.\n",
            "Read a line into line.\n",
            "Show line.\n",
            "Release text address of line.\n",
        ),
        b"hello\r\n",
        "hello\n",
    );
}

#[test]
fn stdin_ask_for_alias() {
    assert_parity(
        "stdin-ask-for",
        concat!(
            "Let name be create an empty text.\n",
            "Ask \"Name: \" for name.\n",
            "Show name.\n",
            "Release text address of name.\n",
        ),
        b"Ada\n",
        "Name: Ada\n",
    );
}

#[test]
fn file_write_and_read_text() {
    let root = temp_root("file-text");
    let program = write_program(
        &root,
        concat!(
            "Write \"hello file\" to file \"note.txt\".\n",
            "Let contents be read file \"note.txt\".\n",
            "Show contents.\n",
            "Release text address of contents.\n",
        ),
    );
    let interp_dir = root.join("interp");
    let elf_dir = root.join("elf");
    fs::create_dir_all(&interp_dir).expect("interp dir");
    fs::create_dir_all(&elf_dir).expect("elf dir");
    let interpreted = run_interp(&program, &interp_dir, b"");
    let native = run_elf(&program, &elf_dir, b"");
    assert!(interpreted.status.success(), "{interpreted:?}");
    assert!(native.status.success(), "{native:?}");
    assert_eq!(interpreted.stdout, b"hello file\n");
    assert_eq!(interpreted.stdout, native.stdout);
    assert_eq!(
        fs::read(interp_dir.join("note.txt")).expect("interp file"),
        fs::read(elf_dir.join("note.txt")).expect("elf file")
    );
    assert_eq!(
        fs::read(interp_dir.join("note.txt")).expect("interp file"),
        b"hello file"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn file_read_into_variable() {
    let root = temp_root("file-into");
    let program = write_program(
        &root,
        concat!(
            "Write \"roundtrip\" to file \"read.txt\".\n",
            "Let loaded be create an empty text.\n",
            "Read file \"read.txt\" into loaded.\n",
            "Show loaded.\n",
            "Release text address of loaded.\n",
        ),
    );
    let interp_dir = root.join("interp");
    let elf_dir = root.join("elf");
    fs::create_dir_all(&interp_dir).expect("interp dir");
    fs::create_dir_all(&elf_dir).expect("elf dir");
    let interpreted = run_interp(&program, &interp_dir, b"");
    let native = run_elf(&program, &elf_dir, b"");
    assert_eq!(interpreted.stdout, b"roundtrip\n");
    assert_eq!(interpreted.stdout, native.stdout);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn file_contents_assignment() {
    let root = temp_root("file-assignment");
    let program = write_program(
        &root,
        concat!(
            "Save \"saved\" to file \"save.txt\".\n",
            "The contents is read file \"save.txt\".\n",
            "Show contents.\n",
            "Release text address of contents.\n",
        ),
    );
    let interp_dir = root.join("interp");
    fs::create_dir_all(&interp_dir).expect("interp dir");
    let interpreted = run_interp(&program, &interp_dir, b"");
    assert!(interpreted.status.success(), "{interpreted:?}");
    assert_eq!(interpreted.stdout, b"saved\n");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn check_valid_program() {
    let root = temp_root("check-valid");
    let program = write_program(&root, "Show 1 plus 1.\n");
    let output = Command::new(tc())
        .arg("check")
        .arg(&program)
        .output()
        .expect("tc check");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("verified Core-7 IR"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn check_structured_error() {
    let root = temp_root("check-error");
    let program = write_program(&root, "Printt 5.\n");
    let output = Command::new(tc())
        .arg("check")
        .arg(&program)
        .output()
        .expect("tc check");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    for needle in [
        "error[TC-E201]",
        "Where:",
        "Why:",
        "Fix:",
        "did you mean 'print'?",
        ":1:1: Lowering:",
    ] {
        assert!(stderr.contains(needle), "missing `{needle}`:\n{stderr}");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn lsp_diagnostic_carries_code() {
    let root = temp_root("lsp-code");
    let program = write_program(&root, "Printt 5.\n");
    let text = fs::read_to_string(&program).expect("source");
    let uri = format!("file://{}", program.display());
    let messages = [
        serde_free_json(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{\"processId\":null,\"rootUri\":\"file://{}\",\"capabilities\":{{}}}}}}",
            root.display()
        )),
        serde_free_json("{\"jsonrpc\":\"2.0\",\"method\":\"initialized\",\"params\":{}}"),
        serde_free_json(&format!(
            "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/didOpen\",\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\",\"languageId\":\"tc-eng\",\"version\":1,\"text\":{}}}}}}}",
            json_string(&text)
        )),
        serde_free_json("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"shutdown\",\"params\":null}"),
        serde_free_json("{\"jsonrpc\":\"2.0\",\"method\":\"exit\",\"params\":null}"),
    ];
    let mut wire = String::new();
    for message in &messages {
        write!(wire, "Content-Length: {}\r\n\r\n{}", message.len(), message).expect("wire");
    }
    let lsp = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/tc-lsp");
    if !lsp.exists() {
        let _ = fs::remove_dir_all(&root);
        return;
    }
    let output = run_with_stdin(
        {
            let mut command = Command::new(lsp);
            command.arg("--stdio");
            command
        },
        wire.as_bytes(),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("\"code\":\"TC-E201\""), "{stdout}");
    let _ = fs::remove_dir_all(&root);
}

fn json_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            other => output.push(other),
        }
    }
    output.push('"');
    output
}

fn serde_free_json(value: &str) -> String {
    value.to_string()
}

#[test]
fn tc_test_expect_pass() {
    let root = temp_root("test-pass");
    let program = write_program(
        &root,
        "Expect 1 plus 1 to be 2.\nCheck that 3 is more than 2.\n",
    );
    let output = Command::new(tc())
        .arg("test")
        .arg(&program)
        .output()
        .expect("tc test");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed, 0 failed"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tc_test_expect_fail() {
    let root = temp_root("test-fail");
    let program = write_program(&root, "Expect 1 to be 2.\n");
    let output = Command::new(tc())
        .arg("test")
        .arg(&program)
        .output()
        .expect("tc test");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("0 passed, 1 failed"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("expectation failed"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tc_test_directory_summary() {
    let root = temp_root("test-dir");
    fs::write(root.join("pass.eng"), "Expect 2 to be 2.\n").expect("pass");
    fs::write(root.join("fail.eng"), "Expect 2 to be 3.\n").expect("fail");
    let output = Command::new(tc())
        .arg("test")
        .arg(&root)
        .output()
        .expect("tc test");
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("1 passed, 1 failed"), "{stdout}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tc_test_elf_mode() {
    let root = temp_root("test-elf");
    let program = write_program(&root, "Expect 4 to be 4.\n");
    let output = Command::new(tc())
        .arg("test")
        .arg("--elf")
        .arg(&program)
        .output()
        .expect("tc test");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed, 0 failed"));
    let _ = fs::remove_dir_all(&root);
}
