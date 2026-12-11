//! Englishell Step 2 parity: the approved lexer forms must lower through the
//! real front end and behave the same on the interpreter and static ELF64.

use std::fs;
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
    let root = std::env::temp_dir().join(format!("tc_step2_{tag}_{}_{stamp}", std::process::id()));
    fs::create_dir_all(&root).expect("temp root");
    root
}

fn write_file(root: &Path, relative: &str, source: &str) -> PathBuf {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("source directory");
    }
    fs::write(&path, source).expect("write source");
    path
}

fn run(mut command: Command) -> Output {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run command")
}

fn check(root: &Path, source: &Path) -> Output {
    run({
        let mut command = Command::new(tc());
        command.arg("check").arg(source).current_dir(root);
        command
    })
}

fn interp(root: &Path, source: &Path) -> Output {
    run({
        let mut command = Command::new(tc());
        command.arg("interp").arg(source).current_dir(root);
        command
    })
}

fn build(root: &Path, source: &Path, elf: &Path) -> Output {
    run({
        let mut command = Command::new(tc());
        command
            .arg("build")
            .arg(source)
            .arg("-o")
            .arg(elf)
            .current_dir(root);
        command
    })
}

fn run_elf(root: &Path, elf: &Path) -> Output {
    run({
        let mut command = Command::new(elf);
        command.current_dir(root);
        command
    })
}

const SCANNER: &str = concat!(
    "Welcome back to the stream. This paragraph is only background for the reader.\n",
    "\n",
    "Use core, string, and list.\n",
    "\n",
    "First, two tiny helpers so the loop stays readable.\n",
    "\n",
    "To check if a mark of text is space, giving a flag.\n",
    "If mark is \" \" or \"\\t\", give back true. Otherwise, give back false.\n",
    "\n",
    "To check if a mark of text is an operator, giving a flag.\n",
    "If mark is \"|\", \";\", \"<\", or \">\", give back true. Otherwise, give back false.\n",
    "\n",
    "Now for a tiny scanner. We keep state in multi-word variables.\n",
    "\n",
    "Publicly, to scan a line of text, giving a list of text.\n",
    "Start with tokens as an empty list of text, current as empty text, and has word as false. Start with in single as false, in double as false, and escaped as false. Let total be the length of line and index be 0.\n",
    "\n",
    "Repeat while index is less than total.\n",
    "Let ch be the character at index in line. Increment index by 1.\n",
    "\n",
    "If escaped is true, append ch to current, set has word to true, set escaped to false, and continue.\n",
    "If in single is true. If ch is \"'\", set in single to false and continue. Otherwise, append ch to current, set has word to true, and continue.\n",
    "\n",
    "Inside double quotes, only a backslash or closing quote is special; everything else stays literal.\n",
    "If in double is true. If ch is \"\\\"\", set in double to false and continue. If ch is \"\\\\\", set escaped to true and continue. Otherwise, append ch to current, set has word to true, and continue.\n",
    "\n",
    "Outside quotes, a hash starts a comment and stops the scan for the rest of the line.\n",
    "If ch is \"#\", stop the loop.\n",
    "If ch is \"'\", set in single to true, set has word to true, and continue.\n",
    "If ch is \"\\\"\", set in double to true, set has word to true, and continue.\n",
    "If ch is \"\\\\\", set escaped to true, set has word to true, and continue.\n",
    "\n",
    "Whitespace ends the word we were building.\n",
    "If check if ch is space. If has word is true, add current to tokens, set current to empty text, and set has word to false. Continue.\n",
    "\n",
    "Now handle two-character operators like >>, &&, and || before falling back to single-character ones.\n",
    "If index is less than total. Let next be the character at index in line. If (ch is \">\" and next is \">\") or (ch is \"&\" and next is \"&\") or (ch is \"|\" and next is \"|\"). If has word is true, add current to tokens, set current to empty text, and set has word to false. Add ch joined with next to tokens, increment index by 1, and continue.\n",
    "\n",
    "If check if ch is an operator. If has word is true, add current to tokens, set current to empty text, and set has word to false. Add ch to tokens and continue.\n",
    "\n",
    "Anything else is just a normal character belonging to the current word.\n",
    "Append ch to current and set has word to true.\n",
    "\n",
    "When the loop finishes, flush any final word still sitting in the buffer.\n",
    "If has word is true, add current to tokens. Give back tokens.\n",
);

const CALLER: &str = concat!(
    "Use core, io, string, list, and lexer/scan.\n",
    "\n",
    "Let sample be create text from \"echo \\\"a b\\\"|>>\" of length 13.\n",
    "Let words be scan sample.\n",
    "Show the length of words.\n",
    "Show item 0 of words.\n",
    "Show item 1 of words.\n",
    "Show item 2 of words.\n",
    "Show item 3 of words.\n",
    "\n",
    "Let commented be create text from \"one # two\" of length 9.\n",
    "Let kept be scan commented.\n",
    "Show the length of kept.\n",
    "Show item 0 of kept.\n",
);

#[test]
fn approved_lexer_forms_run_on_interp_and_elf() {
    let root = temp_root("lexer");
    let scanner = write_file(&root, "src/lexer/scan.eng", SCANNER);
    let caller = write_file(&root, "src/main.eng", CALLER);

    let checked = check(&root, &caller);
    assert!(
        checked.status.success(),
        "tc check failed: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let standalone = check(&root, &scanner);
    assert!(
        standalone.status.success(),
        "standalone lexer check failed: {}",
        String::from_utf8_lossy(&standalone.stderr)
    );

    let expected = "4\necho\na b\n|\n>>\n1\none\n";
    let interpreted = interp(&root, &caller);
    assert!(
        interpreted.status.success(),
        "tc interp failed: {}",
        String::from_utf8_lossy(&interpreted.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&interpreted.stdout),
        expected,
        "interpreter output"
    );

    let elf = root.join("program.elf");
    let built = build(&root, &caller, &elf);
    assert!(
        built.status.success(),
        "tc build failed: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let executed = run_elf(&root, &elf);
    assert!(
        executed.status.success(),
        "static ELF failed: {}",
        String::from_utf8_lossy(&executed.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&executed.stdout),
        expected,
        "static ELF output"
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn nested_import_resolves_from_the_entry_ancestor_root() {
    let root = temp_root("imports");
    write_file(
        &root,
        "src/lexer/scan.eng",
        "Use core.\nPublicly, to twice value (a whole number), giving a whole number.\nGive back value plus value.\n",
    );
    write_file(
        &root,
        "src/repl/basic.eng",
        "Use core and lexer/scan.\nPublicly, to answer value (a whole number), giving a whole number.\nGive back twice value.\n",
    );
    let main = write_file(
        &root,
        "src/main.eng",
        "Use core, io, and repl/basic.\nShow answer 21.\n",
    );
    let basic = root.join("src/repl/basic.eng");

    let standalone = check(&root, &basic);
    assert!(
        standalone.status.success(),
        "standalone nested check failed: {}",
        String::from_utf8_lossy(&standalone.stderr)
    );

    let interpreted = interp(&root, &main);
    assert!(
        interpreted.status.success(),
        "nested interp failed: {}",
        String::from_utf8_lossy(&interpreted.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&interpreted.stdout), "42\n");

    let _ = fs::remove_dir_all(root);
}
