//! End-to-end literary-prose coverage: quantities, story loops, ordinal
//! branches, and dialogue must lower identically on the interpreter and on
//! static ELF64.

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
    let root =
        std::env::temp_dir().join(format!("tc_narrative_{tag}_{}_{stamp}", std::process::id()));
    fs::create_dir_all(&root).expect("temp root");
    root
}

fn write_program(root: &Path, source: &str) -> PathBuf {
    let path = root.join("program.eng");
    fs::write(&path, source).expect("write program");
    path
}

fn run_command(mut command: Command) -> Output {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run command")
}

fn run_interp(root: &Path, source: &Path) -> Output {
    let mut command = Command::new(tc());
    command.arg("interp").arg(source).current_dir(root);
    run_command(command)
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

fn run_elf(root: &Path, elf: &Path) -> Output {
    let mut command = Command::new(elf);
    command.current_dir(root);
    run_command(command)
}

fn assert_scene(tag: &str, source_text: &str, expected_stdout: &str) {
    let root = temp_root(tag);
    let source = write_program(&root, source_text);
    let checked = Command::new(tc())
        .arg("check")
        .arg(&source)
        .stdin(Stdio::null())
        .output()
        .expect("tc check");
    assert!(
        checked.status.success(),
        "{tag}: tc check failed: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let interp = run_interp(&root, &source);
    let elf_path = build_elf(&root, &source);
    let elf = run_elf(&root, &elf_path);
    for (name, output) in [("interp", &interp), ("elf", &elf)] {
        assert_eq!(
            output.status.code(),
            Some(0),
            "{tag}: {name} exit; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "{tag}: {name} stdout"
        );
    }
    let _ = fs::remove_dir_all(root);
}

const AIRPORT: &str = concat!(
    "Gate 14 glowed pale under the midnight glass. Outside on the wet tarmac, his flight waited in the drizzle while his passport sat heavy between them on the steel bench.\n",
    "\n",
    "They had five minutes left before boarding, and neither of them had found the courage to break the silence.\n",
    "\n",
    "As each minute slipped by, from the first down to the last, the departure board took another piece of the night away. For the first four, he could only look at her hands folding and smoothing his boarding pass, quietly counting each minute that was still theirs. When the fifth finally arrived, the overhead chime echoed through the terminal, and she whispered, \"Text me the second you land.\"\n",
    "\n",
    "He lifted his backpack onto one shoulder, carried all five minutes past the glass, and didn't look back until the corridor turned.\n",
);

#[test]
fn airport_departure_scene_runs_on_interp_and_elf() {
    assert_scene("airport", AIRPORT, "Text me the second you land.\n");
}

#[test]
fn lighthouse_keeper_scene_runs_on_interp_and_elf() {
    assert_scene(
        "lighthouse",
        concat!(
            "There were 4 lanterns along the stone pier. The sea was quiet.\n",
            "\n",
            "As each lantern flickered from the first to the last, the keeper counted the waves against the rocks. When the third arrived, he called, \"Harbor clear.\" When the last arrived, he whispered, \"All lights home.\"\n",
            "\n",
            "The wind carried the sound out to sea.\n",
        ),
        "Harbor clear.\nAll lights home.\n",
    );
}

#[test]
fn old_library_scene_runs_on_interp_and_elf() {
    assert_scene(
        "library",
        concat!(
            "She had 3 letters left on the oak desk. Dust moved slowly through the lamplight.\n",
            "\n",
            "As each letter opened from 1 to 3, the room held its breath. For the first two, she murmured, \"Keep.\" When the third finally arrived, she whispered, \"Burn.\"\n",
            "\n",
            "The drawer closed with a soft click.\n",
        ),
        "Keep.\nKeep.\nBurn.\n",
    );
}

#[test]
fn night_train_scene_runs_on_interp_and_elf() {
    assert_scene(
        "train",
        concat!(
            "He carried 6 tickets in his coat pocket. The corridor swayed under the night lamps.\n",
            "\n",
            "Neither of them dared to break the quiet.\n",
            "\n",
            "With every station from the first to the last, the train slowed and the platform lights slid past. When the second arrived, he said, \"Tickets, please.\" When the last arrived, he whispered, \"This is my stop.\"\n",
            "\n",
            "He stepped down into the cold air.\n",
        ),
        "Tickets, please.\nThis is my stop.\n",
    );
}

#[test]
fn winter_kitchen_scene_runs_on_interp_and_elf() {
    assert_scene(
        "kitchen",
        concat!(
            "There were 3 candles in the window. Snow gathered on the sill.\n",
            "\n",
            "Through every candle from the first to the last, the kitchen warmed by one small degree. For the remaining two, she stirred the pot and hummed to herself. When the second arrived, she said, \"Almost ready.\" When the last arrived, she whispered, \"Come to the table.\"\n",
            "\n",
            "The door opened on a gust of snow.\n",
        ),
        "Almost ready.\nCome to the table.\n",
    );
}

#[test]
fn narrative_false_positives_are_omitted_on_interp_and_elf() {
    assert_scene(
        "false-positives",
        concat!(
            "The old lantern hummed against the wind. Three coins left on the table caught the light.\n",
            "He did not dare to break the glass.\n",
            "There were two pages remaining in the book.\n",
            "Show \"clean\".\n",
        ),
        "clean\n",
    );
}

#[test]
fn natural_text_function_forms_run_on_interp_and_elf() {
    assert_scene(
        "natural-text-forms",
        concat!(
            "Use core, io, string.\n",
            "\n",
            "Publicly, to answer line (text), giving a whole number.\n",
            "If line is empty, show \"empty\" and give back 0.\n",
            "If line is not empty, show the rest of line after 5 and give back 0.\n",
            "Give back 3.\n",
            "\n",
            "Show answer \"echo hello from grade 12\".\n",
            "Show answer \"echo \".\n",
        ),
        "hello from grade 12\n0\n\n0\n",
    );
}

#[test]
fn clean_paragraph_loop_without_a_closing_line_runs_on_interp_and_elf() {
    assert_scene(
        "clean-loop",
        concat!(
            "Use core.\n",
            "\n",
            "Publicly, to run the shell, giving a whole number.\n",
            "Let status start at 0.\n",
            "Repeat while true.\n",
            "If status is 2, give back status.\n",
            "Set status to status plus 1.\n",
            "\n",
            "Show run the shell.\n",
        ),
        "2\n",
    );
}

#[test]
fn natural_prose_step1_forms_run_on_interp_and_elf() {
    assert_scene(
        "prose-step1-forms",
        concat!(
            "Start with total as 0 and bonus as 5.\n",
            "Add 5 to total.\n",
            "If total is 4, 5, or 6, show \"small\".\n",
            "Trim \"  ok  \" into clean.\n",
            "Show clean.\n",
            "For every number from 1 to 4.\n",
            "If number is 2, continue.\n",
            "Show number.\n",
        ),
        "small\nok\n1\n3\n4\n",
    );
}

#[test]
fn dialogue_without_a_comma_and_answer_verb_runs_on_interp_and_elf() {
    assert_scene(
        "dialogue-forms",
        concat!(
            "There were 2 bells above the door.\n",
            "\n",
            "As each bell rang from the first to the last, the shopkeeper looked up. When the first arrived, she answered \"Morning.\" When the last arrived, she whispered, \"Closing time.\"\n",
        ),
        "Morning.\nClosing time.\n",
    );
}
