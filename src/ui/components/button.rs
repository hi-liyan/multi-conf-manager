use iced::{Element, widget::{Button, Text}};

pub struct IconButton {
    content: String,
}

impl IconButton {
    pub fn new(content: String) -> Self {
        Self { content }
    }

    pub fn view(&self) -> Element<'_, crate::ui::app::Message> {
        Button::new(Text::new(&self.content))
            .padding(8)
            .into()
    }
}