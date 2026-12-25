use ra_ap_rustc_lexer::TokenKind;

use super::Rule;
use super::source::Source;

pub fn check(source: &Source) -> Vec<(usize, Rule)> {
    let code_starts = source.code.first().map_or(usize::MAX, |token| token.offset);
    let comments = source.comments.iter().filter_map(|comment| {
        let in_header = comment.offset < code_starts;
        let rule = problem(comment.text.trim_end_matches('\r'), in_header)?;
        Some((comment.offset, rule))
    });
    let docs = source
        .attributes()
        .into_iter()
        .filter_map(|meta| match meta {
            [name, equals, ..] if name.is_ident("doc") && equals.kind == TokenKind::Eq => {
                Some((name.offset, Rule::Comment))
            }
            _ => None,
        });
    comments.chain(docs).collect()
}

fn problem(comment: &str, in_header: bool) -> Option<Rule> {
    if in_header && is_generated(comment) {
        return None;
    }
    let body = comment.strip_prefix("//").map(str::trim_start);
    if says_something(body.and_then(|body| body.strip_prefix("SAFETY:"))) {
        return None;
    }
    match body.and_then(|body| after_word("EXTERNAL", body)) {
        Some(external) if says_something(after_url(external)) => None,
        Some(_) => Some(Rule::ExternalWithoutUrl),
        None => Some(Rule::Comment),
    }
}

fn is_generated(comment: &str) -> bool {
    let body = comment.trim_start_matches(['/', '*']).trim_start();
    let is_doc = ["///", "//!", "/**", "/*!"];
    !comment.contains('\n')
        && !is_doc.iter().any(|doc| comment.starts_with(doc))
        && after_word("@generated", body).is_some()
}

fn after_word<'a>(word: &str, text: &'a str) -> Option<&'a str> {
    let rest = text.strip_prefix(word)?;
    let goes_on = rest.starts_with(|c: char| c.is_alphanumeric() || c == '_');
    (!goes_on).then_some(rest)
}

fn says_something(text: Option<&str>) -> bool {
    text.is_some_and(|text| !text.trim().is_empty())
}

fn after_url(external: &str) -> Option<&str> {
    let (url, rest) = external.strip_prefix('(')?.split_once(')')?;
    let address = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let is_url = !address.is_empty() && !address.contains(char::is_whitespace);
    rest.strip_prefix(':').filter(|_| is_url)
}
