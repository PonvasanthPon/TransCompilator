//! In-process bridge to the `tc_r1` compiler crates.
//!
//! `tc interp` executes verified Core-7 in-process with a path-jailed working
//! directory (relative paths only) and a 50,000,000-step budget. Native ELF64
//! output is a real Linux process executing machine code with a cleared
//! environment inside a private `0700` temporary directory; that is process
//! hygiene, not a kernel or seccomp container. Parity here compares exit code,
//! stdout, and stderr; the CLI parity suites additionally compare created-file
//! bytes.

use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tc_ir::{format_module, interpret_in_dir, verify_module};
use tc_semantics::{
    CompiledProject, LoweredProject, SourceFile, compile_english_to_ir, find_std_dir,
    format_paraphrase, lower_project,
};

use crate::elf_inspect;
use crate::process::{TempRunDir, execute_elf};

pub use crate::presets::PRESETS;

/// Output pane tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputTab {
    /// Native ELF64 execution plus reference-interpreter parity.
    Run,
    /// Canonical paraphrase echo.
    Paraphrase,
    /// Per-sentence syntax, lexicon, and intent trace.
    Trace,
    /// Verified Core-7 IR.
    Ir,
    /// Build a static ELF64 artifact on disk.
    Build,
}

impl OutputTab {
    /// Short uppercase label used by the UI.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Run => "RUN",
            Self::Paraphrase => "PARAPHRASE",
            Self::Trace => "TRACE",
            Self::Ir => "IR",
            Self::Build => "BUILD",
        }
    }

    /// Cycles to the next tab.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Run => Self::Paraphrase,
            Self::Paraphrase => Self::Trace,
            Self::Trace => Self::Ir,
            Self::Ir => Self::Build,
            Self::Build => Self::Run,
        }
    }
}

/// Result shown in the output pane.
#[derive(Debug, Clone)]
pub struct RunResult {
    /// True when the action completed successfully.
    pub ok: bool,
    /// One-line status banner.
    pub summary: String,
    /// Output lines.
    pub lines: Vec<String>,
    /// One-based source lines with diagnostics.
    pub error_lines: Vec<usize>,
    /// One-based narrative lines omitted by the intent gate.
    pub omitted_lines: Vec<usize>,
}

impl RunResult {
    fn failure(summary: impl Into<String>, lines: Vec<String>) -> Self {
        Self {
            ok: false,
            summary: summary.into(),
            lines,
            error_lines: Vec::new(),
            omitted_lines: Vec::new(),
        }
    }

    fn failure_with_lines(
        summary: impl Into<String>,
        lines: Vec<String>,
        error_lines: Vec<usize>,
    ) -> Self {
        let mut result = Self::failure(summary, lines);
        result.error_lines = normalized_lines(error_lines);
        result
    }
}

fn normalized_lines(mut lines: Vec<usize>) -> Vec<usize> {
    lines.sort_unstable();
    lines.dedup();
    lines
}

fn error_lines_from_message(message: &str) -> Vec<usize> {
    message
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix('[')?;
            let (number, _) = rest.split_once(':')?;
            number.parse::<usize>().ok()
        })
        .collect()
}

fn display_name(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("untitled");
    if let Some(stem) = name
        .strip_suffix(".eng")
        .or_else(|| name.strip_suffix(".ENG"))
    {
        format!("{stem}.tc")
    } else {
        name.to_string()
    }
}

fn module_name(path: &Path) -> String {
    path.file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("untitled")
        .to_ascii_lowercase()
}

fn module_imports(source: &SourceFile) -> Vec<String> {
    let document = tc_syntax::segment_source(source);
    let mut imports = Vec::new();
    for item in document.items {
        let tc_syntax::RawItem::Sentence(sentence) = item else {
            continue;
        };
        let tokens = tc_syntax::tokenize(&sentence.text);
        let Some(first) = tokens.first() else {
            continue;
        };
        if !first.is("import") && !first.is("use") {
            continue;
        }
        for token in tokens.iter().skip(1) {
            if token.is("as") {
                break;
            }
            if token.is_word() && !token.is("and") && !token.is("module") {
                imports.push(token.lower.clone());
            }
        }
    }
    imports
}

