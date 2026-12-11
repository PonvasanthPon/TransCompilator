//! Standalone nested-module analysis must find imports through the entry root.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use tc_lsp::analysis::analyze;

fn temp_root(tag: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |value| value.as_nanos());
    let root = std::env::temp_dir().join(format!(
        "tc_lsp_ancestor_{tag}_{}_{stamp}",
        std::process::id()
    ));
    fs::create_dir_all(&root).expect("temp root");
    root
}

fn write(root: &Path, relative: &str, source: &str) -> PathBuf {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("source directory");
    fs::write(&path, source).expect("write source");
    path
}

#[test]
fn nested_import_is_resolved_through_the_entry_root() {
    let root = temp_root("scan");
    write(
        &root,
        "src/lexer/scan.eng",
        "Use core.\nPublicly, to twice value (a whole number), giving a whole number.\nGive back value plus value.\n",
    );
    let basic = write(
        &root,
        "src/repl/basic.eng",
        "Use core and lexer/scan.\nPublicly, to answer value (a whole number), giving a whole number.\nGive back twice value.\n",
    );
    let analysis = analyze(
        &basic.to_string_lossy(),
        &fs::read_to_string(&basic).expect("read"),
    );
    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
    assert!(
        analysis.paths.keys().any(|path| path == "lexer/scan"),
        "lexer/scan was not resolved: {:?}",
        analysis.paths
    );
    let _ = fs::remove_dir_all(root);
}
