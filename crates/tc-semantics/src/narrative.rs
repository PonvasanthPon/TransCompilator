//! Deterministic narrative-prose grammar.
//!
//! These parsers recognize literary quantity introductions, story-paced loop
//! headers, ordinal range/arrival branches, and dialogue attribution.  They
//! operate on sentence tokens and the generated lexicon; no scene-specific
//! phrase is enumerated here.

use tc_lexicon::{classify_verb, lemmatize};

use crate::number_words;
use crate::textutil::{find_top_level_symbol, starts_with_word};
use crate::token::{Token, TokenKind, tokenize};

/// A narrative quantity introduction such as `They had five minutes left`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct QuantityIntroduction {
    /// Bound variable name, usually a plural noun.
    pub name: String,
    /// Introduced numeric value.
    pub value: i64,
    /// Trailing prose after a top-level coordinate separator.
    pub trailing: Option<String>,
}

/// One endpoint of a narrative numeric range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Bound {
    /// A literal whole number, including number words and ordinals.
    Number(i64),
    /// `the last` / `the final`, resolved against the active narrative scope.
    Last,
    /// A variable or expression text.
    Expr(String),
}

/// A parsed story-paced loop header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoopHeader {
    /// Singular loop variable.
    pub var: String,
    /// Inclusive lower endpoint.
    pub start: Bound,
    /// Inclusive upper endpoint.
    pub end: Bound,
    /// Pure narrative clause after the range.
    pub trailing: Option<String>,
}

/// Kind of narrative range branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RangeKind {
    /// `For the first N` — the loop value is at most N.
    AtMost,
    /// `For the remaining N` / `After the first N` — the value is above N.
    Above,
}

/// A parsed range branch inside an active narrative loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RangeBranch {
    /// Comparison shape.
    pub kind: RangeKind,
    /// Boundary value.
    pub bound: Bound,
    /// Inline body text after the first comma.
    pub body: String,
}

/// A parsed arrival branch such as `When the fifth finally arrived`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArrivalBranch {
    /// Exact loop value that triggers the branch.
    pub bound: Bound,
    /// Inline body text after the first comma.
    pub body: String,
}

fn word_tokens(tokens: &[Token]) -> impl Iterator<Item = &Token> {
    tokens.iter().filter(|token| token.kind == TokenKind::Word)
}

fn parse_digits(text: &str) -> Option<i64> {
    let cleaned = text.replace('_', "");
    let value = cleaned.parse::<i64>().ok()?;
    (value >= 0).then_some(value)
}

fn number_at(tokens: &[Token], start: usize) -> Option<(i64, usize)> {
    let token = tokens.get(start)?;
    if token.kind == TokenKind::Number {
        return Some((parse_digits(&token.text)?, start + 1));
    }
    if token.kind != TokenKind::Word {
        return None;
    }
    let mut pieces = Vec::new();
    let mut cursor = start;
    while let Some(current) = tokens.get(cursor) {
        if current.kind == TokenKind::Word && number_words::is_word(&current.lower) {
            pieces.push(current.lower.clone());
            cursor += 1;
            continue;
        }
        if current.text == "-" {
            cursor += 1;
            continue;
        }
        break;
    }
    for take in (1..=pieces.len()).rev() {
        if let Some(value) = number_words::parse(&pieces[..take].join(" ")) {
            return Some((value, start + take));
        }
    }
    None
}

#[must_use]
pub(crate) fn parse_number_text(text: &str) -> Option<i64> {
    let trimmed = text.trim().trim_matches(['.', ',']).trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(value) = parse_digits(trimmed) {
        return Some(value);
    }
    number_words::parse(&number_words::normalize_hyphens(trimmed))
}

fn ordinal_word(text: &str) -> Option<i64> {
    Some(match text {
        "first" => 1,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        "fifth" => 5,
        "sixth" => 6,
        "seventh" => 7,
        "eighth" => 8,
        "ninth" => 9,
        "tenth" => 10,
        "eleventh" => 11,
        "twelfth" => 12,
        "thirteenth" => 13,
        "fourteenth" => 14,
        "fifteenth" => 15,
        "sixteenth" => 16,
        "seventeenth" => 17,
        "eighteenth" => 18,
        "nineteenth" => 19,
        "twentieth" => 20,
        "thirtieth" => 30,
        "fortieth" => 40,
        "fiftieth" => 50,
        "sixtieth" => 60,
        "seventieth" => 70,
        "eightieth" => 80,
        "ninetieth" => 90,
        "hundredth" => 100,
        "thousandth" => 1_000,
        _ => return None,
    })
}