fn find_import(module: &str, directory: Option<&Path>, std_dir: Option<&Path>) -> Option<PathBuf> {
    let mut directories = Vec::new();
    if let Some(directory) = directory {
        directories.push(directory.to_path_buf());
    }
    if let Some(std_dir) = std_dir {
        if !directories.contains(&std_dir.to_path_buf()) {
            directories.push(std_dir.to_path_buf());
        }
    }
    for directory in directories {
        let english = directory.join(format!("{module}.eng"));
        if english.is_file() {
            return Some(english);
        }
        let legacy = directory.join(format!("{module}.tc"));
        if legacy.is_file() {
            return Some(legacy);
        }
    }
    None
}

fn load_sources(
    source: &str,
    file_path: Option<&Path>,
) -> Result<(Vec<SourceFile>, String), String> {
    let entry_module = file_path.map_or_else(|| "untitled".to_string(), module_name);
    let entry_name = file_path.map_or_else(|| "untitled.tc".to_string(), display_name);
    let directory = file_path.and_then(Path::parent).map(Path::to_path_buf);
    let std_dir = find_std_dir();
    let entry = SourceFile::new(entry_name, source.to_string());
    let mut queue = VecDeque::from([(entry, directory)]);
    let mut seen = HashMap::from([(entry_module.clone(), file_path.map(Path::to_path_buf))]);
    let mut sources = Vec::new();
    while let Some((current, current_dir)) = queue.pop_front() {
        for import in module_imports(&current) {
            if seen.contains_key(&import) {
                continue;
            }
            let Some(path) = find_import(&import, current_dir.as_deref(), std_dir.as_deref())
            else {
                return Err(format!(
                    "imported module `{import}` was not found next to the active .eng file or in std/"
                ));
            };
            let imported = SourceFile::new(
                display_name(&path),
                fs::read_to_string(&path)
                    .map_err(|error| format!("cannot read `{}`: {error}", path.display()))?,
            );
            let imported_dir = path.parent().map(Path::to_path_buf);
            seen.insert(import, Some(path));
            queue.push_back((imported, imported_dir));
        }
        sources.push(current);
    }
    Ok((sources, entry_module))
}

