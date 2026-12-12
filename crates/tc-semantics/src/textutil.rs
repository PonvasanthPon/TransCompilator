//! Shared lexical helpers for intent classification and lowering.

use crate::token::{TokenKind, tokenize};

pub(crate) use crate::place::canonical_assignment_target;

/// Returns the first token whose lowercase spelling equals `word`.
#[must_use]
pub(crate) fn first_word(text: &str) -> String {
    tokenize(text)
        .into_iter()
        .find(|token| token.kind == TokenKind::Word)
        .map_or_else(String::new, |token| token.lower)
}

/// Returns true when the text starts with `word` (case-insensitive).
#[must_use]
pub(crate) fn starts_with_word(text: &str, word: &str) -> bool {
    let trimmed = text.trim_start();
    let Some(prefix) = trimmed.get(..word.len()) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case(word) {
        return false;
    }
    let Some(rest) = trimmed.get(word.len()..) else {
        return false;
    };
    rest.chars()
        .next()
        .is_none_or(|character| !character.is_alphanumeric() && character != '_')
}

/// Finds a top-level word token, ignoring strings and bracketed expressions.
#[must_use]
pub(crate) fn find_top_level_word(text: &str, word: &str) -> Option<(usize, usize)> {
    let tokens = tokenize(text);
    let mut depth = 0_i32;
    for token in &tokens {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 && token.kind == TokenKind::Word && token.is(word) {
            return Some((token.start, token.end));
        }
    }
    None
}

/// Finds a top-level multi-word phrase, ignoring strings and bracketed
/// expressions.  Returns the phrase's start and end byte offsets.
#[must_use]
pub(crate) fn find_top_level_phrase(text: &str, phrase: &str) -> Option<(usize, usize)> {
    let words = phrase.split_whitespace().collect::<Vec<_>>();
    if words.is_empty() {
        return None;
    }
    let tokens = tokenize(text);
    let mut depth = 0_i32;
    for (index, token) in tokens.iter().enumerate() {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
        }
        if depth != 0 {
            continue;
        }
        let matched = words.iter().enumerate().all(|(offset, word)| {
            tokens
                .get(index + offset)
                .is_some_and(|candidate| candidate.kind == TokenKind::Word && candidate.is(word))
        });
        if matched {
            return Some((token.start, tokens[index + words.len() - 1].end));
        }
    }
    None
}

/// Finds a top-level symbol token.
#[must_use]
pub(crate) fn find_top_level_symbol(text: &str, symbol: &str) -> Option<(usize, usize)> {
    let tokens = tokenize(text);
    let mut depth = 0_i32;
    for token in &tokens {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
            if depth == 0 && token.text == symbol {
                return Some((token.start, token.end));
            }
        }
    }
    None
}

/// Splits text on a top-level literal separator (word or punctuation).
#[must_use]
pub(crate) fn split_top_level(text: &str, separator: &str) -> Vec<String> {
    let tokens = tokenize(text);
    let mut pieces = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0;
    for token in &tokens {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
        }
        let matches = if token.kind == TokenKind::Symbol {
            token.text == separator
        } else {
            token.is(separator)
        };
        if depth == 0 && matches {
            let piece = text[start..token.start].trim();
            if !piece.is_empty() {
                pieces.push(piece.to_string());
            }
            start = token.end;
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        pieces.push(tail.to_string());
    }
    pieces
}

/// Splits an optional trailing `where` clause from a statement or expression.
#[must_use]
pub(crate) fn split_where(text: &str) -> (String, Option<String>) {
    if let Some((start, end)) = find_top_level_word(text, "where") {
        let core = text[..start].trim().to_string();
        let bindings = text[end..].trim().to_string();
        if bindings.is_empty() {
            (core, None)
        } else {
            (core, Some(bindings))
        }
    } else {
        (text.trim().to_string(), None)
    }
}

/// Returns true when the token slice looks like a mutable lvalue.
#[must_use]
pub(crate) fn is_lvalue_text(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    if (lower.starts_with("item ") || lower.starts_with("element ")) && lower.contains(" of ") {
        return true;
    }
    let tokens = tokenize(text);
    if tokens.is_empty() {
        return false;
    }
    let mut index = 0;
    if tokens[index].is("deref") || tokens[index].text == "*" {
        return tokens.len() > 1;
    }
    if tokens[index].is_word() {
        index += 1;
        if tokens.get(index).is_some_and(|token| token.is("of")) {
            return tokens.len() > index + 1;
        }
    } else if tokens[index].text == "(" {
        let mut depth = 0_i32;
        while index < tokens.len() {
            if tokens[index].text == "(" {
                depth += 1;
            } else if tokens[index].text == ")" {
                depth -= 1;
                if depth == 0 {
                    index += 1;
                    break;
                }
            }
            index += 1;
        }
    } else {
        return false;
    }
    while index < tokens.len() {
        if tokens[index].text == "." || tokens[index].text == "'s" {
            index += 1;
            if index >= tokens.len() || !tokens[index].is_word() {
                return false;
            }
            index += 1;
        } else if tokens[index].text == "[" {
            let mut depth = 0_i32;
            while index < tokens.len() {
                if tokens[index].text == "[" {
                    depth += 1;
                } else if tokens[index].text == "]" {
                    depth -= 1;
                    if depth == 0 {
                        index += 1;
                        break;
                    }
                }
                index += 1;
            }
        } else {
            return false;
        }
    }
    true
}

/// Splits a type list while tracking parentheses and generic angle brackets.
#[must_use]
pub(crate) fn split_type_list(text: &str, separator: &str) -> Vec<String> {
    let tokens = tokenize(text);
    let mut pieces = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0;
    for token in &tokens {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" | "<" => depth += 1,
                ")" | "]" | "}" | ">" => depth -= 1,
                _ => {}
            }
        }
        let matches = if token.kind == TokenKind::Symbol {
            token.text == separator
        } else {
            token.is(separator)
        };
        if depth == 0 && matches {
            let piece = text[start..token.start].trim();
            if !piece.is_empty() {
                pieces.push(piece.to_string());
            }
            start = token.end;
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        pieces.push(tail.to_string());
    }
    pieces
}
