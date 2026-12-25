use gpui_kit::component::{ActiveTheme as _, Theme, ThemeConfig, ThemeMode, try_parse_color};
use gpui_kit::{Hsla, SharedString, TestAppContext};

use crate::theme;

const MODES: [ThemeMode; 3] = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light];

fn ours(mode: ThemeMode, theme: &Theme) -> ThemeConfig {
    let mut configs: Vec<_> = theme::overlay(&theme.light_theme, &theme.dark_theme)
        .unwrap()
        .into_iter()
        .filter(|config| config.mode == mode)
        .collect();
    assert_eq!(configs.len(), 1, "{mode:?}");
    configs.remove(0)
}

fn color(value: &Option<SharedString>) -> Hsla {
    try_parse_color(value.as_deref().unwrap()).unwrap()
}

#[gpui_kit::test]
fn our_colors_and_font_survive_switching_modes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        theme::register(cx);
        for mode in MODES {
            Theme::change(mode, None, cx);
            let theme = cx.theme();
            let ours = ours(mode, theme).colors;
            assert_eq!(theme.primary, color(&ours.primary), "{mode:?}");
            assert_eq!(theme.button_primary, theme.primary, "{mode:?}");
            assert_eq!(theme.button_primary_hover, color(&ours.primary_hover));
            assert_eq!(theme.button_primary_active, color(&ours.primary_active));
            assert_eq!(theme.font_family, "Noto Sans TC", "{mode:?}");
        }
    });
}

#[gpui_kit::test]
fn colors_we_do_not_name_stay_the_kit_defaults(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        let kit = MODES.map(|mode| {
            Theme::change(mode, None, cx);
            cx.theme().colors
        });
        theme::register(cx);
        for (mode, kit) in MODES.into_iter().zip(kit) {
            Theme::change(mode, None, cx);
            let ours = cx.theme().colors;
            assert_ne!(ours.primary, kit.primary, "{mode:?}");
            assert_eq!(ours.background, kit.background, "{mode:?}");
            assert_eq!(ours.muted_foreground, kit.muted_foreground, "{mode:?}");
            assert_eq!(ours.title_bar, kit.title_bar, "{mode:?}");
        }
    });
}
