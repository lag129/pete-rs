use crate::{GuiError, settings};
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
    App, AppContext, Context, Entity, ImageSource, InteractiveElement, IntoElement, ParentElement,
    Render, Resource, SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
};
use pete_core::{History, Pete, Role};
use rust_i18n::t;
use std::mem;

enum Session {
    Starting,
    Idle(Box<Pete>),
    Sending,
}

enum ChatMessage {
    Prompt(SharedString),
    Answer(SharedString),
}

impl From<History> for ChatMessage {
    fn from(history: History) -> Self {
        match history.role {
            Role::User => Self::Prompt(history.content.into()),
            Role::Assistant => Self::Answer(history.content.into()),
        }
    }
}

pub struct Chat {
    session: Session,
    messages: Vec<ChatMessage>,
    input: Entity<TextareaState>,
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
            session: Session::Starting,
            messages: Vec::new(),
            input,
            error: None,
            _subscription: subscription,
        }
    }

    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match settings::load(cx) {
            Ok(Some(pete)) => self.set_pete(pete),
            Ok(None) => {
                let chat = cx.entity();
                settings::open(window, cx, move |pete, cx| {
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
            Ok(history) => self.messages = history.into_iter().map(Into::into).collect(),
            Err(error) => self.error = Some(error.into()),
        }
        self.session = Session::Idle(Box::new(pete));
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.session, Session::Idle(_)) {
            return;
        }
        let prompt: SharedString = self.input.read(cx).value().trim().to_string().into();
        if prompt.is_empty() {
            return;
        }
        let Session::Idle(mut pete) = mem::replace(&mut self.session, Session::Sending) else {
            return;
        };

        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.messages.push(ChatMessage::Prompt(prompt.clone()));
        self.error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (pete, result) = cx
                .background_spawn(async move {
                    let result = pete.chat(&prompt);
                    (pete, result)
                })
                .await;

            _ = this.update(cx, |this, cx| {
                match result {
                    Ok(answer) => this.messages.push(ChatMessage::Answer(answer.into())),
                    Err(error) => this.error = Some(error.into()),
                }
                this.session = Session::Idle(pete);
                cx.notify();
            });
        })
        .detach();
    }
}

fn alert(error: &GuiError, window: &mut Window, cx: &mut App) {
    let message = error.message();
    window.open_alert_dialog(cx, move |alert, _, _| {
        alert
            .title(message.clone())
            .keyboard(false)
            .on_close(|_, _, cx| cx.quit())
    });
}

fn render_message(index: usize, message: &ChatMessage) -> Message {
    let (alignment, bubble) = match message {
        ChatMessage::Prompt(text) => (MessageAlignment::End, Bubble::new().child(text.clone())),
        ChatMessage::Answer(text) => (
            MessageAlignment::Start,
            Bubble::new()
                .with_variant(BubbleVariant::Secondary)
                .w_full()
                .child(
                    TextView::markdown(("answer", index), text.clone())
                        .image_source(|_| ImageSource::Resource(Resource::Embedded("".into()))),
                ),
        ),
    };

    Message::new()
        .flex_shrink_0()
        .alignment(alignment)
        .content(MessageContent::new().bubble(bubble))
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sending = matches!(self.session, Session::Sending);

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
                this.child(Alert::error("send-error", error.message()))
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
