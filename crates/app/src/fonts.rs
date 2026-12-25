use std::borrow::Cow;

use gpui_kit::App;

const MEDIUM: &[u8] = include_bytes!("../fonts/NotoSansTC-Medium.otf");
const BOLD: &[u8] = include_bytes!("../fonts/NotoSansTC-Bold.otf");

pub fn load(cx: &App) {
    let fonts = vec![Cow::Borrowed(MEDIUM), Cow::Borrowed(BOLD)];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        log::error!("cannot load the bundled fonts, falling back to system fonts: {error:#}");
    }
}
