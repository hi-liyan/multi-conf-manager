use iced::{button, Button, Element, Length, Text};

pub struct IconButton {
    state: button::State,
    content: String,
}

impl IconButton {
    pub fn new(content: String) -> Self {
        Self {
            state: button::State::new(),
            content,
        }
    }

    pub fn view(&mut self) -> Element<crate::ui::app::Message> {
        Button::new(&mut self.state, Text::new(&self.content))
            .padding(8)
            .into()
    }
}