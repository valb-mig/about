use std::rc::Rc;

use gpui_kit::base::input::InputAccessibility;
use gpui_kit::component::input::{TextareaState, default_context_menu};
use gpui_kit::component::native_menu::NativeMenu;
use gpui_kit::*;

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
            input.on_context_menu(Rc::new(|_, abilities, position, window, cx| {
                default_context_menu(NativeMenu::new(), abilities).show(position, window, cx)
            }));
        });
        input
    }
}
