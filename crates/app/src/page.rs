use gpui_kit::component::label::Label;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, FontWeight, Pixels, phi, px};
use gpui_template_core::Text;

use crate::Speaks as _;

pub const FORM_WIDTH: Pixels = px(480.);

pub fn page(title: Text, cx: &App) -> Div {
    v_flex().flex_1().min_w_0().h_full().p_8().gap_6().child(
        Label::new(title.to(cx.lang()))
            .id("page-title")
            .line_height(phi())
            .text_size(px(22.))
            .font_weight(FontWeight::BOLD),
    )
}
