use gpui_kit::base::input::{InputAccessibility, InputEditorStyle};
use gpui_kit::component::input::TextareaState;
use gpui_kit::*;

use crate::{theme, ui};

pub struct Field {
    pub label: &'static str,
    pub hint: &'static str,
    pub text: String,
    pub rows: (usize, usize),
}

impl Field {
    pub fn note(text: String) -> Self {
        Self {
            label: "Texto do contexto",
            hint: "",
            text,
            rows: (4, 16),
        }
    }

    pub fn open(self, window: &mut Window, cx: &mut App) -> Entity<TextareaState> {
        let (least, most) = self.rows;
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(least, most)
                .placeholder(self.hint)
                .default_value(self.text)
        });
        input.update(cx, |input, _| {
            input.set_accessibility(
                InputAccessibility::new(Some(Role::MultilineTextInput))
                    .with_label(Some(self.label.into())),
            );
            input.set_editor_style(InputEditorStyle {
                caret: theme::unseen(),
                ..Default::default()
            });
            ui::silence(input);
        });
        input
    }
}
