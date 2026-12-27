//! Deterministic TypeScript-subset → JavaScript stripper for direct-code
//! behaviour scripts (stage 19).
//!
//! The full TypeScript language is out of scope for a 32 KiB embedded game
//! script; instead we accept the common typed forms used with the Pixia game
//! API and return a typed error for unsupported TS constructs:
//! - `interface Name { ... }` and `type Name = ...;` declarations are removed.
//! - Type annotations on function/arrow parameters (including optional `?`)
//!   and return types are removed.
//! - `const`/`let`/`var` variable annotations are removed.
//! - `expr as Type` casts are removed.
//! Removed text is replaced by whitespace/newlines so line numbers in errors
//! still match the user's source.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ident,
    Number,
    Str,
    Punct,
    Comment,
}

#[derive(Debug, Clone, Copy)]
struct Tok {
    kind: Kind,
    start: usize,
    end: usize,
}

fn tokenize(source: &str) -> Vec<Tok> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(Tok {
                kind: Kind::Comment,
                start,
                end: i,
            });
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            out.push(Tok {
                kind: Kind::Comment,
                start,
                end: i,
            });
            continue;
        }
        if b == b'\'' || b == b'"' || b == b'`' {
            let quote = b;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(Tok {
                kind: Kind::Str,
                start,
                end: i.min(bytes.len()),
            });
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' || b == b'$' {
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
            {
                i += 1;
            }
            out.push(Tok {
                kind: Kind::Ident,
                start,
                end: i,
            });
            continue;
        }
        if b.is_ascii_digit() {
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            out.push(Tok {
                kind: Kind::Number,
                start,
                end: i,
            });
            continue;
        }
        i += 1;
        out.push(Tok {
            kind: Kind::Punct,
            start,
            end: i,
        });
    }
    out
}

fn text<'a>(source: &'a str, tok: &Tok) -> &'a str {
    &source[tok.start..tok.end]
}

