//! Native R1 Editor library: UTF-8 buffer, key decoding, terminal safety,
//! in-process compiler bridge, ANSI UI, and application state.
//!
//! Pipeline position: in-process editor front end over the same compiler and
//! interpreter/ELF64 parity runner.
#![deny(unsafe_op_in_unsafe_fn)]
pub mod app;
pub mod buffer;
pub mod elf_inspect;
pub mod highlight;
pub mod keys;
pub mod presets;
mod process;
pub mod runner;
pub mod terminal;
pub mod theme;
pub mod ui;

pub use app::{EditorApp, Mode, PromptKind};
pub use buffer::TextBuffer;
pub use highlight::{LineState, StyledSpan, TokenStyle, highlight_line};
pub use keys::{KeyEvent, decode_keys};
pub use presets::{PRESETS, Preset, preset, presets};
pub use runner::{
    OutputTab, RunResult, build_elf_artifact, run_elf_with_parity, run_ir, run_paraphrase,
    run_trace,
};
pub use terminal::{RawTerminal, terminal_size};
pub use theme::{Rgb, Style, Theme, ThemeId};

/// Returns the canonical crate name.
#[must_use]
pub fn crate_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

/// Returns the editor version string.
#[must_use]
pub fn version() -> String {
    format!("R1 Editor {} (tc_r1)", env!("CARGO_PKG_VERSION"))
}
