use ra_ap_rustc_lexer::{LiteralKind, TokenKind};

use super::Rule;
use super::source::{Source, Token};

const LANGUAGES: usize = 2;

struct Group {
    translates: bool,
    commas: usize,
}

pub fn is_shown_to_the_user(file: &str) -> bool {
    let mut folders = file.split('/');
    folders.next() == Some("crates")
        && folders.nth(1) == Some("src")
        && !file.ends_with("_tests.rs")
}

pub fn check(source: &Source) -> Vec<(usize, Rule)> {
    let mut found = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    for (index, token) in source.code.iter().enumerate() {
        if token.opens() {
            groups.push(Group {
                translates: is_translation(&source.code[..index]),
                commas: 0,
            });
        } else if token.closes() {
            groups.pop();
        } else if token.kind == TokenKind::Comma {
            if let Some(group) = groups.last_mut() {
                group.commas += 1;
            }
        } else if is_text(token) && token.text.contains(is_chinese) {
            let translated = groups
                .last()
                .is_some_and(|group| group.translates && group.commas < LANGUAGES);
            if !translated && !is_app_name(&source.code[..index]) {
                found.push((token.offset, Rule::UntranslatedText));
            }
        }
    }
    found
}

fn is_translation(before: &[Token]) -> bool {
    matches!(before, [.., name, bang]
        if bang.kind == TokenKind::Bang && (name.is_ident("tr") || name.is_ident("trf")))
}

fn is_app_name(before: &[Token]) -> bool {
    matches!(before, [.., constant, name, colon, and, text, equals]
        if constant.is_ident("const")
            && name.is_ident("APP_NAME")
            && colon.kind == TokenKind::Colon
            && and.kind == TokenKind::And
            && text.is_ident("str")
            && equals.kind == TokenKind::Eq)
}

fn is_text(token: &Token) -> bool {
    matches!(
        token.kind,
        TokenKind::Literal {
            kind: LiteralKind::Str { .. }
                | LiteralKind::RawStr { .. }
                | LiteralKind::CStr { .. }
                | LiteralKind::RawCStr { .. },
            ..
        }
    )
}

fn is_chinese(c: char) -> bool {
    matches!(c,
        '\u{2E80}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FE30}'..='\u{FE4F}'
        | '\u{FF00}'..='\u{FFEF}'
        | '\u{20000}'..='\u{3FFFF}')
}