/// Parses `the first`, `first`, `1st`, or a bare ordinal number.
#[must_use]
pub(crate) fn parse_ordinal(text: &str) -> Option<i64> {
    let lower = text.trim().to_ascii_lowercase();
    let lower = lower.strip_prefix("the ").unwrap_or(&lower).trim();
    if let Some(value) = ordinal_word(lower) {
        return Some(value);
    }
    for (suffix, _) in [
        ("st", 1_i64),
        ("nd", 2),
        ("rd", 3),
        ("th", 4),
        ("th", 5),
        ("th", 6),
        ("th", 7),
        ("th", 8),
        ("th", 9),
        ("th", 10),
    ] {
        if let Some(number) = lower.strip_suffix(suffix) {
            if let Some(value) = parse_digits(number) {
                if value > 0 {
                    return Some(value);
                }
            }
        }
    }
    None
}

fn is_last_phrase(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    let lower = lower.strip_prefix("the ").unwrap_or(&lower).trim();
    matches!(lower, "last" | "final")
}

/// Parses a range endpoint: ordinal, number, `the last`, or expression text.
#[must_use]
pub(crate) fn parse_bound(text: &str) -> Option<Bound> {
    let trimmed = text.trim().trim_matches([',', '.']).trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(value) = parse_ordinal(trimmed) {
        return Some(Bound::Number(value));
    }
    if is_last_phrase(trimmed) {
        return Some(Bound::Last);
    }
    if let Some(value) = parse_number_text(trimmed) {
        return Some(Bound::Number(value));
    }
    Some(Bound::Expr(trimmed.to_string()))
}

fn is_stop_noun(word: &str) -> bool {
    matches!(
        word,
        "left"
            | "remaining"
            | "before"
            | "after"
            | "on"
            | "in"
            | "at"
            | "by"
            | "for"
            | "to"
            | "of"
            | "past"
            | "through"
            | "along"
            | "across"
            | "under"
            | "over"
            | "with"
            | "without"
            | "inside"
            | "outside"
            | "near"
            | "from"
            | "into"
            | "onto"
            | "between"
            | "among"
            | "against"
            | "while"
            | "when"
            | "as"
    )
}

fn noun_at(tokens: &[Token], index: usize) -> Option<String> {
    let token = tokens.get(index)?;
    if token.kind != TokenKind::Word || number_words::is_word(&token.lower) {
        return None;
    }
    if is_stop_noun(&token.lower) {
        return None;
    }
    Some(token.lower.clone())
}

fn trailing_after_comma(text: &str) -> Option<String> {
    find_top_level_symbol(text, ",").map(|(_, end)| {
        text[end..]
            .trim()
            .trim_end_matches(['.', ','])
            .trim()
            .to_string()
    })
}

/// Parses a narrative quantity introduction.
#[must_use]
pub(crate) fn parse_quantity(text: &str) -> Option<QuantityIntroduction> {
    let tokens = tokenize(text);
    let words = word_tokens(&tokens).collect::<Vec<_>>();
    if words.len() < 3 {
        return None;
    }
    let first = words.first()?.lower.as_str();
    if first == "there" && matches!(words.get(1)?.lower.as_str(), "was" | "were") {
        let number_start = tokens
            .iter()
            .position(|token| token.is("was") || token.is("were"))?
            + 1;
        let (value, after_number) = number_at(&tokens, number_start)?;
        let name = noun_at(&tokens, after_number)?;
        return Some(QuantityIntroduction {
            name,
            value,
            trailing: None,
        });
    }
    // Possessive introductions: find a possession verb after a subject.
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::Word {
            continue;
        }
        let lemma = lemmatize(&token.lower);
        if !matches!(
            lemma.as_ref(),
            "have" | "carry" | "hold" | "keep" | "own" | "possess"
        ) {
            continue;
        }
        if index == 0 {
            return None;
        }
        let (value, after_number) = number_at(&tokens, index + 1)?;
        let name = noun_at(&tokens, after_number)?;
        if lemma.as_ref() == "have" {
            let post = tokens
                .get(after_number + 1)
                .map(|token| token.lower.as_str())
                .unwrap_or_default();
            if !matches!(post, "left" | "remaining") {
                continue;
            }
        }
        return Some(QuantityIntroduction {
            name,
            value,
            trailing: trailing_after_comma(text),
        });
    }
    None
}

