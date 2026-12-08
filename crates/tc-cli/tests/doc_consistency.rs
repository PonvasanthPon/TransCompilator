//! Cross-document version, lexicon, and test-count consistency gates.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| {
        panic!("cannot read {path}: {error}");
    })
}

/// Read the number inside the nearest `**N**` before `marker`.
fn bold_count_before(text: &str, marker: &str) -> usize {
    let marker_at = text
        .find(marker)
        .unwrap_or_else(|| panic!("missing marker {marker:?}"));
    let prefix = &text[..marker_at];
    let close = prefix.rfind("**").expect("closing bold marker");
    let open = prefix[..close].rfind("**").expect("opening bold marker");
    prefix[open + 2..close]
        .replace(',', "")
        .parse()
        .unwrap_or_else(|error| panic!("bad bold count before {marker:?}: {error}"))
}

/// Read the plain integer immediately before `marker`.
fn plain_count_before(text: &str, marker: &str) -> usize {
    let marker_at = text
        .find(marker)
        .unwrap_or_else(|| panic!("missing marker {marker:?}"));
    let prefix = &text[..marker_at];
    let bytes = prefix.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && (bytes[start - 1].is_ascii_digit() || bytes[start - 1] == b',') {
        start -= 1;
    }
    prefix[start..end]
        .replace(',', "")
        .parse()
        .unwrap_or_else(|error| panic!("bad count before {marker:?}: {error}"))
}

fn anchor_count(text: &str) -> usize {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .find_map(|pair| {
            (pair[1] == "exact")
                .then(|| pair[0].parse::<usize>().ok())
                .flatten()
        })
        .expect("exact anchor count")
}

#[test]
fn readme_and_manifest_versions_match_workspace() {
    let version = env!("CARGO_PKG_VERSION");
    let readme = read("README.md");
    let manifest = read("MANIFEST.md");
    let cargo = read("Cargo.toml");

    assert!(
        cargo.contains(&format!("version = \"{version}\"")),
        "workspace Cargo.toml version drifted from {version}"
    );
    assert!(
        readme.contains(&format!("`tc_r1` {version}")),
        "README version label is stale; expected `tc_r1` {version}"
    );
    assert!(
        manifest.contains(&format!("**Status:** `{version}`")),
        "MANIFEST status label is stale; expected {version}"
    );
    assert!(
        !readme.contains("`tc_r1` 0.3.0"),
        "README advertises an unreleased 0.3.0 version"
    );
    assert!(
        !manifest.contains("**Status:** `0.3.0"),
        "MANIFEST advertises an unreleased 0.3.0 status"
    );
    assert!(
        !read("docs/CONVERGENCE_LIMITS.md").contains("tc_r1 v1.0"),
        "historical convergence limits still claim to be v1.0"
    );
    assert!(
        !read("docs/COVERAGE_AUDIT.md").contains("tc_r1 v1.0"),
        "coverage audit still claims to be v1.0"
    );
}

#[test]
fn readme_and_manifest_lexicon_counts_agree() {
    let readme = read("README.md");
    let manifest = read("MANIFEST.md");

    for marker in [
        "WordNet rows",
        "VerbNet 3.4 frames",
        "irregular morphology rows",
        "audited closed-class function words",
    ] {
        assert_eq!(
            bold_count_before(&readme, marker),
            bold_count_before(&manifest, marker),
            "README and MANIFEST disagree on {marker}"
        );
    }
    let readme_anchors = anchor_count(&readme);
    let manifest_anchors = anchor_count(&manifest);
    assert_eq!(
        readme_anchors, manifest_anchors,
        "README and MANIFEST disagree on exact anchor counts"
    );
    assert_eq!(readme_anchors, 43, "unexpected exact anchor count");
}

#[test]
fn readme_manifest_and_report_test_counts_agree() {
    let readme = read("README.md");
    let manifest = read("MANIFEST.md");
    let report = read("docs/LEETCODE_MBT_REPORT.md");

    let readme_count = bold_count_before(&readme, "native tests");
    let manifest_count = plain_count_before(&manifest, " tests");
    let report_count = plain_count_before(&report, " tests PASS");

    assert_eq!(
        readme_count, manifest_count,
        "README and MANIFEST disagree on the native test count"
    );
    assert_eq!(
        readme_count, report_count,
        "README and LEETCODE_MBT_REPORT disagree on the native test count"
    );
    assert!(
        readme_count >= 1_113,
        "native test count dropped below the 0.2.0 baseline: {readme_count}"
    );
}

#[test]
fn execution_budget_docs_match_runtime_defaults() {
    let limits = read("docs/CONVERGENCE_LIMITS.md");
    let readme = read("README.md");
    for text in [&limits, &readme] {
        assert!(text.contains("50,000,000"), "missing native budget");
        assert!(text.contains("2,000,000"), "missing wasm budget");
    }
    assert!(
        read("crates/tc-editor/src/runner.rs").contains("50_000_000"),
        "editor runner does not use the documented native budget"
    );
    assert!(
        read("web/tc-wasm/src/lib.rs").contains("2_000_000"),
        "wasm bridge does not use the documented browser budget"
    );
}

#[test]
fn non_ffi_crates_forbid_unsafe_code() {
    for path in [
        "crates/tc-ir/src/lib.rs",
        "crates/tc-codegen-x86/src/lib.rs",
        "crates/tc-typeck/src/lib.rs",
        "crates/tc-lexicon/src/lib.rs",
        "crates/tc-semantics/src/lib.rs",
        "crates/tc-cli/src/main.rs",
        "crates/tc-lsp/src/lib.rs",
        "crates/tc-lsp/src/main.rs",
    ] {
        assert!(
            read(path).contains("#![forbid(unsafe_code)]"),
            "{path} does not forbid unsafe code"
        );
    }
    for path in [
        "crates/tc-syntax/src/lib.rs",
        "crates/tc-editor/src/lib.rs",
        "crates/tc-editor/src/main.rs",
    ] {
        assert!(
            read(path).contains("#![deny(unsafe_op_in_unsafe_fn)]"),
            "{path} does not deny unsafe operations in unsafe functions"
        );
    }
}
