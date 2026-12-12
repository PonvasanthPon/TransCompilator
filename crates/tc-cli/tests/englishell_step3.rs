//! Englishell Step 3 parity: navigation/execution headers, inline action
//! chains, text assignment, and boolean suffixes must agree on interp + ELF64.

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
    let root = std::env::temp_dir().join(format!("tc_step3_{tag}_{}_{stamp}", std::process::id()));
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

const EXEC_LIB: &str = concat!(
    "Use core, io, string, list, os.\n",
    "\n",
    "Publicly, to choose tokens as a list of text, giving a whole number.\n",
    "Let count be the length of tokens. Start with target as empty text and seen as false.\n",
    "If count is 1, set target to \"one\". Otherwise, set target to item 1 of tokens.\n",
    "If target is empty, write error \"empty: \", show error target, and give back 1.\n",
    "Show target.\n",
    "Give back 0.\n",
    "\n",
    "Publicly, to route tokens as a list of text, giving a whole number.\n",
    "If item 0 of tokens is \"go\", give back choose tokens.\n",
    "If path exists \"/definitely-not-here\" is false, show \"missing\".\n",
    "Give back 0.\n",
    "\n",
    "Publicly, to collect tokens as a list of text, giving a whole number.\n",
    "Let move be an empty list of text.\n",
    "Add \"cd\" to move, add item 0 of tokens to move, and show the length of move.\n",
    "Give back 0.\n",
);

const EXEC_MAIN: &str = concat!(
    "Use core, io, string, list, exec_lib.\n",
    "Let go be an empty list of text.\n",
    "Add \"go\" to go.\n",
    "Add \"home\" to go.\n",
    "Let code be route go.\n",
    "Show code.\n",
    "Let single be an empty list of text.\n",
    "Add \"solo\" to single.\n",
    "Let second be choose single.\n",
    "Show second.\n",
    "Let third be route single.\n",
    "Show third.\n",
    "Let collected be an empty list of text.\n",
    "Add \"home\" to collected.\n",
    "Let fourth be collect collected.\n",
    "Show fourth.\n",
);

#[test]
fn navigation_and_execution_forms_run_on_interp_and_elf() {
    let root = temp_root("forms");
    let lib = write_file(&root, "src/exec_lib.eng", EXEC_LIB);
    let main = write_file(&root, "src/main.eng", EXEC_MAIN);

    let checked = check(&root, &main);
    assert!(
        checked.status.success(),
        "tc check failed: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let standalone = check(&root, &lib);
    assert!(
        standalone.status.success(),
        "standalone library check failed: {}",
        String::from_utf8_lossy(&standalone.stderr)
    );

    let expected = "home\n0\none\n0\nmissing\n0\n2\n0\n";
    let interpreted = interp(&root, &main);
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

    let elf_path = root.join("program.elf");
    let built = build(&root, &main, &elf_path);
    assert!(
        built.status.success(),
        "tc build failed: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let executed = run_elf(&root, &elf_path);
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