fn next_sig(tokens: &[Tok], mut i: usize) -> Option<usize> {
    while i < tokens.len() {
        if tokens[i].kind != Kind::Comment {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn prev_sig(tokens: &[Tok], mut i: usize) -> Option<usize> {
    while i > 0 {
        i -= 1;
        if tokens[i].kind != Kind::Comment {
            return Some(i);
        }
    }
    None
}

fn matching(tokens: &[Tok], open: usize, source: &str) -> Option<usize> {
    let open_ch = text(source, &tokens[open]).chars().next()?;
    let close_ch = match open_ch {
        '(' => ')',
        '{' => '}',
        '[' => ']',
        '<' => '>',
        _ => return None,
    };
    let mut depth = 0_i32;
    for (index, tok) in tokens.iter().enumerate().skip(open) {
        if tok.kind != Kind::Punct {
            continue;
        }
        let ch = text(source, tok).chars().next()?;
        if ch == open_ch {
            depth += 1;
        } else if ch == close_ch {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

struct Stripper<'a> {
    source: &'a str,
    tokens: Vec<Tok>,
    delete: Vec<(usize, usize)>,
}

impl<'a> Stripper<'a> {
    fn mark(&mut self, from_tok: usize, to_tok_exclusive: usize) {
        if from_tok >= to_tok_exclusive || to_tok_exclusive > self.tokens.len() {
            return;
        }
        let start = self.tokens[from_tok].start;
        let end = self.tokens[to_tok_exclusive - 1].end;
        self.delete.push((start, end));
    }

    fn is_punct(&self, index: usize, ch: char) -> bool {
        self.tokens
            .get(index)
            .is_some_and(|tok| tok.kind == Kind::Punct && text(self.source, tok) == ch.to_string())
    }

    fn is_ident(&self, index: usize, word: &str) -> bool {
        self.tokens
            .get(index)
            .is_some_and(|tok| tok.kind == Kind::Ident && text(self.source, tok) == word)
    }

    /// Strips a type expression starting at `from` until one of `stops` appears
    /// at bracket depth 0 (`<`/`>` tracked as generic depth). Returns the index
    /// of the stop token (or end).
    fn skip_type(&self, from: usize, stops: &[&str]) -> usize {
        let mut paren = 0_i32;
        let mut brace = 0_i32;
        let mut bracket = 0_i32;
        let mut angle = 0_i32;
        let mut i = from;
        while i < self.tokens.len() {
            let tok = self.tokens[i];
            if tok.kind == Kind::Comment {
                i += 1;
                continue;
            }
            let txt = text(self.source, &tok);
            if paren == 0 && brace == 0 && bracket == 0 && angle == 0 {
                if tok.kind == Kind::Punct && stops.contains(&txt) {
                    return i;
                }
                if tok.kind == Kind::Ident && stops.contains(&txt) {
                    return i;
                }
            }
            if tok.kind == Kind::Punct {
                match txt {
                    "(" => paren += 1,
                    ")" => {
                        if paren == 0 && stops.contains(&")") {
                            return i;
                        }
                        paren -= 1;
                    }
                    "{" => brace += 1,
                    "}" => {
                        if brace == 0 && stops.contains(&"}") {
                            return i;
                        }
                        brace -= 1;
                    }
                    "[" => bracket += 1,
                    "]" => bracket -= 1,
                    "<" => angle += 1,
                    ">" => {
                        if angle > 0 {
                            angle -= 1;
                        }
                    }
                    _ => {}
                }
                if paren < 0 || brace < 0 || bracket < 0 {
                    return i;
                }
            }
            i += 1;
        }
        i
    }

    fn strip_interfaces_and_types(&mut self) {
        let mut i = 0usize;
        while i < self.tokens.len() {
            let tok = self.tokens[i];
            if tok.kind == Kind::Ident && matches!(text(self.source, &tok), "interface" | "type") {
                let keyword = text(self.source, &tok).to_string();
                let Some(name) = next_sig(&self.tokens, i + 1) else {
                    i += 1;
                    continue;
                };
                if self.tokens[name].kind != Kind::Ident {
                    i += 1;
                    continue;
                }
                let after = next_sig(&self.tokens, name + 1);
                let looks_like_decl = if keyword == "interface" {
                    after.is_some_and(|a| {
                        self.is_punct(a, '{')
                            || self.is_ident(a, "extends")
                            || self.is_punct(a, '<')
                    })
                } else {
                    after.is_some_and(|a| self.is_punct(a, '=') || self.is_punct(a, '<'))
                };
                if !looks_like_decl {
                    i += 1;
                    continue;
                }
                if keyword == "interface" {
                    let mut open = after.unwrap_or(i);
                    while open < self.tokens.len() && !self.is_punct(open, '{') {
                        open += 1;
                    }
                    if let Some(close) = matching(&self.tokens, open, self.source) {
                        let mut end = close + 1;
                        if let Some(semi) =
                            next_sig(&self.tokens, end).filter(|semi| self.is_punct(*semi, ';'))
                        {
                            end = semi + 1;
                        }
                        self.mark(i, end);
                        i = end;
                        continue;
                    }
                } else {
                    let mut eq = after.unwrap_or(i);
                    // Skip generic parameters `<...>` before `=`.
                    while eq < self.tokens.len() && !self.is_punct(eq, '=') {
                        eq += 1;
                    }
                    let mut end = eq;
                    let mut depth = 0_i32;
                    while end < self.tokens.len() {
                        if self.tokens[end].kind == Kind::Punct {
                            match text(self.source, &self.tokens[end]) {
                                "(" | "{" | "[" => depth += 1,
                                ")" | "}" | "]" => depth -= 1,
                                ";" if depth <= 0 => {
                                    end += 1;
                                    break;
                                }
                                _ => {}
                            }
                        }
                        end += 1;
                    }
                    self.mark(i, end);
                    i = end;
                    continue;
                }
            }
            i += 1;
        }
    }

    fn is_param_paren(&self, open: usize) -> Option<usize> {
        let close = matching(&self.tokens, open, self.source)?;
        let prev = prev_sig(&self.tokens, open);
        let is_function_decl = prev.is_some_and(|p| {
            self.is_ident(p, "function")
                || (self.tokens[p].kind == Kind::Ident
                    && prev_sig(&self.tokens, p).is_some_and(|pp| {
                        self.is_ident(pp, "function") || self.is_ident(pp, "async")
                    }))
        });
        let after = next_sig(&self.tokens, close + 1);
        let is_arrow = after.is_some_and(|a| self.is_punct(a, '='));
        if is_function_decl || is_arrow {
            return Some(close);
        }
        // Arrow with return type `(params): Type =>`.
        let arrow_return = after
            .filter(|a| self.is_punct(*a, ':'))
            .map(|a| self.skip_type(a + 1, &["{", "="]));
        if arrow_return.is_some_and(|stop| self.is_punct(stop, '=')) {
            return Some(close);
        }
        None
    }

    fn strip_params_and_returns(&mut self) {
        let mut i = 0usize;
        while i < self.tokens.len() {
            if !self.is_punct(i, '(') {
                i += 1;
                continue;
            }
            let Some(close) = self.is_param_paren(i) else {
                i += 1;
                continue;
            };
            // Split parameters at top-level commas and strip each annotation.
            let mut cursor = i + 1;
            while cursor < close {
                // Find segment end at top-level comma.
                let seg_start = cursor;
                let mut seg_end = cursor;
                let mut depth = 0_i32;
                while seg_end < close {
                    let tok = self.tokens[seg_end];
                    if tok.kind == Kind::Punct {
                        match text(self.source, &tok) {
                            "(" | "{" | "[" => depth += 1,
                            ")" | "}" | "]" => depth -= 1,
                            "," if depth == 0 => break,
                            _ => {}
                        }
                    }
                    seg_end += 1;
                }
                // Locate top-level ':' (before any top-level '=').
                let mut colon = None;
                let mut equals = None;
                let mut d = 0_i32;
                for idx in seg_start..seg_end {
                    let tok = self.tokens[idx];
                    if tok.kind != Kind::Punct {
                        continue;
                    }
                    match text(self.source, &tok) {
                        "(" | "{" | "[" | "<" => d += 1,
                        ")" | "}" | "]" | ">" => d -= 1,
                        "=" if d == 0 => {
                            equals = Some(idx);
                            break;
                        }
                        ":" if d == 0 => {
                            colon = Some(idx);
                            break;
                        }
                        _ => {}
                    }
                }
                if let Some(colon) = colon {
                    let end_limit = if let Some(eq) = equals { eq } else { seg_end };
                    // Remove optional `?` right before the colon.
                    if let Some(prev) = prev_sig(&self.tokens, colon)
                        .filter(|prev| *prev >= seg_start && self.is_punct(*prev, '?'))
                    {
                        self.mark(prev, prev + 1);
                    }
                    self.mark(colon, end_limit);
                }
                cursor = seg_end + 1;
            }
            // Return type annotation after `)`.
            let mut after = close + 1;
            while after < self.tokens.len() && self.tokens[after].kind == Kind::Comment {
                after += 1;
            }
            if after < self.tokens.len() && self.is_punct(after, ':') {
                let stop = self.skip_type(after + 1, &["{", "="]);
                if stop > after + 1 {
                    self.mark(after, stop);
                }
            }
            i = close + 1;
        }
    }

    fn strip_variable_annotations(&mut self) {
        let mut i = 0usize;
        while i < self.tokens.len() {
            let tok = self.tokens[i];
            if tok.kind != Kind::Ident
                || !matches!(text(self.source, &tok), "const" | "let" | "var")
            {
                i += 1;
                continue;
            }
            let Some(name) = next_sig(&self.tokens, i + 1) else {
                i += 1;
                continue;
            };
            if self.tokens[name].kind != Kind::Ident {
                i += 1;
                continue;
            }
            let mut after = next_sig(&self.tokens, name + 1);
            if after.is_some_and(|a| self.is_punct(a, '?') || self.is_punct(a, '!')) {
                after = after.and_then(|a| next_sig(&self.tokens, a + 1));
            }
            match after {
                Some(colon) if self.is_punct(colon, ':') => {
                    let stop = self.skip_type(colon + 1, &["=", ";", ",", "in", "of"]);
                    self.mark(colon, stop);
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn strip_as_casts(&mut self) {
        let mut i = 0usize;
        while i < self.tokens.len() {
            if self.is_ident(i, "as") {
                let prev = prev_sig(&self.tokens, i);
                let prev_is_property = prev.is_some_and(|p| self.is_punct(p, '.'));
                let prev_is_value = prev.is_some_and(|p| {
                    let tok = self.tokens[p];
                    tok.kind != Kind::Comment && !self.is_punct(p, ';') && !self.is_punct(p, '{')
                });
                if prev_is_value && !prev_is_property {
                    let mut end = i + 1;
                    if let Some(next) = next_sig(&self.tokens, end)
                        .filter(|next| self.tokens[*next].kind == Kind::Ident)
                    {
                        end = next + 1;
                        // Qualified names `A.B` and generic arguments.
                        loop {
                            let Some(n) = next_sig(&self.tokens, end) else {
                                break;
                            };
                            if !self.is_punct(n, '.') {
                                break;
                            }
                            let Some(id) = next_sig(&self.tokens, n + 1)
                                .filter(|id| self.tokens[*id].kind == Kind::Ident)
                            else {
                                break;
                            };
                            end = id + 1;
                        }
                        if let Some(gt) = next_sig(&self.tokens, end)
                            .filter(|lt| self.is_punct(*lt, '<'))
                            .and_then(|lt| matching(&self.tokens, lt, self.source))
                        {
                            end = gt + 1;
                        }
                        self.mark(i, end);
                        i = end;
                        continue;
                    }
                }
            }
            i += 1;
        }
    }

    fn check_unsupported(&self) -> Result<(), String> {
        for (index, tok) in self.tokens.iter().enumerate() {
            if tok.kind != Kind::Ident {
                continue;
            }
            let word = text(self.source, tok);
            if matches!(word, "enum" | "namespace" | "declare") {
                let prev = prev_sig(&self.tokens, index);
                if prev.is_none_or(|p| self.is_punct(p, ';') || self.is_punct(p, '}')) {
                    return Err(format!(
                        "TypeScript '{word}' is not supported in game scripts; write plain JavaScript or a typed function"
                    ));
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> String {
        let mut ranges = self.delete;
        ranges.sort_by_key(|range| range.0);
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (start, end) in ranges {
            match merged.last_mut() {
                Some(last) if start <= last.1 => {
                    last.1 = last.1.max(end);
                }
                _ => merged.push((start, end)),
            }
        }
        let bytes = self.source.as_bytes();
        let mut out = String::with_capacity(self.source.len());
        let mut cursor = 0usize;
        for (start, end) in merged {
            if start > cursor {
                out.push_str(&self.source[cursor..start]);
            }
            // Preserve newlines so runtime error line numbers match the source.
            for &b in &bytes[start.min(bytes.len())..end.min(bytes.len())] {
                if b == b'\n' {
                    out.push('\n');
                } else if b == b'\r' {
                    out.push('\r');
                } else {
                    out.push(' ');
                }
            }
            cursor = end;
        }
        if cursor < self.source.len() {
            out.push_str(&self.source[cursor..]);
        }
        // Collapse the whitespace-only leftovers of removed blocks to avoid
        // blank lines piling up while keeping all line breaks.
        out
    }
}

/// Converts a JavaScript or supported-TypeScript script to runnable JS.
pub fn compile_script_source(
    language: pixia_ir::ScriptLanguage,
    source: &str,
) -> Result<String, String> {
    match language {
        pixia_ir::ScriptLanguage::Js => Ok(source.to_string()),
        pixia_ir::ScriptLanguage::Ts => strip_typescript(source),
    }
}

pub fn strip_typescript(source: &str) -> Result<String, String> {
    let tokens = tokenize(source);
    let mut stripper = Stripper {
        source,
        tokens,
        delete: Vec::new(),
    };
    stripper.check_unsupported()?;
    stripper.strip_interfaces_and_types();
    stripper.strip_params_and_returns();
    stripper.strip_variable_annotations();
    stripper.strip_as_casts();
    Ok(stripper.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_passes_through_unchanged() {
        let src = "game.on('start', () => game.variables.set('quest', 5));";
        assert_eq!(
            compile_script_source(pixia_ir::ScriptLanguage::Js, src).unwrap(),
            src
        );
    }

    #[test]
    fn strips_interfaces_aliases_params_returns_vars_and_casts() {
        let src = "interface Ctx { value: number; name: string }\ntype Handler = (ctx: Ctx) => void;\nconst base: number = 2;\nfunction bump(game: GameApi, ctx: Ctx, extra?: number): void {\n  const n = (ctx.value as number) + base;\n  game.variables.set('quest', n);\n}\ngame.on('start', (g: GameApi): void => { bump(g, { value: 3, name: 'x' }); });\n";
        let js = strip_typescript(src).unwrap();
        assert!(!js.contains("interface Ctx"));
        assert!(!js.contains("type Handler"));
        assert!(js.contains("function bump(game, ctx, extra)"));
        assert!(js.contains("const base = 2;"));
        assert!(js.contains("const n = (ctx.value  ) + base;"));
        assert!(js.contains("(g) => {"));
        assert_eq!(js.lines().count(), src.lines().count());
        // JS keywords/colons in object literals survive untouched.
        assert!(js.contains("{ value: 3, name: 'x' }"));
    }

    #[test]
    fn keeps_object_literals_and_ternaries_intact() {
        let src = "const cfg: Cfg = { a: 1, b: cond ? 2 : 3 };\ngame.on('update', (ctx: Ctx) => {\n  game.variables.set('x', ctx.hp > 0 ? 1 : 0);\n});\n";
        let js = strip_typescript(src).unwrap();
        assert!(js.contains("const cfg  = { a: 1, b: cond ? 2 : 3 };"));
        assert!(js.contains("ctx.hp > 0 ? 1 : 0"));
    }

    #[test]
    fn rejects_unsupported_ts_enum_with_friendly_error() {
        let err = strip_typescript("enum Mode { A, B }\n").unwrap_err();
        assert!(err.contains("enum"));
    }
}