fn format_semantic_errors(errors: &[tc_semantics::SemanticError]) -> String {
    errors
        .iter()
        .map(|error| {
            format!(
                "[{}:{}] {:?}: {}",
                error.line, error.col, error.kind, error.message
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn compile(source: &str, file_path: Option<&Path>) -> Result<CompiledProject, String> {
    let (sources, entry) = load_sources(source, file_path)?;
    compile_english_to_ir(&sources, &entry).map_err(|errors| format_semantic_errors(&errors))
}

fn lower(source: &str, file_path: Option<&Path>) -> Result<LoweredProject, String> {
    let (sources, entry) = load_sources(source, file_path)?;
    lower_project(&sources, &entry).map_err(|errors| format_semantic_errors(&errors))
}

fn lines_of(text: &str) -> Vec<String> {
    if text.is_empty() {
        Vec::new()
    } else {
        text.lines().map(str::to_string).collect()
    }
}

/// Compiles, interprets, emits ELF64, executes it, and checks exact parity.
#[must_use]
pub fn run_elf_with_parity(source: &str, file_path: Option<&Path>, stdin_text: &str) -> RunResult {
    let compiled = match compile(source, file_path) {
        Ok(value) => value,
        Err(message) => {
            return RunResult::failure_with_lines(
                "COMPILE FAILED",
                lines_of(&message),
                error_lines_from_message(&message),
            );
        }
    };
    if let Err(errors) = verify_module(&compiled.module) {
        return RunResult::failure(
            "IR VERIFY FAILED",
            errors
                .iter()
                .map(|error| format!("{error:?}"))
                .collect::<Vec<_>>(),
        );
    }
    let arguments = vec!["program".to_string()];
    let work = match TempRunDir::create("run") {
        Ok(value) => value,
        Err(error) => {
            return RunResult::failure(
                "TEMP WORKDIR FAILED",
                vec![format!("cannot create private run directory: {error}")],
            );
        }
    };
    let interp_dir = match work.create_subdir("interp") {
        Ok(value) => value,
        Err(error) => {
            return RunResult::failure(
                "TEMP WORKDIR FAILED",
                vec![format!("cannot create interpreter sandbox: {error}")],
            );
        }
    };
    let elf_dir = match work.create_subdir("elf") {
        Ok(value) => value,
        Err(error) => {
            return RunResult::failure(
                "TEMP WORKDIR FAILED",
                vec![format!("cannot create ELF execution directory: {error}")],
            );
        }
    };
    let interpreted = match interpret_in_dir(
        &compiled.module,
        &arguments,
        stdin_text.as_bytes(),
        &interp_dir,
        50_000_000,
    ) {
        Ok(value) => value,
        Err(error) => {
            return RunResult::failure("INTERPRETER FAILED", vec![format!("{error:?}")]);
        }
    };
    let path = work.unique_file("program", "elf");
    if let Err(error) = tc_codegen_x86::compile_to_elf(&compiled.module, &path) {
        return RunResult::failure("ELF64 BUILD FAILED", vec![error.to_string()]);
    }
    let byte_size = fs::metadata(&path).map_or(0, |metadata| metadata.len());
    let native = match execute_elf(&path, Some(&elf_dir), stdin_text, Duration::from_secs(5)) {
        Ok(value) => value,
        Err(error) => {
            return RunResult::failure(
                "ELF64 EXECUTION FAILED",
                vec![format!("cannot execute `{}`: {error}", path.display())],
            );
        }
    };
    if native.timed_out {
        return RunResult::failure(
            "ELF64 TIMEOUT",
            vec!["program exceeded the 5-second editor timeout".to_string()],
        );
    }
    let parity = native.exit_code == interpreted.exit_code
        && native.stdout == interpreted.stdout
        && native.stderr == interpreted.stderr;
    let status = if parity { "PASS" } else { "FAIL" };
    let parity_text = if parity {
        "EXACT MATCH (ELF64 == IR Interpreter)"
    } else {
        "MISMATCH"
    };
    let summary = format!(
        "ELF64 {status} (exit={}, {byte_size}B) | PARITY: {parity_text}",
        native.exit_code
    );
    let mut lines = vec![
        format!("exit code      : {}", native.exit_code),
        format!("ELF64 size     : {byte_size} bytes"),
        format!("reference exit : {}", interpreted.exit_code),
    ];
    if !native.stdout.is_empty() {
        lines.push("--- stdout ---".to_string());
        lines.extend(lines_of(&String::from_utf8_lossy(&native.stdout)));
    }
    if !native.stderr.is_empty() {
        lines.push("--- stderr ---".to_string());
        lines.extend(lines_of(&String::from_utf8_lossy(&native.stderr)));
    }
    if !parity {
        lines.push("--- interpreter stdout ---".to_string());
        lines.extend(lines_of(&String::from_utf8_lossy(&interpreted.stdout)));
        lines.push("--- interpreter stderr ---".to_string());
        lines.extend(lines_of(&String::from_utf8_lossy(&interpreted.stderr)));
    }
    RunResult {
        ok: parity,
        summary,
        lines,
        error_lines: Vec::new(),
        omitted_lines: compiled
            .trace
            .iter()
            .filter(|entry| entry.intent.is_comment())
            .map(|entry| entry.line as usize)
            .collect(),
    }
}

/// Returns the canonical paraphrase echo.
#[must_use]
pub fn run_paraphrase(source: &str, file_path: Option<&Path>) -> RunResult {
    match compile(source, file_path) {
        Ok(compiled) => {
            let text = format_paraphrase(&compiled.paraphrase);
            let lines = lines_of(&text);
            RunResult {
                ok: true,
                summary: format!("PARAPHRASE ({} lines)", lines.len()),
                lines,
                error_lines: Vec::new(),
                omitted_lines: compiled
                    .trace
                    .iter()
                    .filter(|entry| entry.intent.is_comment())
                    .map(|entry| entry.line as usize)
                    .collect(),
            }
        }
        Err(message) => RunResult::failure_with_lines(
            "PARAPHRASE FAILED",
            lines_of(&message),
            error_lines_from_message(&message),
        ),
    }
}

/// Returns the per-sentence trace.
#[must_use]
pub fn run_trace(source: &str, file_path: Option<&Path>) -> RunResult {
    let lowered = match lower(source, file_path) {
        Ok(value) => value,
        Err(message) => {
            return RunResult::failure_with_lines(
                "TRACE FAILED",
                lines_of(&message),
                error_lines_from_message(&message),
            );
        }
    };
    let mut lines = Vec::new();
    for entry in &lowered.trace {
        let mut line = format!(
            "{}:{}:{} {} lg={} words={} links={} voice={}",
            entry.module,
            entry.line,
            entry.col,
            entry.intent,
            entry.lg_used,
            entry.lg_words,
            entry.lg_links,
            entry.voice
        );
        if let Some(verb) = &entry.verb {
            let _ = write!(line, " verb={verb}");
        }
        if let Some(lemma) = &entry.lemma {
            let _ = write!(line, " lemma={lemma}");
        }
        if let Some(predicate) = entry.predicate {
            let _ = write!(line, " predicate={predicate:?}");
        }
        if let Some(concept) = entry.concept {
            let _ = write!(line, " concept={concept:?}");
        }
        if let Some(class_id) = entry.class_id {
            let _ = write!(line, " verbnet={class_id}");
        }
        if let Some(synset_id) = entry.synset_id {
            let _ = write!(line, " wordnet={synset_id}");
        }
        lines.push(line);
        lines.push(format!("  {}", entry.text));
    }
    let unsupported = lowered
        .trace
        .iter()
        .any(|entry| entry.intent.is_unsupported());
    RunResult {
        ok: !unsupported,
        summary: format!(
            "TRACE ({} sentences){}",
            lowered.trace.len(),
            if unsupported {
                " | UNSUPPORTED PRESENT"
            } else {
                ""
            }
        ),
        lines,
        error_lines: lowered
            .trace
            .iter()
            .filter(|entry| entry.intent.is_unsupported())
            .map(|entry| entry.line as usize)
            .collect(),
        omitted_lines: lowered
            .trace
            .iter()
            .filter(|entry| entry.intent.is_comment())
            .map(|entry| entry.line as usize)
            .collect(),
    }
}

/// Returns formatted Core-7 IR.
#[must_use]
pub fn run_ir(source: &str, file_path: Option<&Path>) -> RunResult {
    match compile(source, file_path) {
        Ok(compiled) => {
            let text = format_module(&compiled.module);
            let lines = lines_of(&text);
            RunResult {
                ok: true,
                summary: format!("TC-IR ({} lines)", lines.len()),
                lines,
                error_lines: Vec::new(),
                omitted_lines: compiled
                    .trace
                    .iter()
                    .filter(|entry| entry.intent.is_comment())
                    .map(|entry| entry.line as usize)
                    .collect(),
            }
        }
        Err(message) => RunResult::failure_with_lines(
            "IR FAILED",
            lines_of(&message),
            error_lines_from_message(&message),
        ),
    }
}

fn static_check(path: &Path) -> (bool, String) {
    match elf_inspect::inspect_path(path) {
        Ok(inspection) => (inspection.is_static_executable(), inspection.summary()),
        Err(error) => (false, format!("ELF inspection failed: {error}")),
    }
}

/// Builds `<stem>.elf` next to the active file, or `./out.elf` when unsaved.
#[must_use]
pub fn build_elf_artifact(source: &str, file_path: Option<&Path>) -> RunResult {
    let compiled = match compile(source, file_path) {
        Ok(value) => value,
        Err(message) => {
            return RunResult::failure_with_lines(
                "BUILD FAILED",
                lines_of(&message),
                error_lines_from_message(&message),
            );
        }
    };
    let target = file_path.map_or_else(
        || PathBuf::from("out.elf"),
        |path| path.with_extension("elf"),
    );
    if let Err(error) = tc_codegen_x86::compile_to_elf(&compiled.module, &target) {
        return RunResult::failure("BUILD FAILED", vec![error.to_string()]);
    }
    let byte_size = fs::metadata(&target).map_or(0, |metadata| metadata.len());
    let (static_ok, evidence) = static_check(&target);
    let mut lines = vec![
        format!("artifact : {}", target.display()),
        format!("size     : {byte_size} bytes"),
        format!("elf      : {evidence}"),
    ];
    if !static_ok {
        lines.push("warning  : could not prove a static zero-libc ELF64".to_string());
    }
    RunResult {
        ok: static_ok,
        summary: format!(
            "BUILT {} ({byte_size}B) | STATIC ELF64: {}",
            target.display(),
            if static_ok { "yes" } else { "no" }
        ),
        lines,
        error_lines: Vec::new(),
        omitted_lines: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::run_elf_with_parity;
    use crate::presets::PRESETS;

    #[test]
    fn all_presets_have_unique_names() {
        let mut names = PRESETS.iter().map(|preset| preset.name).collect::<Vec<_>>();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 8);
    }

    #[test]
    fn first_preset_runs() {
        let result = run_elf_with_parity(PRESETS[0].source, None, "");
        assert!(result.ok, "{result:?}");
    }
}
