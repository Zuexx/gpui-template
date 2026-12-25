use gpui_kit::component::sidebar::{
    Sidebar, SidebarGroup, SidebarHeader, SidebarMenu, SidebarMenuItem,
};
use gpui_kit::component::{ActiveTheme as _, IconName, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, FontWeight, Subscription, Window, div};
use gpui_template_core::{Text, tr};

use crate::greet_page::GreetPage;
use crate::settings_page::SettingsPage;
use crate::{APP_NAME, Preferences, Speaks as _};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Greet,
    Settings,
}

pub struct Shell {
    page: Page,
    greet: Entity<GreetPage>,
    _system_appearance: Subscription,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::Greet,
            greet: cx.new(|cx| GreetPage::new(window, cx)),
            _system_appearance: cx.observe_window_appearance(window, |_, window, cx| {
                Preferences::system_appearance_changed(window.appearance(), cx);
            }),
        }
    }

    fn link(
        &self,
        id: &'static str,
        text: Text,
        icon: IconName,
        page: Page,
        cx: &Context<Self>,
    ) -> SidebarMenuItem {
        SidebarMenuItem::new(text.to(cx.lang()))
            .id(id)
            .accessibility_id(id)
            .icon(icon)
            .active(self.page == page)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            }))
    }

    fn sidebar(&self, cx: &Context<Self>) -> impl IntoElement {
        let links = [
            self.link(
                "nav-greet",
                tr!("打招呼", "Greet"),
                IconName::Inbox,
                Page::Greet,
                cx,
            ),
            self.link(
                "nav-settings",
                tr!("設定", "Settings"),
                IconName::Settings,
                Page::Settings,
                cx,
            ),
        ];
        Sidebar::new("sidebar")
            .header(SidebarHeader::new().child(APP_NAME))
            .child(
                SidebarGroup::new(tr!("功能", "Pages").to(cx.lang()))
                    .child(SidebarMenu::new().children(links)),
            )
    }

    fn body(&self) -> AnyElement {
        match self.page {
            Page::Greet => self.greet.clone().into_any_element(),
            Page::Settings => SettingsPage.into_any_element(),
        }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .font_weight(FontWeight::MEDIUM)
            .child(TitleBar::new().child(div().text_sm().child(APP_NAME)))
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .items_start()
                    .child(self.sidebar(cx))
                    .child(self.body()),
            )
    }
}
