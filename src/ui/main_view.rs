use iced::{Element, widget::Text};
use crate::ui::app::Message;

pub fn view() -> Element<'static, Message> {
    Text::new("Main View Placeholder").into()
}