fn top_level_word_index(tokens: &[Token], word: &str, start: usize) -> Option<usize> {
    let mut depth = 0_i32;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 && token.kind == TokenKind::Word && token.is(word) {
            return Some(index);
        }
    }
    None
}

/// Parses `As each minute slipped by, from the first down to the last, ...`.
#[must_use]
pub(crate) fn parse_loop_header(text: &str) -> Option<LoopHeader> {
    let normalized = number_words::normalize_hyphens(text.trim());
    let tokens = tokenize(&normalized);
    let first = tokens.first()?.lower.as_str();
    let second = tokens.get(1)?.lower.as_str();
    if !matches!(first, "as" | "with" | "through") || !matches!(second, "each" | "every") {
        return None;
    }
    let from_index = top_level_word_index(&tokens, "from", 2)?;
    let var_text = normalized[tokens[1].end..tokens[from_index].start]
        .trim()
        .trim_matches(',');
    let var = var_text
        .split_whitespace()
        .next()?
        .trim_matches(|character: char| !character.is_ascii_alphabetic())
        .to_ascii_lowercase();
    if var.is_empty() {
        return None;
    }
    let to_index = top_level_word_index(&tokens, "to", from_index + 1)
        .or_else(|| top_level_word_index(&tokens, "through", from_index + 1))?;
    let start_end = if to_index > from_index + 1
        && matches!(tokens[to_index - 1].lower.as_str(), "down" | "up")
    {
        tokens[to_index - 1].start
    } else {
        tokens[to_index].start
    };
    let start_text = normalized[tokens[from_index].end..start_end]
        .trim()
        .trim_matches(',');
    let comma = find_top_level_symbol(&normalized[tokens[to_index].end..], ",")
        .map(|(start, _)| tokens[to_index].end + start);
    let end_boundary = comma.unwrap_or(normalized.len());
    let end_text = normalized[tokens[to_index].end..end_boundary]
        .trim()
        .trim_matches(',');
    let start = parse_bound(start_text)?;
    let end = parse_bound(end_text)?;
    let trailing = comma.map(|index| {
        normalized[index + 1..]
            .trim()
            .trim_end_matches(['.', ','])
            .trim()
            .to_string()
    });
    Some(LoopHeader {
        var,
        start,
        end,
        trailing: trailing.filter(|value| !value.is_empty()),
    })
}

/// Parses `For the first four, ...`, `For the remaining two, ...`, or
/// `After the first two, ...`.
#[must_use]
pub(crate) fn parse_range_branch(text: &str) -> Option<RangeBranch> {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    let (kind, prefix_len) = if starts_with_word(&lower, "for") {
        let rest = trimmed["for".len()..].trim_start();
        let rest_lower = rest.to_ascii_lowercase();
        if starts_with_word(&rest_lower, "the") {
            let after = rest["the".len()..].trim_start();
            let after_lower = after.to_ascii_lowercase();
            if starts_with_word(&after_lower, "first") {
                (
                    RangeKind::AtMost,
                    trimmed.len() - after.len() + "first".len(),
                )
            } else if starts_with_word(&after_lower, "remaining") {
                (
                    RangeKind::Above,
                    trimmed.len() - after.len() + "remaining".len(),
                )
            } else {
                return None;
            }
        } else {
            return None;
        }
    } else if starts_with_word(&lower, "after") {
        let rest = trimmed["after".len()..].trim_start();
        let rest_lower = rest.to_ascii_lowercase();
        if !starts_with_word(&rest_lower, "the") {
            return None;
        }
        let after = rest["the".len()..].trim_start();
        let after_lower = after.to_ascii_lowercase();
        if !starts_with_word(&after_lower, "first") {
            return None;
        }
        (
            RangeKind::Above,
            trimmed.len() - after.len() + "first".len(),
        )
    } else {
        return None;
    };
    let (comma, comma_end) = find_top_level_symbol(trimmed, ",")?;
    if comma < prefix_len {
        return None;
    }
    let bound_text = trimmed[prefix_len..comma].trim();
    let bound = parse_bound(bound_text)?;
    if matches!(&bound, Bound::Expr(value) if value.split_whitespace().count() > 4) {
        return None;
    }
    let body = trimmed[comma_end..].trim().to_string();
    (!body.is_empty()).then_some(RangeBranch { kind, bound, body })
}

