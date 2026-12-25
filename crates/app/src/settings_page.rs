use gpui_kit::component::button::Button;
use gpui_kit::component::label::Label;
use gpui_kit::component::{ActiveTheme as _, Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Window};
use gpui_template_core::{AppearanceChoice, LanguageChoice, Settings, Text, tr};

use crate::page::{FORM_WIDTH, page};
use crate::{Preferences, Speaks as _};

#[derive(IntoElement)]
pub struct SettingsPage;

impl RenderOnce for SettingsPage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Settings {
            language,
            appearance,
        } = Preferences::settings(cx);
        let languages = [
            (
                "language-system",
                tr!("跟系統", "System"),
                LanguageChoice::System,
            ),
            ("language-zh", tr!("中文", "中文"), LanguageChoice::Zh),
            ("language-en", tr!("English", "English"), LanguageChoice::En),
        ]
        .map(|(id, text, choice)| {
            option(id, text, choice == language, cx, move |settings| {
                settings.language = choice;
            })
        });
        let appearances = [
            (
                "appearance-system",
                tr!("跟系統", "System"),
                AppearanceChoice::System,
            ),
            (
                "appearance-light",
                tr!("淺色", "Light"),
                AppearanceChoice::Light,
            ),
            (
                "appearance-dark",
                tr!("深色", "Dark"),
                AppearanceChoice::Dark,
            ),
        ]
        .map(|(id, text, choice)| {
            option(id, text, choice == appearance, cx, move |settings| {
                settings.appearance = choice;
            })
        });

        page(tr!("設定", "Settings"), cx)
            .child(
                v_flex()
                    .w(FORM_WIDTH)
                    .gap_3()
                    .child(row(
                        "language-title",
                        tr!("語言", "Language"),
                        languages,
                        cx,
                    ))
                    .child(row(
                        "appearance-title",
                        tr!("外觀", "Appearance"),
                        appearances,
                        cx,
                    )),
            )
            .when(Preferences::is_unsaved(cx), |page| {
                page.child(save_error(cx))
            })
    }
}

fn row<const N: usize>(
    id: &'static str,
    title: Text,
    options: [Button; N],
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .justify_between()
        .child(Label::new(title.to(cx.lang())).id(id))
        .child(h_flex().gap_1().children(options))
}

fn option(
    id: &'static str,
    text: Text,
    chosen: bool,
    cx: &App,
    choose: impl Fn(&mut Settings) + 'static,
) -> Button {
    Button::new(id)
        .small()
        .outline()
        .label(text.to(cx.lang()))
        .selected(chosen)
        .toggled(chosen)
        .on_click(move |_, _, cx| Preferences::change(cx, &choose))
}

fn save_error(cx: &App) -> impl IntoElement {
    let text = tr!(
        "設定沒有存成功，下次打開會變回原本的選擇",
        "Your settings were not saved and will be lost when the app closes"
    );
    Label::new(text.to(cx.lang()))
        .id("save-error")
        .text_color(cx.theme().danger)
}
