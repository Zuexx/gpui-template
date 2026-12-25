use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};

pub struct Token<'a> {
    pub kind: TokenKind,
    pub text: &'a str,
    pub offset: usize,
}

impl Token<'_> {
    pub fn is_comment(&self) -> bool {
        matches!(
            self.kind,
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        )
    }

    pub fn is_ident(&self, name: &str) -> bool {
        matches!(self.kind, TokenKind::Ident | TokenKind::RawIdent)
            && self.text.trim_start_matches("r#") == name
    }

    pub fn opens(&self) -> bool {
        matches!(
            self.kind,
            TokenKind::OpenParen | TokenKind::OpenBracket | TokenKind::OpenBrace
        )
    }

    pub fn closes(&self) -> bool {
        matches!(
            self.kind,
            TokenKind::CloseParen | TokenKind::CloseBracket | TokenKind::CloseBrace
        )
    }
}

pub struct Source<'a> {
    text: &'a str,
    pub comments: Vec<Token<'a>>,
    pub code: Vec<Token<'a>>,
}

impl<'a> Source<'a> {
    pub fn new(text: &'a str) -> Self {
        let mut offset = strip_shebang(text).unwrap_or(0);
        let mut comments = Vec::new();
        let mut code = Vec::new();
        for token in tokenize(&text[offset..], FrontmatterAllowed::No) {
            let end = offset + token.len as usize;
            let token = Token {
                kind: token.kind,
                text: &text[offset..end],
                offset,
            };
            offset = end;
            if token.is_comment() {
                comments.push(token);
            } else if token.kind != TokenKind::Whitespace {
                code.push(token);
            }
        }
        Self {
            text,
            comments,
            code,
        }
    }

    pub fn position(&self, offset: usize) -> (usize, usize) {
        let before = &self.text[..offset];
        let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
        let line = before.matches('\n').count() + 1;
        (line, before[line_start..].chars().count() + 1)
    }

    pub fn attributes(&self) -> Vec<&[Token<'a>]> {
        let mut found = Vec::new();
        for (index, token) in self.code.iter().enumerate() {
            if token.kind != TokenKind::Pound {
                continue;
            }
            let after = &self.code[index + 1..];
            let after = match after {
                [bang, rest @ ..] if bang.kind == TokenKind::Bang => rest,
                _ => after,
            };
            if let [bracket, ..] = after
                && bracket.kind == TokenKind::OpenBracket
            {
                collect_metas(inside(after), &mut found);
            }
        }
        found
    }
}

fn collect_metas<'s, 'a>(meta: &'s [Token<'a>], found: &mut Vec<&'s [Token<'a>]>) {
    match meta {
        [name, group @ ..] if name.is_ident("cfg_attr") => {
            for attribute in arguments(inside(group)).into_iter().skip(1) {
                collect_metas(attribute, found);
            }
        }
        _ => found.push(meta),
    }
}

fn inside<'s, 'a>(group: &'s [Token<'a>]) -> &'s [Token<'a>] {
    let mut depth = 0;
    for (index, token) in group.iter().enumerate() {
        if token.opens() {
            depth += 1;
        } else if token.closes() {
            depth -= 1;
        }
        if depth == 0 {
            return group.get(1..index).unwrap_or_default();
        }
    }
    group.get(1..).unwrap_or_default()
}

fn arguments<'s, 'a>(tokens: &'s [Token<'a>]) -> Vec<&'s [Token<'a>]> {
    let mut depth = 0;
    tokens
        .split(|token| {
            if token.opens() {
                depth += 1;
            } else if token.closes() {
                depth -= 1;
            }
            depth == 0 && token.kind == TokenKind::Comma
        })
        .collect()
}