/// Parses `When the fifth finally arrived, ...`.
#[must_use]
pub(crate) fn parse_arrival_branch(text: &str) -> Option<ArrivalBranch> {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !starts_with_word(&lower, "when") {
        return None;
    }
    let (comma, comma_end) = find_top_level_symbol(trimmed, ",")?;
    let condition = trimmed["when".len()..comma].trim();
    let tokens = tokenize(condition);
    let first = tokens.first()?.lower.as_str();
    let second = tokens.get(1)?.lower.as_str();
    let (bound, tail_start) = if first == "the" {
        if let Some(value) = parse_ordinal(second) {
            (Bound::Number(value), tokens[1].end)
        } else if matches!(second, "last" | "final") {
            (Bound::Last, tokens[1].end)
        } else {
            return None;
        }
    } else {
        let value = parse_ordinal(first)?;
        (Bound::Number(value), tokens[0].end)
    };
    let tail = condition[tail_start..].trim();
    let tail_tokens = tokenize(tail);
    let event = tail_tokens
        .iter()
        .rev()
        .find(|token| token.kind == TokenKind::Word)?;
    if classify_verb(&event.lower, None).is_none()
        && !tc_lexicon::is_verb_lemma(&lemmatize(&event.lower))
    {
        return None;
    }
    let body = trimmed[comma_end..].trim().to_string();
    (!body.is_empty()).then_some(ArrivalBranch { bound, body })
}

fn is_speech_verb(word: &str) -> bool {
    let lemma = lemmatize(word);
    matches!(lemma.as_ref(), "answer") || tc_lexicon::is_emission_verb(word)
}

/// Returns every dialogue quote introduced by a speech-attribution verb.
///
/// The quoted token is returned exactly as written, including delimiters, so
/// punctuation inside the spoken text is preserved verbatim.
#[must_use]
pub(crate) fn dialogue_quotes(text: &str) -> Vec<String> {
    let tokens = tokenize(text);
    let first_word = tokens
        .iter()
        .find(|token| token.kind == TokenKind::Word)
        .map(|token| token.lower.as_str())
        .unwrap_or_default();
    if matches!(
        first_word,
        "show"
            | "print"
            | "say"
            | "display"
            | "write"
            | "emit"
            | "output"
            | "ask"
            | "expect"
            | "check"
            | "let"
            | "set"
            | "put"
            | "add"
            | "remove"
            | "update"
            | "create"
            | "keep"
            | "store"
            | "move"
            | "copy"
            | "if"
            | "while"
            | "for"
            | "repeat"
            | "return"
            | "give"
            | "call"
            | "use"
    ) {
        return Vec::new();
    }
    let mut quotes = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::String {
            continue;
        }
        let mut speech_at = None;
        for previous in (0..index).rev() {
            let candidate = &tokens[previous];
            if candidate.kind == TokenKind::Symbol {
                if matches!(candidate.text.as_str(), "." | ";" | "!" | "?") {
                    break;
                }
                continue;
            }
            if candidate.kind != TokenKind::Word {
                continue;
            }
            if matches!(
                candidate.lower.as_str(),
                "am" | "is" | "are" | "was" | "were" | "be" | "been" | "being"
            ) {
                break;
            }
            if is_speech_verb(&candidate.lower) {
                speech_at = Some(previous);
                break;
            }
        }
        let Some(speech_at) = speech_at else {
            continue;
        };
        let saw_speaker = tokens[..speech_at]
            .iter()
            .rev()
            .take_while(|candidate| {
                !(candidate.kind == TokenKind::Symbol
                    && matches!(candidate.text.as_str(), "." | ";" | "!" | "?"))
            })
            .any(|candidate| candidate.kind == TokenKind::Word);
        if saw_speaker {
            quotes.push(token.text.clone());
        }
    }
    quotes
}

/// Splits narrative body text into sentence-sized beats.  A quoted sentence
/// followed by a capitalised new sentence (for example `"Keep." When ...`)
/// is split after the quote, because the quote's own period does not end the
/// outer sentence for the segmenter.
#[must_use]
pub(crate) fn split_narrative_sentences(text: &str) -> Vec<String> {
    let tokens = tokenize(text);
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut depth = 0_i32;
    for (index, token) in tokens.iter().enumerate() {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "." | ";" | "!" | "?" if depth == 0 => {
                    let piece = text[start..token.start].trim();
                    if !piece.is_empty() {
                        pieces.push(piece.trim_matches([',', '.']).trim().to_string());
                    }
                    start = token.end;
                }
                _ => {}
            }
            continue;
        }
        if token.kind == TokenKind::String && depth == 0 {
            let inner = token
                .text
                .trim_start_matches('"')
                .trim_end_matches('"')
                .trim_end();
            let quoted_sentence = inner.ends_with(['.', '?', '!']);
            let next_is_word = tokens.get(index + 1).is_some_and(|next| {
                next.kind == TokenKind::Word
                    && next.text.chars().next().is_some_and(char::is_uppercase)
            });
            if quoted_sentence && next_is_word {
                let piece = text[start..token.end].trim();
                if !piece.is_empty() {
                    pieces.push(piece.trim_matches([',', '.']).trim().to_string());
                }
                start = token.end;
            }
        }
    }
    let tail = text[start..].trim().trim_matches([',', '.']).trim();
    if !tail.is_empty() {
        pieces.push(tail.to_string());
    }
    pieces.retain(|piece| !piece.is_empty());
    pieces
}

