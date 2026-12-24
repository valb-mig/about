use gpui_kit::*;

use super::form::Form;
use super::picker::{self, Picker};

pub enum Page {
    Form(Entity<Form>),
    Picker(Entity<Picker>),
}

impl Page {
    pub fn title(&self, cx: &App) -> String {
        match self {
            Self::Form(form) => form.read(cx).title().to_owned(),
            Self::Picker(_) => picker::TITLE.to_owned(),
        }
    }

    pub fn body(&self) -> AnyElement {
        match self {
            Self::Form(form) => form.clone().into_any_element(),
            Self::Picker(picker) => picker.clone().into_any_element(),
        }
    }
}
