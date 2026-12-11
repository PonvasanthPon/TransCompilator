//! Lowering of narrative-prose structures into Core-7 statement forms.
//!
//! Story-paced quantities become ordinary locals, story loops become the
//! existing inclusive range quantifier, and literary dialogue becomes `Show`.
//! Pure narration is traced as omitted prose so editors keep their exact
//! comment spans.

use super::{
    AstExpr, AstStmt, AstType, GlobalQuantifier, IntentVerdict, Lowerer, QuantDomainSpec, RawItem,
    RawSentence, SemanticError, SemanticErrorKind, Span, analyze_clause, classify,
    raw_item_end_line, raw_item_start_line,
};
use crate::narrative::{
    ArrivalBranch, Bound, LoopHeader, QuantityIntroduction, RangeBranch, RangeKind,
    dialogue_quotes, parse_arrival_branch, parse_loop_header, parse_quantity, parse_range_branch,
    pluralize, singularize,
};

fn span_at(base: Span, text: &str, offset: usize) -> Span {
    let clamped = offset.min(text.len());
    let col = base.col + u32::try_from(text[..clamped].chars().count()).unwrap_or(0);
    Span {
        line: base.line,
        col,
    }
}

impl Lowerer<'_> {
    fn trace_narrative(&mut self, text: &str, span: Span, verdict: IntentVerdict) {
        let sentence = RawSentence {
            text: text.to_string(),
            raw: text.to_string(),
            span,
            fillers: Vec::new(),
        };
        let clause = analyze_clause(self.parser, &sentence);
        let canonical = if verdict.is_exec() {
            crate::paraphrase::canonicalize_statement(text)
        } else {
            String::new()
        };
        let _ = self.trace_sentence(&sentence, &clause, None, verdict.clone());
        self.push_paraphrase(&sentence, verdict, canonical);
    }

    fn trace_omitted(&mut self, text: &str, span: Span, reason: &str) {
        self.trace_narrative(
            text,
            span,
            IntentVerdict::CommentOmitted {
                reason: reason.to_string(),
            },
        );
    }

    fn narrative_quantity_name(&self, var: &str) -> Option<String> {
        let plural = pluralize(var);
        if let Some((name, _)) = self
            .narrative_quantities
            .iter()
            .rev()
            .find(|(name, _)| *name == plural || singularize(name) == var)
        {
            return Some(name.clone());
        }
        if let Some((name, _)) = self.narrative_quantities.last() {
            return Some(name.clone());
        }
        self.narrative_loop_end.clone()
    }

    fn bound_text(&self, bound: &Bound, var: &str) -> Option<String> {
        match bound {
            Bound::Number(value) => Some(value.to_string()),
            Bound::Last => self.narrative_quantity_name(var),
            Bound::Expr(text) => Some(text.clone()),
        }
    }

    /// Lowers one inline narrative body into executable statements plus
    /// omitted prose spans.
    pub(super) fn lower_narrative_body(
        &mut self,
        text: &str,
        base: Span,
        source: &str,
        depth: usize,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        let mut statements = Vec::new();
        let mut cursor = 0;
        for piece in crate::narrative::split_narrative_sentences(text) {
            let offset = source[cursor..]
                .find(&piece)
                .map(|value| cursor + value)
                .or_else(|| source.find(&piece))
                .unwrap_or(0);
            cursor = offset + piece.len();
            let span = span_at(base, source, offset);
            let sentence = RawSentence {
                text: piece.clone(),
                raw: piece.clone(),
                span,
                fillers: Vec::new(),
            };
            let items = [RawItem::Sentence(sentence.clone())];
            let mut inner_index = 0;
            if let Some(mut lowered) =
                self.try_lower_narrative(&items, &mut inner_index, depth + 1)?
            {
                statements.append(&mut lowered);
                continue;
            }
            let tree = analyze_clause(self.parser, &sentence);
            let verdict = classify(&piece, &tree, None);
            let _ = self.trace_sentence(&sentence, &tree, None, verdict.clone());
            if verdict.is_exec() {
                self.push_paraphrase(
                    &sentence,
                    verdict,
                    crate::paraphrase::canonicalize_statement(&piece),
                );
                statements.extend(self.lower_core(&piece, span, None, None, depth + 1)?);
            } else {
                self.push_paraphrase(&sentence, verdict, String::new());
            }
        }
        Ok(statements)
    }

    fn lower_quantity(
        &mut self,
        quantity: QuantityIntroduction,
        text: &str,
        span: Span,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        let ty = AstType::I64;
        let value = AstExpr::ConstInt(quantity.value, Some(ty.clone()));
        let mut statements = Vec::new();
        if self.lookup(&quantity.name).is_some() || self.globals.contains_key(&quantity.name) {
            statements.extend(self.assign_text(&quantity.name, value, span, false)?);
        } else {
            self.declare(&quantity.name, ty.clone());
            self.introduce_name(&quantity.name, &ty, span);
            statements.push(AstStmt::Let {
                name: quantity.name.clone(),
                ty: Some(ty),
                init: value,
                span: self.span(span),
            });
        }
        self.narrative_quantities
            .retain(|(name, _)| name != &quantity.name);
        self.narrative_quantities
            .push((quantity.name.clone(), quantity.value));
        self.trace_narrative(text, span, IntentVerdict::Exec);
        if let Some(trailing) = quantity.trailing {
            if let Some(offset) = text.find(&trailing) {
                self.trace_omitted(&trailing, span_at(span, text, offset), "narrative prose");
            }
        }
        Ok(statements)
    }

    fn lower_loop(
        &mut self,
        items: &[RawItem],
        index: &mut usize,
        header: LoopHeader,
        text: &str,
        span: Span,
        depth: usize,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        let Some(start) = self.bound_text(&header.start, &header.var) else {
            self.trace_omitted(text, span, "unresolved narrative range");
            *index += 1;
            return Ok(Vec::new());
        };
        let Some(end) = self.bound_text(&header.end, &header.var) else {
            self.trace_omitted(text, span, "unresolved narrative range");
            *index += 1;
            return Ok(Vec::new());
        };
        let mut body = Vec::new();
        let mut cursor = *index + 1;
        let mut last_line = raw_item_end_line(&items[*index]);
        while cursor < items.len() {
            let start_line = raw_item_start_line(&items[cursor]);
            if start_line > last_line.saturating_add(1) {
                break;
            }
            body.push(items[cursor].clone());
            last_line = raw_item_end_line(&items[cursor]);
            cursor += 1;
        }
        if body.is_empty() {
            return Err(self.error(span, SemanticErrorKind::Lowering, "empty loop body"));
        }
        let display = format!("For every {} from {} to {}", header.var, start, end);
        let global = GlobalQuantifier {
            var: header.var.clone(),
            domain: QuantDomainSpec::Range {
                start,
                end: end.clone(),
                step: None,
            },
            body: None,
            display,
        };
        self.trace_narrative(text, span, IntentVerdict::Exec);
        if let Some(trailing) = header.trailing {
            if let Some(offset) = text.find(&trailing) {
                self.trace_omitted(&trailing, span_at(span, text, offset), "narrative prose");
            }
        }
        let previous_end = self.narrative_loop_end.replace(end);
        let lowered = self.lower_global_quantifier(global, Some(&body), span, depth + 1);
        self.narrative_loop_end = previous_end;
        *index = cursor;
        lowered
    }

    fn condition_for(
        &mut self,
        var: &str,
        kind: RangeKind,
        bound: &Bound,
        span: Span,
    ) -> Result<Option<AstExpr>, SemanticError> {
        let Some(text) = self.bound_text(bound, var) else {
            return Ok(None);
        };
        let value = self.parse_value(&text, span)?;
        let op = match kind {
            RangeKind::AtMost => tc_ir::BinOp::Le,
            RangeKind::Above => tc_ir::BinOp::Gt,
        };
        Ok(Some(AstExpr::Binary {
            op,
            lhs: Box::new(AstExpr::Var(var.to_string())),
            rhs: Box::new(value),
        }))
    }

    fn lower_narrative_siblings(
        &mut self,
        pieces: &[String],
        source: &str,
        base: Span,
        depth: usize,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        let mut items = Vec::new();
        let mut cursor = 0;
        for piece in pieces {
            let offset = source[cursor..]
                .find(piece)
                .map(|value| cursor + value)
                .or_else(|| source.find(piece))
                .unwrap_or(0);
            cursor = offset + piece.len();
            items.push(RawItem::Sentence(RawSentence {
                text: piece.clone(),
                raw: piece.clone(),
                span: span_at(base, source, offset),
                fillers: Vec::new(),
            }));
        }
        self.lower_items(&items, depth + 1)
    }

    fn lower_range_branch(
        &mut self,
        branch: RangeBranch,
        text: &str,
        span: Span,
        depth: usize,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        let Some(var) = self.active_loop_var.clone() else {
            self.trace_omitted(text, span, "narrative prose");
            return Ok(Vec::new());
        };
        let Some(condition) = self.condition_for(&var, branch.kind, &branch.bound, span)? else {
            self.trace_omitted(text, span, "narrative prose");
            return Ok(Vec::new());
        };
        let body_offset = text.find(&branch.body).unwrap_or(0);
        let body_span = span_at(span, text, body_offset);
        let pieces = crate::narrative::split_narrative_sentences(&branch.body);
        let first = pieces.first().cloned().unwrap_or_default();
        self.trace_narrative(text, span, IntentVerdict::Exec);
        self.push_scope(super::ScopeKind::IfThen);
        let body = self.lower_narrative_body(&first, body_span, &branch.body, depth + 1);
        self.pop_scope();
        let body = body?;
        let mut statements = vec![AstStmt::If {
            cond: condition,
            then_body: body,
            else_body: Vec::new(),
            span: self.span(span),
        }];
        if pieces.len() > 1 {
            statements.extend(self.lower_narrative_siblings(
                &pieces[1..],
                &branch.body,
                body_span,
                depth,
            )?);
        }
        Ok(statements)
    }

    fn lower_arrival_branch(
        &mut self,
        branch: ArrivalBranch,
        text: &str,
        span: Span,
        depth: usize,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        let Some(var) = self.active_loop_var.clone() else {
            self.trace_omitted(text, span, "narrative prose");
            return Ok(Vec::new());
        };
        let Some(value_text) = self.bound_text(&branch.bound, &var) else {
            self.trace_omitted(text, span, "narrative prose");
            return Ok(Vec::new());
        };
        let value = self.parse_value(&value_text, span)?;
        let condition = AstExpr::Binary {
            op: tc_ir::BinOp::Eq,
            lhs: Box::new(AstExpr::Var(var)),
            rhs: Box::new(value),
        };
        let body_offset = text.find(&branch.body).unwrap_or(0);
        let body_span = span_at(span, text, body_offset);
        let pieces = crate::narrative::split_narrative_sentences(&branch.body);
        let first = pieces.first().cloned().unwrap_or_default();
        self.trace_narrative(text, span, IntentVerdict::Exec);
        self.push_scope(super::ScopeKind::IfThen);
        let body = self.lower_narrative_body(&first, body_span, &branch.body, depth + 1);
        self.pop_scope();
        let body = body?;
        let mut statements = vec![AstStmt::If {
            cond: condition,
            then_body: body,
            else_body: Vec::new(),
            span: self.span(span),
        }];
        if pieces.len() > 1 {
            statements.extend(self.lower_narrative_siblings(
                &pieces[1..],
                &branch.body,
                body_span,
                depth,
            )?);
        }
        Ok(statements)
    }

    fn lower_dialogue(
        &mut self,
        quotes: &[String],
        text: &str,
        span: Span,
        depth: usize,
    ) -> Result<Vec<AstStmt>, SemanticError> {
        self.trace_narrative(text, span, IntentVerdict::Exec);
        let mut statements = Vec::new();
        for quote in quotes {
            let show = format!("Show {quote}");
            statements.extend(self.lower_core(&show, span, None, None, depth + 1)?);
        }
        Ok(statements)
    }

    /// Attempts to lower one narrative item. Returns `None` when the sentence
    /// is ordinary computational English.
    pub(super) fn try_lower_narrative(
        &mut self,
        items: &[RawItem],
        index: &mut usize,
        depth: usize,
    ) -> Result<Option<Vec<AstStmt>>, SemanticError> {
        let RawItem::Sentence(sentence) = &items[*index] else {
            return Ok(None);
        };
        let text = sentence.text.clone();
        let span = sentence.span;
        if let Some(quantity) = parse_quantity(&text) {
            let lowered = self.lower_quantity(quantity, &text, span)?;
            *index += 1;
            return Ok(Some(lowered));
        }
        if let Some(header) = parse_loop_header(&text) {
            return self
                .lower_loop(items, index, header, &text, span, depth)
                .map(Some);
        }
        if let Some(branch) = parse_range_branch(&text) {
            let lowered = self.lower_range_branch(branch, &text, span, depth)?;
            *index += 1;
            return Ok(Some(lowered));
        }
        if let Some(branch) = parse_arrival_branch(&text) {
            let lowered = self.lower_arrival_branch(branch, &text, span, depth)?;
            *index += 1;
            return Ok(Some(lowered));
        }
        let quotes = dialogue_quotes(&text);
        if !quotes.is_empty() {
            let lowered = self.lower_dialogue(&quotes, &text, span, depth)?;
            *index += 1;
            return Ok(Some(lowered));
        }
        Ok(None)
    }
}
