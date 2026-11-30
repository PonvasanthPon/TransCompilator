//! Adversarial LSP boundary regressions for release hardening.

use std::collections::BTreeMap;

use tc_lsp::Json;
use tc_lsp::doc::{Position, line_text, position_at, word_at};
use tc_lsp::{Server, json};

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn random_text(seed: u64, limit: usize) -> String {
    let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    let alphabet = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ()[]{}<>,;:.\"'\n\t-_/#$%&|!?=+*éΩ中🙂";
    let characters = alphabet.chars().collect::<Vec<_>>();
    let length = usize::try_from(next(&mut state) % limit as u64).unwrap_or(0);
    let mut text = String::with_capacity(length);
    for _ in 0..length {
        let index = usize::try_from(next(&mut state) % characters.len() as u64).unwrap_or(0);
        text.push(characters[index]);
    }
    text
}

#[test]
fn fuzz_10000_lsp_transport_and_document_boundaries() {
    for seed in 0..10_000_u64 {
        let text = random_text(seed, 192);
        let _ = json::parse(&text);
        let _ = line_text(&text, 0);
        let position = position_at(&text, text.len().min(3));
        let _ = word_at(&text, position);
        let _ = Position::new(position.line, position.character);
    }
}

#[test]
fn fuzz_128_full_language_server_sessions_do_not_panic() {
    let mut server = Server::new();
    let initialize = Json::object([
        ("jsonrpc", Json::string("2.0")),
        ("id", Json::Number(1)),
        ("method", Json::string("initialize")),
        (
            "params",
            Json::object([("capabilities", Json::Object(BTreeMap::default()))]),
        ),
    ]);
    let _ = server.handle(initialize);
    for seed in 0..128_u64 {
        let text = if seed == 0 {
            String::new()
        } else {
            random_text(seed, 256)
        };
        let uri = format!("file:///tmp/tc-fuzz-{seed}.eng");
        let open = Json::object([
            ("jsonrpc", Json::string("2.0")),
            ("method", Json::string("textDocument/didOpen")),
            (
                "params",
                Json::object([(
                    "textDocument",
                    Json::object([
                        ("uri", Json::string(uri.clone())),
                        ("text", Json::string(text)),
                        ("version", Json::Number(1)),
                    ]),
                )]),
            ),
        ]);
        let _ = server.handle(open);
        for (id, method) in [
            (2, "textDocument/semanticTokens/full"),
            (3, "textDocument/hover"),
            (4, "textDocument/completion"),
        ] {
            let message = Json::object([
                ("jsonrpc", Json::string("2.0")),
                (
                    "id",
                    Json::Number(id + i64::try_from(seed).unwrap_or(0) * 10),
                ),
                ("method", Json::string(method)),
                (
                    "params",
                    Json::object([
                        (
                            "textDocument",
                            Json::object([("uri", Json::string(uri.clone()))]),
                        ),
                        (
                            "position",
                            Json::object([
                                ("line", Json::Number(0)),
                                ("character", Json::Number(0)),
                            ]),
                        ),
                    ]),
                ),
            ]);
            let outcome = server.handle(message);
            assert!(!outcome.messages.is_empty(), "seed {seed}: {method}");
        }
    }
}
