use crate::{GuiError, message, settings};
use gpui_kit::component::alert::Alert;
use gpui_kit::component::bubble::{Bubble, BubbleVariant};
use gpui_kit::component::input::{
    InputEvent, InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, Textarea,
    TextareaState,
};
use gpui_kit::component::message::{Message, MessageAlignment, MessageContent};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{IconName, WindowExt, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
};
use pete_core::{Pete, Role};
use rust_i18n::t;
use std::sync::{Arc, Mutex, PoisonError};

enum SendStatus {
    Idle,
    Sending,
}

enum ChatMessage {
    Prompt(SharedString),
    Answer(SharedString),
}

pub struct Chat {
    pete: Option<Arc<Mutex<Pete>>>,
    messages: Vec<ChatMessage>,
    input: Entity<TextareaState>,
    status: SendStatus,
    error: Option<GuiError>,
    _subscription: Subscription,
}

impl Chat {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            let mut input = TextareaState::new(window, cx)
                .auto_grow(1, 6)
                .placeholder(t!("chat.placeholder"));
            input.set_submit_on_enter(true, cx);
            input
        });
        let subscription = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if let InputEvent::PressEnter { shift: false, .. } = event {
                this.send(window, cx);
            }
        });

        Self {
            pete: None,
            messages: Vec::new(),
            input,
            status: SendStatus::Idle,
            error: None,
            _subscription: subscription,
        }
    }

    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match settings::load() {
            Ok(Some(pete)) => self.set_pete(pete),
            Ok(None) => {
                let chat = cx.entity();
                settings::open(window, cx, move |pete, _, cx| {
                    chat.update(cx, |chat, cx| {
                        chat.set_pete(pete);
                        cx.notify();
                    });
                });
            }
            Err(error) => alert(&error, window, cx),
        }
    }

    fn set_pete(&mut self, pete: Pete) {
        match pete.history() {
            Ok(history) => {
                self.messages = history
                    .into_iter()
                    .map(|history| match history.role {
                        Role::User => ChatMessage::Prompt(history.content.into()),
                        Role::Assistant => ChatMessage::Answer(history.content.into()),
                    })
                    .collect()
            }
            Err(error) => self.error = Some(GuiError::Pete(error)),
        }
        self.pete = Some(Arc::new(Mutex::new(pete)));
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pete) = self.pete.clone() else {
            return;
        };
        if let SendStatus::Sending = self.status {
            return;
        }
        let prompt = self.input.read(cx).value().trim().to_string();
        if prompt.is_empty() {
            return;
        }

        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.messages
            .push(ChatMessage::Prompt(prompt.clone().into()));
        self.status = SendStatus::Sending;
        self.error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    pete.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .chat(&prompt)
                })
                .await;

            _ = this.update(cx, |this, cx| {
                match result {
                    Ok(answer) => this.messages.push(ChatMessage::Answer(answer.into())),
                    Err(error) => this.error = Some(GuiError::Pete(error)),
                }
                this.status = SendStatus::Idle;
                cx.notify();
            });
        })
        .detach();
    }
}

fn alert(error: &GuiError, window: &mut Window, cx: &mut App) {
    let message = message(error);
    window.open_alert_dialog(cx, move |alert, _, _| {
        alert
            .title(message.clone())
            .keyboard(false)
            .on_close(|_, _, cx| cx.quit())
    });
}

fn render_message(index: usize, message: &ChatMessage) -> Message {
    let (alignment, variant, content) = match message {
        ChatMessage::Prompt(text) => (
            MessageAlignment::End,
            BubbleVariant::Filled,
            text.clone().into_any_element(),
        ),
        ChatMessage::Answer(text) => (
            MessageAlignment::Start,
            BubbleVariant::Secondary,
            TextView::markdown(("answer", index), text.clone()).into_any_element(),
        ),
    };

    Message::new()
        .flex_shrink_0()
        .alignment(alignment)
        .content(MessageContent::new().bubble(Bubble::new().with_variant(variant).child(content)))
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sending = matches!(self.status, SendStatus::Sending);

        v_flex()
            .size_full()
            .p_4()
            .gap_4()
            .child(
                v_flex()
                    .id("messages")
                    .flex_1()
                    .gap_3()
                    .overflow_y_scroll()
                    .children(
                        self.messages
                            .iter()
                            .enumerate()
                            .map(|(index, message)| render_message(index, message)),
                    ),
            )
            .when_some(self.error.as_ref(), |this, error| {
                this.child(Alert::error("send-error", message(error)))
            })
            .child(
                InputGroup::new("prompt")
                    .input(Textarea::new(&self.input))
                    .addon(
                        InputGroupAddon::new("send")
                            .align(InputGroupAddonAlignment::InlineEnd)
                            .child(
                                InputGroupButton::new("send")
                                    .icon(IconName::ArrowUp)
                                    .loading(sending)
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.send(window, cx)),
                                    ),
                            ),
                    ),
            )
    }
}
