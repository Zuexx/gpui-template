use ra_ap_rustc_lexer::TokenKind;

use super::Rule;
use super::source::Source;

pub fn check(source: &Source) -> Vec<(usize, Rule)> {
    let attributes = source.attributes().into_iter();
    attributes
        .filter_map(|meta| match meta {
            [name, group, ..]
                if group.kind == TokenKind::OpenParen
                    && (name.is_ident("allow") || name.is_ident("expect")) =>
            {
                Some((name.offset, Rule::SilencedLint))
            }
            _ => None,
        })
        .collect()
}
