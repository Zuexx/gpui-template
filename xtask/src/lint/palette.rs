use ra_ap_rustc_lexer::TokenKind;

use super::Rule;
use super::source::{Source, Token};

const COLORS: [&str; 22] = [
    "slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime",
    "green", "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia",
    "pink", "rose",
];
const SCALES: [&str; 11] = [
    "50", "100", "200", "300", "400", "500", "600", "700", "800", "900", "950",
];

pub fn check(source: &Source) -> Vec<(usize, Rule)> {
    let code = &source.code;
    let starts = (0..code.len()).filter(|start| is_palette_color(&code[*start..]));
    starts
        .map(|start| (code[start].offset, Rule::PaletteColor))
        .collect()
}

fn is_palette_color(code: &[Token]) -> bool {
    let [name, after @ ..] = code else {
        return false;
    };
    if name.kind != TokenKind::Ident {
        return false;
    }
    match name.text.split_once('_') {
        Some((color, scale)) => COLORS.contains(&color) && SCALES.contains(&scale),
        None => {
            COLORS.contains(&name.text)
                && matches!(after, [open, scale, ..]
                    if open.kind == TokenKind::OpenParen && SCALES.contains(&scale.text))
        }
    }
}
