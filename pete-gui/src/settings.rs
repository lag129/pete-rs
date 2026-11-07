use crate::{GuiError, message};
use gpui_kit::component::alert::Alert;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{WindowExt, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
};
use pete_core::Pete;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
struct Settings {
    url: String,
    model: String,
}

fn path() -> Result<PathBuf, GuiError> {
    env::var("HOME")
        .map(|home| PathBuf::from(home).join(".config/pete/settings.json"))
        .map_err(|_| GuiError::Settings)
}

pub fn load() -> Result<Option<Pete>, GuiError> {
    let path = path()?;
    if !path.exists() {
        return Ok(None);
    }

    let text = fs::read_to_string(path).map_err(|_| GuiError::Settings)?;
    let settings: Settings = serde_json::from_str(&text).map_err(|_| GuiError::Settings)?;
    Pete::new(&settings.url, &settings.model)
        .map(Some)
        .map_err(GuiError::Pete)
}

fn save(settings: &Settings) -> Result<(), GuiError> {
    let text = serde_json::to_string_pretty(settings).map_err(|_| GuiError::Settings)?;
    fs::write(path()?, text).map_err(|_| GuiError::Settings)
}

pub fn open(
    window: &mut Window,
    cx: &mut App,
    on_save: impl Fn(Pete, &mut Window, &mut App) + 'static,
) {
    let form = cx.new(|cx| SettingsForm::new(Box::new(on_save), window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title(t!("settings.title").to_string())
            .close_button(false)
            .overlay_closable(false)
            .keyboard(false)
            .child(form.clone())
    });
}

type OnSave = Box<dyn Fn(Pete, &mut Window, &mut App)>;

struct SettingsForm {
    url: Entity<InputState>,
    model: Entity<InputState>,
    error: Option<GuiError>,
    on_save: OnSave,
}

impl SettingsForm {
    fn new(on_save: OnSave, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            url: cx.new(|cx| InputState::new(window, cx).placeholder("http://localhost:8080")),
            model: cx.new(|cx| InputState::new(window, cx).placeholder("model-name")),
            error: None,
            on_save,
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settings = Settings {
            url: self.url.read(cx).value().trim().to_string(),
            model: self.model.read(cx).value().trim().to_string(),
        };
        if settings.url.is_empty() || settings.model.is_empty() {
            return;
        }

        let result = Pete::new(&settings.url, &settings.model)
            .map_err(GuiError::Pete)
            .and_then(|pete| save(&settings).map(|_| pete));

        match result {
            Ok(pete) => {
                window.close_dialog(cx);
                (self.on_save)(pete, window, cx);
            }
            Err(error) => {
                self.error = Some(error);
                cx.notify();
            }
        }
    }
}

impl Render for SettingsForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .when_some(self.error.as_ref(), |this, error| {
                this.child(Alert::error("settings-error", message(error)))
            })
            .child(t!("settings.url").to_string())
            .child(Input::new(&self.url))
            .child(t!("settings.model").to_string())
            .child(Input::new(&self.model))
            .child(
                Button::new("save")
                    .primary()
                    .label(t!("settings.save"))
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
            )
    }
}
