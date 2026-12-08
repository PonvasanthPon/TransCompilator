//! 2D grid prose lowering.
//!
//! Grids are ordinary `List of whole number` values in Core-7.  The semantics
//! layer records the column stride in a hidden `__grid_cols_<name>` binding and
//! rewrites prose cell references into flat item access.

use super::{Lowerer, Token, TokenKind, grid_stride_name, is_simple_name, lower_name, tokenize};

impl Lowerer<'_> {
    /// Returns true when `name` has the hidden stride binding of a grid.
    pub(super) fn is_grid_name(&self, name: &str) -> bool {
        let stride = grid_stride_name(name);
        self.lookup(&stride).is_some() || self.globals.contains_key(&stride)
    }

    /// Rewrites `cell <row>, <col> of <grid>` and the long prose form into flat
    /// list-item expressions using the grid's recorded column stride.
    pub(super) fn rewrite_grid_cells(&self, text: &str) -> String {
        let tokens = tokenize(text);
        let mut output = String::with_capacity(text.len());
        let mut cursor = 0_usize;
        let mut index = 0_usize;
        while index < tokens.len() {
            if let Some((start, end, replacement, next)) = self.grid_cell_at(text, &tokens, index) {
                if start >= cursor {
                    output.push_str(&text[cursor..start]);
                    output.push_str(&replacement);
                    cursor = end;
                    index = next;
                    continue;
                }
            }
            index += 1;
        }
        output.push_str(&text[cursor..]);
        output
    }

    fn grid_cell_at(
        &self,
        text: &str,
        tokens: &[Token],
        index: usize,
    ) -> Option<(usize, usize, String, usize)> {
        let cell = tokens.get(index)?;
        if !cell.is("cell") {
            return None;
        }
        let start = if index > 0 && tokens.get(index - 1).is_some_and(|token| token.is("the")) {
            tokens[index - 1].start
        } else {
            cell.start
        };
        let long_form = tokens.get(index + 1).is_some_and(|token| token.is("at"))
            && tokens.get(index + 2).is_some_and(|token| token.is("row"));
        let row_start = if long_form { index + 3 } else { index + 1 };
        let comma = next_top_level(tokens, row_start, |token| token.text == ",")?;
        if comma <= row_start {
            return None;
        }
        let row_text = text[tokens[row_start].start..tokens[comma].start].trim();
        if row_text.is_empty() {
            return None;
        }
        let col_start = if long_form {
            let after_comma = comma + 1;
            if !tokens
                .get(after_comma)
                .is_some_and(|token| token.is("column"))
            {
                return None;
            }
            after_comma + 1
        } else {
            comma + 1
        };
        if col_start >= tokens.len() {
            return None;
        }
        let (of_index, grid_index) = self.find_grid_of(tokens, col_start)?;
        if of_index <= col_start {
            return None;
        }
        let col_text = text[tokens[col_start].start..tokens[of_index].start].trim();
        if col_text.is_empty() {
            return None;
        }
        let grid_token = tokens.get(grid_index).filter(|token| token.is_word())?;
        let grid = lower_name(&grid_token.text);
        if !is_simple_name(&grid) || !self.is_grid_name(&grid) {
            return None;
        }
        let replacement = format!(
            "item (({row_text}) times {} plus ({col_text})) of {grid}",
            grid_stride_name(&grid)
        );
        Some((start, grid_token.end, replacement, grid_index + 1))
    }

    fn find_grid_of(&self, tokens: &[Token], start: usize) -> Option<(usize, usize)> {
        let mut depth = 0_i32;
        for (index, token) in tokens.iter().enumerate().skip(start) {
            if token.kind == TokenKind::Symbol {
                match token.text.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => depth -= 1,
                    _ => {}
                }
                continue;
            }
            if depth != 0 || !token.is("of") {
                continue;
            }
            let mut grid_index = index + 1;
            if tokens
                .get(grid_index)
                .is_some_and(|candidate| candidate.is("the"))
            {
                grid_index += 1;
            }
            if let Some(candidate) = tokens.get(grid_index) {
                if candidate.is_word() {
                    let name = lower_name(&candidate.text);
                    if is_simple_name(&name) && self.is_grid_name(&name) {
                        return Some((index, grid_index));
                    }
                }
            }
        }
        None
    }
}

fn next_top_level(
    tokens: &[Token],
    start: usize,
    predicate: impl Fn(&Token) -> bool,
) -> Option<usize> {
    let mut depth = 0_i32;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        if token.kind == TokenKind::Symbol {
            match token.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
            if depth == 0 && predicate(token) {
                return Some(index);
            }
            continue;
        }
        if depth == 0 && predicate(token) {
            return Some(index);
        }
    }
    None
}