/// Returns the plural spelling used for narrative quantity lookup.
#[must_use]
pub(crate) fn pluralize(word: &str) -> String {
    if word.ends_with("ies") {
        return word.to_string();
    }
    if word.ends_with('y')
        && word.len() > 1
        && !matches!(
            word.chars().nth(word.len() - 2),
            Some('a' | 'e' | 'i' | 'o' | 'u')
        )
    {
        return format!("{}ies", &word[..word.len() - 1]);
    }
    if word.ends_with("ses")
        || word.ends_with("xes")
        || word.ends_with("zes")
        || word.ends_with("ches")
        || word.ends_with("shes")
    {
        return format!("{word}es");
    }
    if word.ends_with('s') {
        return word.to_string();
    }
    format!("{word}s")
}

/// Returns the singular spelling used to match a loop variable.
#[must_use]
pub(crate) fn singularize(word: &str) -> String {
    if word.ends_with("ies") && word.len() > 3 {
        return format!("{}y", &word[..word.len() - 3]);
    }
    if (word.ends_with("ses")
        || word.ends_with("xes")
        || word.ends_with("zes")
        || word.ends_with("ches")
        || word.ends_with("shes"))
        && word.len() > 3
    {
        return word[..word.len() - 2].to_string();
    }
    if word.ends_with('s') && !word.ends_with("ss") && word.len() > 1 {
        return word[..word.len() - 1].to_string();
    }
    word.to_string()
}

/// Returns true when a sentence uses post-nominal `left` / `remaining`.
#[must_use]
pub(crate) fn is_post_nominal_quantity_prose(text: &str) -> bool {
    let tokens = tokenize(text);
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::Word || !matches!(token.lower.as_str(), "left" | "remaining") {
            continue;
        }
        let Some(previous) = index.checked_sub(1).and_then(|value| tokens.get(value)) else {
            continue;
        };
        if !previous.is_word() && previous.kind != TokenKind::Number {
            continue;
        }
        let followed_post_nominally = match tokens.get(index + 1) {
            None => true,
            Some(next) if next.kind == TokenKind::Symbol => {
                matches!(next.text.as_str(), "." | "," | ";" | ":" | "!" | "?")
            }
            Some(next) if next.is_word() => matches!(
                next.lower.as_str(),
                "before"
                    | "after"
                    | "on"
                    | "in"
                    | "at"
                    | "for"
                    | "from"
                    | "with"
                    | "while"
                    | "when"
                    | "until"
            ),
            Some(_) => false,
        };
        if !followed_post_nominally {
            continue;
        }
        if tokens
            .get(index + 1)
            .is_some_and(|next| next.kind == TokenKind::Word && next.is("of"))
        {
            continue;
        }
        let number_before = tokens[..index].iter().any(|candidate| {
            candidate.kind == TokenKind::Number
                || (candidate.kind == TokenKind::Word && number_words::is_word(&candidate.lower))
        });
        if number_before {
            return true;
        }
    }
    false
}

/// Strips one leading literary adverb and an optional comma.
#[must_use]
pub(crate) fn strip_leading_narrative_adverb(text: &str) -> &str {
    let trimmed = text.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    for adverb in [
        "at last",
        "finally",
        "eventually",
        "quietly",
        "softly",
        "slowly",
        "gently",
        "suddenly",
        "barely",
        "still",
        "only",
    ] {
        if let Some(rest) = lower.strip_prefix(adverb) {
            if rest.is_empty()
                || rest.starts_with(',')
                || rest.chars().next().is_some_and(char::is_whitespace)
            {
                let rest = &trimmed[adverb.len()..];
                return rest.trim_start().trim_start_matches(',').trim_start();
            }
        }
    }
    trimmed
}
