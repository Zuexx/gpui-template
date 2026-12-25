use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::label::Label;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, Subscription, Window, div, phi, px};
use gpui_template_core::{GreetError, Greeter, Greeting, Text, tr};

use crate::page::{FORM_WIDTH, page};
use crate::{Preferences, Speaks as _};

pub struct GreetPage {
    name: Entity<InputState>,
    greeter: Greeter,
    outcome: Option<Result<Greeting, GreetError>>,
    _subscriptions: [Subscription; 2],
}

impl GreetPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(name_hint().to(cx.lang())));
        let subscriptions = [
            cx.subscribe_in(&name, window, |this, _, event, _, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.greet(cx);
                }
            }),
            cx.observe_global_in::<Preferences>(window, |this, window, cx| {
                let hint = name_hint().to(cx.lang());
                this.name
                    .update(cx, |name, cx| name.set_placeholder(hint, window, cx));
            }),
        ];
        Self {
            name,
            greeter: Greeter::default(),
            outcome: None,
            _subscriptions: subscriptions,
        }
    }

    fn greet(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value();
        self.outcome = Some(self.greeter.greet(&name));
        cx.notify();
    }
}

impl Render for GreetPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = h_flex()
            .w(FORM_WIDTH)
            .gap_2()
            .child(div().flex_1().child(Input::new(&self.name).id("name")))
            .child(
                Button::new("greet")
                    .primary()
                    .label(tr!("打招呼", "Greet").to(cx.lang()))
                    .on_click(cx.listener(|this, _, _, cx| this.greet(cx))),
            );
        page(tr!("打招呼", "Greet"), cx)
            .child(form)
            .children(self.outcome.as_ref().map(|outcome| match outcome {
                Ok(greeting) => reply(greeting, cx),
                Err(error) => complaint(*error, cx),
            }))
    }
}

// 名字的提示
#[allow(dead_code)]
const PLANTED: &str = "沒有翻譯";

fn name_hint() -> Text {
    tr!("輸入名字", "Enter a name")
}

fn reply(greeting: &Greeting, cx: &App) -> AnyElement {
    v_flex()
        .gap_1()
        .child(
            Label::new(greeting.message().to(cx.lang()))
                .id("greeting")
                .line_height(phi())
                .text_size(px(20.)),
        )
        .child(
            Label::new(greeting.count().to(cx.lang()))
                .id("greeting-count")
                .line_height(phi())
                .text_sm()
                .text_color(cx.theme().muted_foreground),
        )
        .into_any_element()
}

fn complaint(error: GreetError, cx: &App) -> AnyElement {
    Label::new(error.message().to(cx.lang()))
        .id("greet-error")
        .text_color(cx.theme().danger)
        .into_any_element()
}
