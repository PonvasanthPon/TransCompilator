//! Regression tests for declaration and normalization helpers.

use super::{Span, normalize_function_header, normalize_natural_source};

#[test]
fn natural_header_with_given_parameters() {
    let header = normalize_function_header(
        "Publicly, to twice given value as a whole number, named twice, returning a whole number.",
        "main",
        Span::default(),
    )
    .expect("header");
    assert!(header.contains("function twice"));
    assert!(header.contains("taking value as a whole number"));
    assert!(header.contains("returning a whole number"));
}

#[test]
fn natural_of_text_parameter_header_derives_phrase() {
    let (normalized, _) = normalize_natural_source(
        "Publicly, to greet a reader of text, giving text.\nGive back reader.\n",
    );
    assert!(normalized.contains("taking reader as text"), "{normalized}");
    assert!(normalized.contains("returning text"), "{normalized}");
    assert!(
        normalized.contains("Phrase: \"greet <reader>\"."),
        "{normalized}"
    );
}

#[test]
fn natural_text_function_header_derives_phrase() {
    let (normalized, _) = normalize_natural_source(
        "Publicly, to greet reader (text), giving text.\nGive back reader.\n",
    );
    assert!(normalized.contains("taking reader as text"), "{normalized}");
    assert!(normalized.contains("returning text"), "{normalized}");
    assert!(
        normalized.contains("Phrase: \"greet <reader>\"."),
        "{normalized}"
    );
}

#[test]
fn natural_shell_phrase_from_parameter() {
    let (normalized, _) = normalize_natural_source(
        "Publicly, to run the shell for title (text), giving a whole number.\nGive back 4.\n",
    );
    for (index, line) in normalized.lines().enumerate() {
        if line.contains("While head") || line.contains("The node") || line.contains("Merge from") {
            println!(
                "{:>3} {:>2} {line:?}",
                index + 1,
                line.len() - line.trim_start().len()
            );
        }
    }
    assert!(
        normalized.contains("Phrase: \"run the shell for <title>\"."),
        "{normalized}"
    );
}

#[test]
fn natural_parameterless_function_derives_public_phrase() {
    let (normalized, _) = normalize_natural_source(
        "Publicly, to greet the reader, giving a whole number.\nGive back 4.\n",
    );
    for (index, line) in normalized.lines().enumerate() {
        if line.contains("While head") || line.contains("The node") || line.contains("Merge from") {
            println!(
                "{:>3} {:>2} {line:?}",
                index + 1,
                line.len() - line.trim_start().len()
            );
        }
    }
    assert!(
        normalized.contains("Phrase: \"greet the reader\"."),
        "{normalized}"
    );
}

#[test]
fn paragraph_function_ends_at_blank_line() {
    let (normalized, _) = normalize_natural_source(
        "Use core.\nTo twice given value as a whole number, named twice, returning a whole number.\nGive back value plus value.\n\nReturn twice 5.\n",
    );
    assert!(normalized.contains("function twice"));
    assert!(normalized.contains("Return value plus value"));
    assert!(normalized.contains("Return twice 5"));
}

#[test]
fn trailing_if_becomes_control_block() {
    let (normalized, _) = normalize_natural_source(
        "To smaller given a as a whole number, b as a whole number, named smaller, returning a whole number.\nGive back a if a is less than b, otherwise give back b.\n",
    );
    assert!(normalized.contains("If a is less than b:"));
    assert!(normalized.contains("Return a"));
    assert!(normalized.contains("Otherwise:"));
    assert!(normalized.contains("Return b"));
}

#[test]
fn inline_naming_becomes_let() {
    let (normalized, _) = normalize_natural_source(
        "To make given value as a whole number, named make, returning nothing.\nvalue plus 1 and call it answer.\n",
    );
    assert!(normalized.contains("Let answer be value plus 1."));
}

#[test]
fn trailing_loop_header_after_action_opens_a_block() {
    let (normalized, _) =
        normalize_natural_source("Let x be 2. Repeat while x is greater than 1:\nAdd 1 to x.\n");
    assert!(normalized.contains("Let x be 2."));
    assert!(normalized.contains("While x is greater than 1:"));
    assert!(normalized.contains("    Add 1 to x."));
}

#[test]
fn natural_as_list_parameter_header() {
    let (normalized, _) = normalize_natural_source(
        "Publicly, to execute tokens as a list of text, giving a whole number.\nGive back 0.\n",
    );
    assert!(
        normalized.contains("function execute taking tokens as a list of text"),
        "{normalized}"
    );
    assert!(
        normalized.contains("Phrase: \"execute <tokens>\"."),
        "{normalized}"
    );
}

#[test]
fn natural_as_list_parameter_with_using_phrase() {
    let (normalized, _) = normalize_natural_source(
        "Publicly, to change folder using tokens as a list of text, giving a whole number.\nGive back 0.\n",
    );
    assert!(
        normalized.contains("function change_folder_using taking tokens as a list of text"),
        "{normalized}"
    );
    assert!(
        normalized.contains("Phrase: \"change folder using <tokens>\"."),
        "{normalized}"
    );
}
